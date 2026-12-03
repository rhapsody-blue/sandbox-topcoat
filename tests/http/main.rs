//! HTTP integration tests: requests go through the real router in-process
//! (`Router::handle`), against the PostgreSQL database in `DATABASE_URL`.
//!
//! Run them with `docker compose --profile test run --rm test`, which creates
//! and migrates the test database first. Every test creates its own users,
//! so tests can run in parallel against one database without cleanup.

mod auth;
mod authorization;
mod errors;
mod support;
mod tasks;
