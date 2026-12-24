//! Invitations against a real PostgreSQL.

#![allow(clippy::expect_used, clippy::panic)]

use std::time::Duration;

use ferrix_accounts::{
    AcceptError, Accounts, EmailProblem, InvitationToken, NewUser, PasswordProblem, Problems, User,
    UsernameProblem, Validity,
};
use ferrix_db::test_database::TestDatabase;
use sqlx::{AssertSqlSafe, Connection, PgConnection};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const PASSWORD: &str = "correct horse battery";

struct Instance {
    accounts: Accounts,
    database: TestDatabase,
}

impl Instance {
    async fn new() -> Self {
        let database = TestDatabase::migrated().await.expect("a test database");
        let connections = ferrix_db::connect(database.url())
            .await
            .expect("a connection");
        Self {
            accounts: Accounts::new(connections),
            database,
        }
    }

    async fn invite(&self) -> InvitationToken {
        self.invite_for(Validity::lasting(DAY).expect("a day is valid"))
            .await
    }

    async fn invite_for(&self, validity: Validity) -> InvitationToken {
        self.accounts
            .create_invitation(true, validity)
            .await
            .expect("an invitation")
    }

    async fn is_open(&self, token: &InvitationToken) -> bool {
        self.accounts
            .is_invitation_open(token.as_str())
            .await
            .expect("an answer")
    }

    async fn accept(&self, token: &InvitationToken, user: &NewUser) -> Result<User, AcceptError> {
        self.accounts.accept_invitation(token.as_str(), user).await
    }

    /// What `accept` finds wrong with `user`.
    async fn problems(&self, token: &InvitationToken, user: &NewUser) -> Problems {
        match self.accept(token, user).await {
            Err(AcceptError::Rejected(problems)) => problems,
            other => panic!("expected problems: {other:?}"),
        }
    }

    /// The value of the SQL expression as text.
    async fn select(&self, expression: &str) -> String {
        let mut connection = PgConnection::connect(self.database.url())
            .await
            .expect("a connection");
        sqlx::query_scalar(AssertSqlSafe(format!("SELECT ({expression})::text")))
            .fetch_one(&mut connection)
            .await
            .expect("a value")
    }

    async fn execute(&self, statement: &'static str) {
        let mut connection = PgConnection::connect(self.database.url())
            .await
            .expect("a connection");
        sqlx::query(statement)
            .execute(&mut connection)
            .await
            .expect("the statement should succeed");
    }
}

fn ada() -> NewUser {
    NewUser {
        username: "ada".to_owned(),
        display_name: "Ada Lovelace".to_owned(),
        email: "ada@example.com".to_owned(),
        password: PASSWORD.to_owned(),
    }
}

#[tokio::test]
async fn an_invitation_creates_an_instance_admin_with_a_primary_address_and_a_hashed_password() {
    let instance = Instance::new().await;
    let token = instance.invite().await;

    let user = instance.accept(&token, &ada()).await.expect("a user");

    assert_eq!(user.username, "ada");
    assert!(user.is_instance_admin);
    let stored =
        "SELECT concat_ws('|', username, display_name, is_instance_admin, address, is_primary)
        FROM users JOIN email_addresses ON user_id = users.id";
    assert_eq!(
        instance.select(stored).await,
        "ada|Ada Lovelace|t|ada@example.com|t"
    );
    let hash = instance.select("SELECT hash FROM passwords").await;
    // The parameters that OWASP names as the minimum.
    assert!(
        hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{hash}"
    );
}

#[tokio::test]
async fn an_invitation_without_admin_rights_creates_an_ordinary_user() {
    let instance = Instance::new().await;
    let token = instance
        .accounts
        .create_invitation(false, Validity::Unlimited)
        .await
        .expect("an invitation");

    let user = instance.accept(&token, &ada()).await.expect("a user");

    assert!(!user.is_instance_admin);
    assert_eq!(
        instance.select("SELECT is_instance_admin FROM users").await,
        "false"
    );
}

#[tokio::test]
async fn an_invitation_works_once() {
    let instance = Instance::new().await;
    let token = instance.invite().await;
    assert!(instance.is_open(&token).await);
    instance.accept(&token, &ada()).await.expect("a user");

    let grace = NewUser {
        username: "grace".to_owned(),
        email: "grace@example.com".to_owned(),
        ..ada()
    };
    let second = instance.accept(&token, &grace).await;

    assert!(
        matches!(second, Err(AcceptError::InvalidInvitation)),
        "{second:?}"
    );
    assert!(!instance.is_open(&token).await);
    assert_eq!(instance.select("SELECT count(*) FROM users").await, "1");
}

#[tokio::test(flavor = "multi_thread")]
async fn only_one_of_several_people_can_use_an_invitation_at_the_same_moment() {
    let instance = Instance::new().await;
    let token = instance.invite().await;
    let people = ["ada", "grace", "edsger", "barbara"].map(|name| NewUser {
        username: name.to_owned(),
        email: format!("{name}@example.com"),
        ..ada()
    });
    // Everyone passes the first check and hashes the password before anyone finishes.
    let mut blocker = PgConnection::connect(instance.database.url())
        .await
        .expect("a connection");
    let mut lock = blocker.begin().await.expect("a transaction");
    sqlx::query("SELECT 1 FROM invitations FOR UPDATE")
        .execute(&mut *lock)
        .await
        .expect("the lock");

    let [first, second, third, fourth] = &people;
    let release = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
            WHERE datname = current_database() AND wait_event_type = 'Lock'";
        while instance.select(waiting).await != "4" {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        lock.commit().await.expect("the lock is released");
    };
    let (first, second, third, fourth, ()) = tokio::join!(
        instance.accept(&token, first),
        instance.accept(&token, second),
        instance.accept(&token, third),
        instance.accept(&token, fourth),
        release,
    );

    let results = [first, second, third, fourth];
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    for result in results.iter().filter(|result| result.is_err()) {
        assert!(
            matches!(result, Err(AcceptError::InvalidInvitation)),
            "{result:?}"
        );
    }
    assert_eq!(instance.select("SELECT count(*) FROM users").await, "1");
}

#[tokio::test]
async fn an_unknown_revoked_or_expired_invitation_is_not_valid() {
    let instance = Instance::new().await;
    let revoked = instance.invite().await;
    instance
        .execute("UPDATE invitations SET revoked_at = now()")
        .await;
    let expired = instance.invite().await;
    instance
        .execute(
            "UPDATE invitations SET expires_at = now() - interval '1 second'
             WHERE revoked_at IS NULL",
        )
        .await;

    for token in [revoked.as_str(), expired.as_str(), "unknown", ""] {
        let open = instance.accounts.is_invitation_open(token).await;
        assert!(!open.expect("an answer"), "{token}");
        let result = instance.accounts.accept_invitation(token, &ada()).await;
        assert!(
            matches!(result, Err(AcceptError::InvalidInvitation)),
            "{result:?}"
        );
        // Without an invitation, nobody learns what is wrong with the values either.
        let invalid = NewUser::default();
        let result = instance.accounts.accept_invitation(token, &invalid).await;
        assert!(
            matches!(result, Err(AcceptError::InvalidInvitation)),
            "{result:?}"
        );
    }
    assert_eq!(instance.select("SELECT count(*) FROM users").await, "0");
}

#[tokio::test]
async fn an_invitation_expires_after_the_chosen_time_or_never() {
    let instance = Instance::new().await;

    let limited = instance
        .invite_for(Validity::lasting(3 * DAY).expect("valid"))
        .await;
    let expires = "SELECT expires_at - created_at FROM invitations";
    assert_eq!(instance.select(expires).await, "3 days");
    assert!(instance.is_open(&limited).await);

    instance.execute("DELETE FROM invitations").await;
    let unlimited = instance.invite_for(Validity::Unlimited).await;
    let never = "SELECT expires_at IS NULL FROM invitations";
    assert_eq!(instance.select(never).await, "true");
    assert!(instance.is_open(&unlimited).await);
}

#[tokio::test]
async fn the_longest_validity_can_be_stored() {
    let instance = Instance::new().await;
    let longest = Validity::lasting(Validity::LONGEST).expect("valid");

    let token = instance.invite_for(longest).await;

    assert!(instance.is_open(&token).await);
}

#[tokio::test]
async fn the_token_is_long_unique_and_not_stored() {
    let instance = Instance::new().await;

    let first = instance.invite().await;
    let second = instance.invite().await;

    assert_ne!(first.as_str(), second.as_str());
    // 32 bytes in hexadecimal.
    assert_eq!(first.as_str().len(), 64);
    let rows = instance
        .select("SELECT string_agg(i::text, ' ') FROM invitations i")
        .await;
    assert!(!rows.contains(first.as_str()), "{rows}");
    assert!(!format!("{first:?}").contains(first.as_str()));
}

#[tokio::test]
async fn taken_names_and_addresses_are_refused_regardless_of_case() {
    let instance = Instance::new().await;
    let first = instance.invite().await;
    instance.accept(&first, &ada()).await.expect("a user");
    let token = instance.invite().await;

    let same = NewUser {
        username: "ADA".to_owned(),
        email: "Ada@Example.com".to_owned(),
        ..ada()
    };
    let problems = instance.problems(&token, &same).await;

    assert_eq!(problems.username, Some(UsernameProblem::Taken));
    assert_eq!(problems.email, Some(EmailProblem::Taken));
    // The invitation can still be used.
    assert!(instance.is_open(&token).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_or_address_taken_at_the_same_moment_is_refused() {
    let instance = Instance::new().await;
    let same_name = NewUser {
        email: "other@example.com".to_owned(),
        ..ada()
    };
    let same_address = NewUser {
        username: "other".to_owned(),
        ..ada()
    };
    let token = instance.invite().await;
    let mut blocker = PgConnection::connect(instance.database.url())
        .await
        .expect("a connection");
    let mut other = blocker.begin().await.expect("a transaction");
    // Not visible to the first check, but in the way of the insertion.
    sqlx::query(
        "WITH new AS (
             INSERT INTO users (username, display_name, is_instance_admin)
             VALUES ('ada', 'Ada', false) RETURNING id
         )
         INSERT INTO email_addresses (user_id, address, is_primary)
         SELECT id, 'ADA@example.com', true FROM new",
    )
    .execute(&mut *other)
    .await
    .expect("a user");

    let second_token = instance.invite().await;
    let release = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
            WHERE datname = current_database() AND wait_event_type = 'Lock'";
        while instance.select(waiting).await != "2" {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        other.commit().await.expect("the user is stored");
    };
    let (name, address, ()) = tokio::join!(
        instance.problems(&token, &same_name),
        instance.problems(&second_token, &same_address),
        release,
    );

    assert_eq!(name.username, Some(UsernameProblem::Taken));
    assert_eq!(address.email, Some(EmailProblem::Taken));
    assert!(instance.is_open(&token).await);
    assert_eq!(instance.select("SELECT count(*) FROM users").await, "1");
}

#[tokio::test]
async fn every_problem_is_reported_at_once_and_nothing_is_stored() {
    let instance = Instance::new().await;
    let token = instance.invite().await;

    let problems = instance.problems(&token, &NewUser::default()).await;

    assert!(problems.username.is_some());
    assert!(problems.display_name.is_some());
    assert!(problems.email.is_some());
    assert_eq!(problems.password, Some(PasswordProblem::Missing));
    assert!(instance.is_open(&token).await);
    assert_eq!(instance.select("SELECT count(*) FROM users").await, "0");
}

#[tokio::test]
async fn values_are_stored_without_surrounding_spaces_and_the_username_in_lower_case() {
    let instance = Instance::new().await;
    let token = instance.invite().await;
    let typed = NewUser {
        username: " Ada ".to_owned(),
        display_name: " Ada Lovelace ".to_owned(),
        email: " Ada@example.com ".to_owned(),
        password: PASSWORD.to_owned(),
    };

    instance.accept(&token, &typed).await.expect("a user");

    let stored = "SELECT concat_ws('|', username, display_name, address)
        FROM users JOIN email_addresses ON user_id = users.id";
    assert_eq!(
        instance.select(stored).await,
        "ada|Ada Lovelace|Ada@example.com"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_invitation_that_ends_while_someone_uses_it_creates_no_user() {
    let instance = Instance::new().await;
    for end in [
        "UPDATE invitations SET revoked_at = now()",
        "UPDATE invitations SET expires_at = now() - interval '1 minute'",
    ] {
        instance.execute("DELETE FROM invitations").await;
        let token = instance.invite().await;
        let mut other = PgConnection::connect(instance.database.url())
            .await
            .expect("a connection");
        let mut change = other.begin().await.expect("a transaction");
        sqlx::query(end)
            .execute(&mut *change)
            .await
            .expect("the change");

        // The first check still finds the invitation open, and the transaction waits for the change.
        let release = async {
            let waiting = "SELECT count(*) FROM pg_stat_activity
                WHERE datname = current_database() AND wait_event_type = 'Lock'";
            while instance.select(waiting).await != "1" {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            change.commit().await.expect("the change is stored");
        };
        let user = ada();
        let (result, ()) = tokio::join!(instance.accept(&token, &user), release);

        assert!(
            matches!(result, Err(AcceptError::InvalidInvitation)),
            "{end}: {result:?}"
        );
        assert_eq!(instance.select("SELECT count(*) FROM users").await, "0");
    }
}

#[tokio::test]
async fn values_that_postgresql_cannot_store_are_problems_and_no_failure() {
    let instance = Instance::new().await;
    let token = instance.invite().await;
    let user = NewUser {
        username: "a\0b".to_owned(),
        email: "a@b\0".to_owned(),
        ..ada()
    };

    let problems = instance.problems(&token, &user).await;

    assert_eq!(problems.username, Some(UsernameProblem::Invalid));
    assert_eq!(problems.email, Some(EmailProblem::Invalid));
}

#[tokio::test]
async fn the_tables_refuse_rows_that_contradict_the_rules() {
    let instance = Instance::new().await;
    let token = instance.invite().await;
    instance.accept(&token, &ada()).await.expect("a user");
    let mut connection = PgConnection::connect(instance.database.url())
        .await
        .expect("a connection");

    // A user can have several addresses, but only one primary one.
    sqlx::query(
        "INSERT INTO email_addresses (user_id, address, is_primary)
         SELECT id, 'second@example.com', false FROM users",
    )
    .execute(&mut connection)
    .await
    .expect("a second address");

    for (statement, constraint) in [
        (
            "INSERT INTO users (username, display_name, is_instance_admin)
             VALUES ('Grace', 'Grace', false)",
            "users_username_check",
        ),
        (
            "INSERT INTO email_addresses (user_id, address, is_primary)
             SELECT id, 'other@example.com', true FROM users",
            "email_addresses_primary",
        ),
        ("UPDATE invitations SET used_by = NULL", "invitations_check"),
        (
            "UPDATE invitations SET revoked_at = now()",
            "invitations_check1",
        ),
    ] {
        let error = sqlx::query(statement)
            .execute(&mut connection)
            .await
            .expect_err(statement);
        let violated = error
            .as_database_error()
            .and_then(|error| error.constraint());
        assert_eq!(violated, Some(constraint), "{statement}");
    }
}
