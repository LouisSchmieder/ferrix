//! The rules for passwords, and hashing them with Argon2id.

use std::sync::Arc;
use std::time::Duration;

use argon2::password_hash::PasswordHasher as _;
use argon2::{Algorithm, Argon2, Params, Version};
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use unicode_normalization::UnicodeNormalization;

/// Limits in characters, not bytes.
const SHORTEST: usize = 15;
const LONGEST: usize = 128;
/// How many characters a password needs besides the username.
const BESIDES_USERNAME: usize = 8;

/// One password per line, in lower case. `data/README.md` says where they come from.
const COMMON: &str = include_str!("../data/common-passwords.txt");

/// The memory of one hash in KiB. With the iterations, the minimum that OWASP recommends.
const MEMORY: u32 = 19 * 1024;
const ITERATIONS: u32 = 2;
const PARALLELISM: u32 = 1;
/// How many passwords this process hashes at the same time, which takes 19 MiB each.
const SIMULTANEOUS_HASHES: usize = 4;
/// How long a password waits for its turn.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// Why a password is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordProblem {
    Missing,
    TooShort,
    TooLong,
    /// Many people use it, so attackers try it first.
    Common,
    /// Hardly more than the username.
    ResemblesUsername,
}

/// The form in which a password is checked and hashed. The same characters can be typed as different
/// code points, depending on the device.
fn normalised(password: &str) -> String {
    password.nfc().collect()
}

/// `username` is in lower case, or empty if it is not valid itself.
pub(crate) fn problem(password: &str, username: &str) -> Option<PasswordProblem> {
    let password = normalised(password);
    let length = password.chars().count();
    if length == 0 {
        return Some(PasswordProblem::Missing);
    }
    if length < SHORTEST {
        return Some(PasswordProblem::TooShort);
    }
    if length > LONGEST {
        return Some(PasswordProblem::TooLong);
    }
    let password = password.to_lowercase();
    if COMMON.lines().any(|common| common == password) {
        return Some(PasswordProblem::Common);
    }
    if !username.is_empty()
        && password.contains(username)
        && password.replace(username, "").chars().count() < BESIDES_USERNAME
    {
        return Some(PasswordProblem::ResemblesUsername);
    }
    None
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum HashError {
    #[error("too many passwords are being hashed at the same time")]
    Busy,
    #[error("cannot hash a password: {0}")]
    Failed(String),
}

/// Hashes only a few passwords at the same time, so that many requests cannot exhaust the memory.
#[derive(Debug, Clone)]
pub(crate) struct Hasher {
    places: Arc<Semaphore>,
    longest_wait: Duration,
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new(SIMULTANEOUS_HASHES, LONGEST_WAIT)
    }
}

impl Hasher {
    pub(crate) fn new(simultaneous: usize, longest_wait: Duration) -> Self {
        Self {
            places: Arc::new(Semaphore::new(simultaneous)),
            longest_wait,
        }
    }

    /// The Argon2id hash with a random salt, in the PHC format.
    pub(crate) async fn hash(&self, password: &str) -> Result<String, HashError> {
        let place = timeout(self.longest_wait, Arc::clone(&self.places).acquire_owned())
            .await
            .map_err(|_| HashError::Busy)?
            .map_err(|error| HashError::Failed(error.to_string()))?;
        let password = normalised(password);
        spawn_blocking(move || {
            // Kept here, because the work goes on if the caller stops waiting.
            let _place = place;
            argon2id(&password)
        })
        .await
        .map_err(|error| HashError::Failed(error.to_string()))?
        .map_err(|error| HashError::Failed(error.to_string()))
    }
}

fn argon2id(password: &str) -> Result<String, argon2::password_hash::Error> {
    let params = Params::new(MEMORY, ITERATIONS, PARALLELISM, None)?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    Ok(argon2.hash_password(password.as_bytes())?.to_string())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use argon2::Argon2;
    use argon2::password_hash::PasswordVerifier;
    use argon2::password_hash::phc::PasswordHash;

    use super::{HashError, Hasher, PasswordProblem, SIMULTANEOUS_HASHES, problem};

    #[test]
    fn a_password_has_15_to_128_characters() {
        assert_eq!(problem("", "ada"), Some(PasswordProblem::Missing));
        assert_eq!(
            problem("fourteen chars", "ada"),
            Some(PasswordProblem::TooShort)
        );
        assert_eq!(problem("fifteen charact", "ada"), None);
        assert_eq!(problem(&"xy".repeat(64), "ada"), None);
        let too_long = format!("{}z", "xy".repeat(64));
        assert_eq!(problem(&too_long, "ada"), Some(PasswordProblem::TooLong));
    }

    #[test]
    fn characters_count_not_bytes_or_code_points() {
        // 14 characters in 28 bytes, then as 28 code points.
        assert_eq!(
            problem(&"ä".repeat(14), "ada"),
            Some(PasswordProblem::TooShort)
        );
        assert_eq!(
            problem(&"a\u{308}".repeat(14), "ada"),
            Some(PasswordProblem::TooShort)
        );
        assert_eq!(problem(&"ä".repeat(128), "ada"), None);
    }

    #[test]
    fn common_passwords_are_refused_regardless_of_case() {
        for password in ["passwordpassword", "PasswordPassword", "123456789012345"] {
            assert_eq!(
                problem(password, "ada"),
                Some(PasswordProblem::Common),
                "{password}"
            );
        }
        assert_eq!(problem("passwordpassword of ada", "ada"), None);
    }

    #[test]
    fn a_password_needs_8_characters_besides_the_username() {
        let username = "christopher.smith";
        for password in [
            "christopher.smith",
            "Christopher.Smith2026!!",
            "christopher.smithchristopher.smith",
            "1234christopher.smith567",
        ] {
            assert_eq!(
                problem(password, username),
                Some(PasswordProblem::ResemblesUsername),
                "{password}"
            );
        }
        assert_eq!(problem("christopher.smith12345678", username), None);
        assert_eq!(problem("a long enough sentence", ""), None);
    }

    #[tokio::test]
    async fn the_hash_belongs_to_the_password_however_it_was_typed() {
        let hasher = Hasher::default();

        let hash = hasher.hash("Käsekuchen am Sonntag").await.expect("a hash");
        let again = hasher.hash("Käsekuchen am Sonntag").await.expect("a hash");
        let decomposed = hasher
            .hash("Ka\u{308}sekuchen am Sonntag")
            .await
            .expect("a hash");

        assert_ne!(hash, again, "the salt is random");
        for hash in [hash, decomposed] {
            let hash = PasswordHash::new(&hash).expect("the PHC format");
            let verify =
                |password: &str| Argon2::default().verify_password(password.as_bytes(), &hash);
            assert!(verify("Käsekuchen am Sonntag").is_ok());
            assert!(verify("Kasekuchen am Sonntag").is_err());
        }
    }

    #[test]
    fn at_most_4_passwords_are_hashed_at_once_and_others_wait_5_seconds() {
        let hasher = Hasher::default();

        assert_eq!(hasher.places.available_permits(), 4);
        assert_eq!(hasher.longest_wait, Duration::from_secs(5));
    }

    #[tokio::test]
    async fn a_password_without_a_place_is_refused_after_a_while() {
        let hasher = Hasher::new(0, Duration::from_millis(10));

        let result = hasher.hash("correct horse battery").await;

        assert!(matches!(result, Err(HashError::Busy)), "{result:?}");
    }

    #[tokio::test]
    async fn a_hash_keeps_its_place_when_the_caller_stops_waiting() {
        let hasher = Hasher::default();
        assert_eq!(hasher.places.available_permits(), SIMULTANEOUS_HASHES);

        {
            let mut hash = std::pin::pin!(hasher.hash("correct horse battery"));
            // Starts the work, which takes many milliseconds, and drops the caller.
            let started = tokio::time::timeout(Duration::ZERO, &mut hash).await;
            assert!(started.is_err());
        }

        assert_eq!(hasher.places.available_permits(), SIMULTANEOUS_HASHES - 1);
        // The place becomes free again.
        let all = u32::try_from(SIMULTANEOUS_HASHES).expect("a small number");
        let places = hasher.places.acquire_many(all);
        let _all = tokio::time::timeout(Duration::from_secs(10), places)
            .await
            .expect("the hash ends")
            .expect("the places");
    }
}
