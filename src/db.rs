//! The database connection.

use toasty::Db;
use topcoat::context::{Cx, context};

/// Opens the PostgreSQL database named by `DATABASE_URL` with every model in the
/// application.
///
/// The tables come from migrations in `toasty/`. After changing a model, generate a
/// migration with `cargo run -- toasty migration generate` and apply it with
/// `cargo run -- toasty migration apply`.
pub async fn connect() -> toasty::Result<Db> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    Db::builder()
        .models(toasty::models!(crate::*))
        .connect(&url)
        .await
}

/// Clones the database handle stored in the context. The clone uses the same
/// connection pool, so it is cheap to create.
#[allow(dead_code)] // Used by the pages added in Phase 3.
pub fn db(cx: &Cx) -> Db {
    context::<Db>(cx).clone()
}
