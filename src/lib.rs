//! A task manager built with Topcoat and Toasty. `main.rs` is the command
//! line; the library holds the application so integration tests in `tests/`
//! can drive the router in-process.

pub mod app;
pub mod auth;
pub mod cli;
// Topcoat UI components (`topcoat ui add`): not every variant is used.
#[allow(dead_code)]
mod components;
pub mod db;
mod errors;
pub mod logging;
pub mod models;
pub mod tasks;
mod ui;
