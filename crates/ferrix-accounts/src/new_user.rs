//! What an invited person enters, and the rules for it.

use std::fmt;

use sqlx::PgConnection;

use crate::password::{self, PasswordProblem};

const LONGEST_DISPLAY_NAME: usize = 100;
/// The longest address that email servers have to accept.
const LONGEST_EMAIL: usize = 254;

/// The values of a new user as they were typed.
#[derive(Clone, Default)]
pub struct NewUser {
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub password: String,
}

/// Without the password.
impl fmt::Debug for NewUser {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("NewUser")
            .field("username", &self.username)
            .field("display_name", &self.display_name)
            .field("email", &self.email)
            .finish_non_exhaustive()
    }
}

/// Why the values of a new user are refused, at most one reason per value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Problems {
    pub username: Option<UsernameProblem>,
    pub display_name: Option<DisplayNameProblem>,
    pub email: Option<EmailProblem>,
    pub password: Option<PasswordProblem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsernameProblem {
    Missing,
    /// Its length or its characters.
    Invalid,
    Taken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayNameProblem {
    Missing,
    TooLong,
    /// It contains control characters.
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailProblem {
    Missing,
    Invalid,
    Taken,
}

impl Problems {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The values as they are stored.
pub(crate) struct Values<'a> {
    pub(crate) username: String,
    pub(crate) display_name: &'a str,
    pub(crate) email: &'a str,
}

impl NewUser {
    pub(crate) fn values(&self) -> Values<'_> {
        Values {
            username: self.username.trim().to_ascii_lowercase(),
            display_name: self.display_name.trim(),
            email: self.email.trim(),
        }
    }

    /// Everything that is wrong, apart from names and addresses that are taken.
    pub(crate) fn problems(&self) -> Problems {
        let values = self.values();
        let username = username_problem(&values.username);
        let known_username = if username.is_none() {
            &*values.username
        } else {
            ""
        };
        Problems {
            username,
            display_name: display_name_problem(values.display_name),
            email: email_problem(values.email),
            password: password::problem(&self.password, known_username),
        }
    }
}

/// Adds which of the values belong to another user, for those that are valid.
pub(crate) async fn add_taken(
    problems: &mut Problems,
    values: &Values<'_>,
    connection: &mut PgConnection,
) -> Result<(), sqlx::Error> {
    // PostgreSQL cannot store some invalid values, such as the character NUL.
    let username = problems.username.is_none().then_some(&*values.username);
    let email = problems.email.is_none().then_some(values.email);
    let taken = sqlx::query!(
        r#"SELECT
               EXISTS (SELECT FROM users WHERE username = $1) AS "username!",
               EXISTS (SELECT FROM email_addresses WHERE lower(address) = lower($2)) AS "email!""#,
        username,
        email,
    )
    .fetch_one(connection)
    .await?;
    if taken.username {
        problems.username = Some(UsernameProblem::Taken);
    }
    if taken.email {
        problems.email = Some(EmailProblem::Taken);
    }
    Ok(())
}

/// 2 to 39 characters, with a letter or digit at both ends. The table of users checks the same.
fn username_problem(username: &str) -> Option<UsernameProblem> {
    if username.is_empty() {
        return Some(UsernameProblem::Missing);
    }
    let outer = |character: char| character.is_ascii_lowercase() || character.is_ascii_digit();
    let valid = (2..=39).contains(&username.len())
        && username
            .chars()
            .all(|character| outer(character) || matches!(character, '-' | '_' | '.'))
        && username.starts_with(outer)
        && username.ends_with(outer);
    (!valid).then_some(UsernameProblem::Invalid)
}

fn display_name_problem(name: &str) -> Option<DisplayNameProblem> {
    if name.is_empty() {
        Some(DisplayNameProblem::Missing)
    } else if name.chars().any(char::is_control) {
        Some(DisplayNameProblem::Invalid)
    } else if name.chars().count() > LONGEST_DISPLAY_NAME {
        Some(DisplayNameProblem::TooLong)
    } else {
        None
    }
}

/// Finds typing errors only, because nothing but an email shows whether an address exists.
fn email_problem(address: &str) -> Option<EmailProblem> {
    if address.is_empty() {
        return Some(EmailProblem::Missing);
    }
    let parts = address.split_once('@');
    let valid = address.len() <= LONGEST_EMAIL
        && !address.contains(|character: char| character.is_whitespace() || character.is_control())
        && parts.is_some_and(|(local, domain)| {
            !local.is_empty() && !domain.is_empty() && !domain.contains('@')
        });
    (!valid).then_some(EmailProblem::Invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_username_has_2_to_39_letters_digits_and_separators_inside() {
        for username in ["ab", "a1", "0-_.z", "a..b", &"a".repeat(39)] {
            assert_eq!(username_problem(username), None, "{username}");
        }
        assert_eq!(username_problem(""), Some(UsernameProblem::Missing));
        for username in [
            "a",
            &"a".repeat(40),
            "-a",
            "a-",
            "_a",
            "a_",
            ".a",
            "a.",
            "a b",
            "a/b",
            "ä1",
            "Ada",
            "a\0b",
        ] {
            assert_eq!(
                username_problem(username),
                Some(UsernameProblem::Invalid),
                "{username:?}"
            );
        }
    }

    #[test]
    fn a_display_name_has_1_to_100_characters() {
        assert_eq!(display_name_problem("ä"), None);
        assert_eq!(display_name_problem(&"ä".repeat(100)), None);
        assert_eq!(display_name_problem(""), Some(DisplayNameProblem::Missing));
        assert_eq!(
            display_name_problem(&"ä".repeat(101)),
            Some(DisplayNameProblem::TooLong)
        );
        assert_eq!(
            display_name_problem("Ada\0"),
            Some(DisplayNameProblem::Invalid)
        );
    }

    #[test]
    fn an_email_address_has_something_on_both_sides_of_one_at_sign() {
        let longest = format!("{}@example.com", "a".repeat(242));
        for address in ["a@b", "ada+git@example.com", &longest] {
            assert_eq!(email_problem(address), None, "{address}");
        }
        assert_eq!(email_problem(""), Some(EmailProblem::Missing));
        let too_long = format!("a{longest}");
        for address in [
            "ada",
            "@example.com",
            "ada@",
            "a@b@c",
            "a b@c",
            "a@b\0",
            &too_long,
        ] {
            assert_eq!(
                email_problem(address),
                Some(EmailProblem::Invalid),
                "{address:?}"
            );
        }
    }

    #[test]
    fn the_debug_form_does_not_contain_the_password() {
        let user = NewUser {
            password: "correct horse battery".to_owned(),
            ..NewUser::default()
        };
        assert!(!format!("{user:?}").contains("horse"));
    }
}
