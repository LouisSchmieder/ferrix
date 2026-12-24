//! Users, their email addresses and passwords, and the invitations through which they join.

mod invitations;
mod new_user;
mod password;

pub use invitations::{
    AcceptError, CreateInvitationError, InvitationToken, User, Validity, ValidityError,
};
pub use new_user::{DisplayNameProblem, EmailProblem, NewUser, Problems, UsernameProblem};
pub use password::PasswordProblem;

use ferrix_db::Database;
use password::Hasher;

/// The accounts of the instance. Clones share the connections and the limit on password hashing.
#[derive(Debug, Clone)]
pub struct Accounts {
    database: Database,
    hasher: Hasher,
}

impl Accounts {
    pub fn new(database: Database) -> Self {
        Self {
            database,
            hasher: Hasher::default(),
        }
    }
}
