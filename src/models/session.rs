use toasty::stmt::{Timestamp, Uuid};

use super::User;

/// A signed-in browser. The cookie holds a random token; this row holds only its
/// SHA-256 hash, so a leaked database cannot be used to sign in.
#[derive(Debug, toasty::Model)]
pub struct Session {
    #[key]
    #[auto(uuid(v4))]
    pub id: Uuid,

    /// The 32-byte hash from `topcoat::session::TokenHash`.
    #[unique]
    pub token_hash: Vec<u8>,

    #[index]
    pub user_id: Uuid,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<User>,

    pub expires_at: Timestamp,

    pub ip_address: Option<String>,

    pub user_agent: Option<String>,

    #[auto]
    pub created_at: Timestamp,

    #[auto]
    pub updated_at: Timestamp,
}
