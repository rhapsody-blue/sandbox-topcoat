use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use toasty::stmt::{Timestamp, Uuid};

use super::{Session, Task};

/// What a user may do. Admins see and change every user's tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
#[column(rename_all = "lowercase", type = varchar(20))]
pub enum Role {
    User,
    Admin,
}

#[derive(Debug, toasty::Model)]
pub struct User {
    #[key]
    #[auto(uuid(v4))]
    pub id: Uuid,

    /// Stored trimmed and lowercased; see [`normalize_email_address`].
    #[unique]
    pub email_address: String,

    /// An Argon2id hash in PHC string format.
    pub password_digest: String,

    #[default(Role::User)]
    pub role: Role,

    #[auto]
    pub created_at: Timestamp,

    #[auto]
    pub updated_at: Timestamp,

    #[has_many]
    pub sessions: toasty::Deferred<Vec<Session>>,

    #[has_many(pair = owner)]
    pub tasks: toasty::Deferred<Vec<Task>>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    /// Whether `password` matches the stored digest.
    pub fn verify_password(&self, password: &str) -> bool {
        verify_password(password, &self.password_digest)
    }
}

/// Trims and lowercases an email address, so lookups ignore case and stray spaces.
pub fn normalize_email_address(email_address: &str) -> String {
    email_address.trim().to_lowercase()
}

/// Hashes a password with Argon2id and a random salt.
pub fn hash_password(password: &str) -> String {
    Argon2::default()
        .hash_password(password.as_bytes())
        .expect("hashing a password with the default parameters cannot fail")
        .to_string()
}

/// Whether `password` matches `digest`. A malformed digest never matches.
pub fn verify_password(password: &str, digest: &str) -> bool {
    PasswordHash::new(digest).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_email_addresses() {
        assert_eq!(
            normalize_email_address("  Alice@Example.COM "),
            "alice@example.com"
        );
    }

    #[test]
    fn verifies_only_the_hashed_password() {
        let digest = hash_password("password");
        assert!(digest.starts_with("$argon2id$"));
        assert!(verify_password("password", &digest));
        assert!(!verify_password("Password", &digest));
        assert!(!verify_password("password", "not a digest"));
    }
}
