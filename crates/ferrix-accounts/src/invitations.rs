//! Invitations: links that let one person become a user.

use std::fmt;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::Accounts;
use crate::new_user::{EmailProblem, NewUser, Problems, UsernameProblem, add_taken};
use crate::password::HashError;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// How long an invitation can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Validity {
    /// Use [`Validity::lasting`], which checks the time.
    Limited(ValidityTime),
    Unlimited,
}

/// A time between a second and [`Validity::LONGEST`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidityTime(Duration);

/// Why an invitation cannot be valid for a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ValidityError {
    #[error("an invitation must be valid for at least a second")]
    TooShort,
    #[error("an invitation can be valid for at most 1000 years, or without an end")]
    TooLong,
}

impl Validity {
    /// 1000 years, which stays far below the last date that PostgreSQL can store.
    pub const LONGEST: Duration = Duration::from_secs(1000 * 365 * 24 * 60 * 60);
    /// The longest time that Ferrix recommends, and the default.
    pub const RECOMMENDED: Self =
        Self::Limited(ValidityTime(Duration::from_secs(7 * DAY.as_secs())));

    pub fn lasting(time: Duration) -> Result<Self, ValidityError> {
        if time < Duration::from_secs(1) {
            Err(ValidityError::TooShort)
        } else if time > Self::LONGEST {
            Err(ValidityError::TooLong)
        } else {
            Ok(Self::Limited(ValidityTime(time)))
        }
    }

    /// Whether it exceeds [`Validity::RECOMMENDED`]. The longer a link works, the more likely
    /// someone else finds it.
    pub fn is_unsafe(self) -> bool {
        match (self, Self::RECOMMENDED) {
            (Self::Limited(time), Self::Limited(recommended)) => time.0 > recommended.0,
            _ => true,
        }
    }

    fn seconds(self) -> Option<f64> {
        match self {
            Self::Limited(time) => Some(time.0.as_secs_f64()),
            Self::Unlimited => None,
        }
    }
}

/// The secret in the link of an invitation. It exists only here: the database holds its hash.
pub struct InvitationToken(String);

impl InvitationToken {
    fn random() -> Result<Self, getrandom::Error> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes)?;
        Ok(Self(
            bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        ))
    }

    /// The token itself, for the link.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Without the token.
impl fmt::Debug for InvitationToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("InvitationToken(..)")
    }
}

/// What the database knows of a token. A plain hash is enough for 32 random bytes.
fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

#[derive(Debug, thiserror::Error)]
pub enum CreateInvitationError {
    #[error("the operating system has no random numbers: {0}")]
    Random(getrandom::Error),
    #[error(
        "the database is not prepared for this version of Ferrix; start the server once, which does that"
    )]
    MissingSchema,
    #[error("cannot store the invitation: {0}")]
    Database(sqlx::Error),
}

impl From<sqlx::Error> for CreateInvitationError {
    fn from(error: sqlx::Error) -> Self {
        // Undefined table and undefined column.
        match error
            .as_database_error()
            .and_then(|error| error.code())
            .as_deref()
        {
            Some("42P01" | "42703") => Self::MissingSchema,
            _ => Self::Database(error),
        }
    }
}

/// Why an invitation did not create a user.
#[derive(Debug, thiserror::Error)]
pub enum AcceptError {
    /// Unknown, used, revoked or expired. The caller cannot tell which.
    #[error("the invitation is not valid")]
    InvalidInvitation,
    /// The invitation can still be used.
    #[error("the values of the new user are not valid")]
    Rejected(Problems),
    #[error("too many passwords are being hashed at the same time")]
    Busy,
    #[error("{0}")]
    Hash(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<HashError> for AcceptError {
    fn from(error: HashError) -> Self {
        match error {
            HashError::Busy => Self::Busy,
            HashError::Failed(_) => Self::Hash(error.to_string()),
        }
    }
}

/// A user who has just joined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub username: String,
    pub is_instance_admin: bool,
}

impl Accounts {
    /// Creates an invitation and returns its token, which cannot be read again later.
    pub async fn create_invitation(
        &self,
        grants_admin: bool,
        validity: Validity,
    ) -> Result<InvitationToken, CreateInvitationError> {
        let token = InvitationToken::random().map_err(CreateInvitationError::Random)?;
        self.database
            .query(async |connection| {
                sqlx::query!(
                    "INSERT INTO invitations (token_hash, grants_admin, expires_at)
                     VALUES ($1, $2, now() + make_interval(secs => $3))",
                    hash(token.as_str()),
                    grants_admin,
                    validity.seconds(),
                )
                .execute(connection)
                .await
            })
            .await?;
        Ok(token)
    }

    /// Whether the invitation with this token can be used now.
    pub async fn is_invitation_open(&self, token: &str) -> Result<bool, sqlx::Error> {
        self.database
            .query(async |connection| {
                sqlx::query_scalar!(
                    r#"SELECT EXISTS (
                           SELECT FROM invitations
                           WHERE token_hash = $1
                               AND used_at IS NULL
                               AND revoked_at IS NULL
                               AND (expires_at IS NULL OR expires_at > now())
                       ) AS "open!""#,
                    hash(token),
                )
                .fetch_one(connection)
                .await
            })
            .await
    }

    /// Everything that is wrong with the values of a new user.
    pub async fn problems(&self, new_user: &NewUser) -> Result<Problems, sqlx::Error> {
        let mut problems = new_user.problems();
        self.database
            .query(async |connection| {
                add_taken(&mut problems, &new_user.values(), connection).await
            })
            .await?;
        Ok(problems)
    }

    /// Creates the user that the invitation allows and uses it up.
    pub async fn accept_invitation(
        &self,
        token: &str,
        new_user: &NewUser,
    ) -> Result<User, AcceptError> {
        // Before anything else, so that without an invitation nobody learns which names are taken
        // or makes the server hash passwords.
        if !self.is_invitation_open(token).await? {
            return Err(AcceptError::InvalidInvitation);
        }
        let problems = self.problems(new_user).await?;
        if !problems.is_empty() {
            return Err(AcceptError::Rejected(problems));
        }
        // Outside the transaction, which has to be short.
        let password_hash = self.hasher.hash(&new_user.password).await?;
        let values = new_user.values();
        self.database
            .transaction(async |transaction| {
                // Whoever comes second waits for the lock and then finds the invitation used.
                let invitation = sqlx::query!(
                    "SELECT id, grants_admin FROM invitations
                     WHERE token_hash = $1
                         AND used_at IS NULL
                         AND revoked_at IS NULL
                         AND (expires_at IS NULL OR expires_at > now())
                     FOR UPDATE",
                    hash(token),
                )
                .fetch_optional(&mut **transaction)
                .await?
                .ok_or(AcceptError::InvalidInvitation)?;
                let user_id = sqlx::query_scalar!(
                    "INSERT INTO users (username, display_name, is_instance_admin)
                     VALUES ($1, $2, $3) RETURNING id",
                    values.username,
                    values.display_name,
                    invitation.grants_admin,
                )
                .fetch_one(&mut **transaction)
                .await
                .map_err(taken_meanwhile)?;
                sqlx::query!(
                    "INSERT INTO email_addresses (user_id, address, is_primary)
                     VALUES ($1, $2, true)",
                    user_id,
                    values.email,
                )
                .execute(&mut **transaction)
                .await
                .map_err(taken_meanwhile)?;
                sqlx::query!(
                    "INSERT INTO passwords (user_id, hash) VALUES ($1, $2)",
                    user_id,
                    password_hash,
                )
                .execute(&mut **transaction)
                .await?;
                sqlx::query!(
                    "UPDATE invitations SET used_at = now(), used_by = $2 WHERE id = $1",
                    invitation.id,
                    user_id,
                )
                .execute(&mut **transaction)
                .await?;
                Ok(User {
                    username: values.username.clone(),
                    is_instance_admin: invitation.grants_admin,
                })
            })
            .await
    }
}

/// Turns a violated uniqueness into the problem that the check before would have found.
fn taken_meanwhile(error: sqlx::Error) -> AcceptError {
    let mut problems = Problems::default();
    match error
        .as_database_error()
        .and_then(|error| error.constraint())
    {
        Some("users_username_key") => problems.username = Some(UsernameProblem::Taken),
        Some("email_addresses_address") => problems.email = Some(EmailProblem::Taken),
        _ => return AcceptError::Database(error),
    }
    AcceptError::Rejected(problems)
}

#[cfg(test)]
mod tests {
    use ferrix_db::test_database::TestDatabase;

    use super::*;
    use crate::password::Hasher;

    #[tokio::test]
    async fn without_a_place_to_hash_the_password_the_invitation_stays_open() {
        let database = TestDatabase::migrated().await.expect("a test database");
        let accounts = Accounts {
            database: ferrix_db::connect(database.url())
                .await
                .expect("a connection"),
            hasher: Hasher::new(0, Duration::from_millis(10)),
        };
        let token = accounts
            .create_invitation(true, Validity::RECOMMENDED)
            .await
            .expect("an invitation");
        let user = NewUser {
            username: "ada".to_owned(),
            display_name: "Ada Lovelace".to_owned(),
            email: "ada@example.com".to_owned(),
            password: "correct horse battery".to_owned(),
        };

        let result = accounts.accept_invitation(token.as_str(), &user).await;

        assert!(matches!(result, Err(AcceptError::Busy)), "{result:?}");
        let open = accounts.is_invitation_open(token.as_str()).await;
        assert!(open.expect("an answer"));
    }

    #[test]
    fn more_than_7_days_and_no_end_are_unsafe() {
        let lasting = |time| Validity::lasting(time).expect("a valid time");

        assert!(!lasting(Duration::from_secs(1)).is_unsafe());
        assert!(!lasting(7 * DAY).is_unsafe());
        assert!(!Validity::RECOMMENDED.is_unsafe());
        assert!(lasting(7 * DAY + Duration::from_secs(1)).is_unsafe());
        assert!(Validity::Unlimited.is_unsafe());
    }

    #[test]
    fn a_time_without_meaning_is_refused() {
        assert_eq!(
            Validity::lasting(Duration::from_millis(999)),
            Err(ValidityError::TooShort)
        );
        assert_eq!(
            Validity::lasting(Validity::LONGEST + Duration::from_secs(1)),
            Err(ValidityError::TooLong)
        );
    }
}
