mod app;
mod auth;
mod cli;
// Topcoat UI components (`topcoat ui add`): not every variant is used.
#[allow(dead_code)]
mod components;
mod db;
mod errors;
mod logging;
mod models;
mod tasks;
mod ui;

use std::process::exit;

#[tokio::main]
async fn main() {
    logging::init();
    let mut db = db::connect()
        .await
        .expect("failed to connect to the database");

    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        None => {
            topcoat::start(app::router().with(db).build())
                .await
                .unwrap();
            return;
        }
        Some("toasty") => toasty_cli::ToastyCli::new(db)
            .parse_from(args)
            .await
            .map_err(|error| format!("{error:#}")),
        Some("seed") => cli::seed(&mut db)
            .await
            .map_err(|error| format!("{error:#}")),
        Some("users") => cli::users(&mut db, &args[1..]).await,
        Some(_) => Err(cli::USAGE.to_owned()),
    };
    if let Err(message) = result {
        eprintln!("{message}");
        exit(1);
    }
}
