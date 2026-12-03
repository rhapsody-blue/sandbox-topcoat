mod app;
// Topcoat UI components (`topcoat ui add`): not every variant is used.
#[allow(dead_code)]
mod components;
mod db;

#[tokio::main]
async fn main() {
    let db = db::connect()
        .await
        .expect("failed to connect to the database");

    // `cargo run -- toasty migration <command>` manages the database schema.
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "toasty") {
        if let Err(error) = toasty_cli::ToastyCli::new(db).parse_from(args).await {
            eprintln!("{error:#}");
            std::process::exit(1);
        }
        return;
    }

    topcoat::start(app::router().with(db).build())
        .await
        .unwrap();
}
