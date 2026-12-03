//! The database models. `toasty::models!(crate::*)` in `db.rs` finds them here.
//!
//! Toasty creates neither foreign keys nor CHECK constraints, so the migration
//! that creates these tables adds them by hand. Keep the enums and the length
//! limits in step with those constraints.

pub mod session;
pub mod task;
pub mod user;

pub use session::Session;
pub use task::{Task, TaskStatus};
pub use user::{Role, User};
