//! Commands run with `cargo run -- <command>` instead of starting the server.

use toasty::Db;

use crate::models::{Role, Task, TaskStatus, User, user};

pub const USAGE: &str = "\
Usage: sandbox-topcoat [COMMAND]

Without a command, starts the web server.

Commands:
  toasty migration <...>        Manage the database schema
  seed                          Add the development users and tasks (idempotent)
  users grant-admin <EMAIL>     Give a user the admin role
  users revoke-admin <EMAIL>    Take the admin role away";

/// The password of every seeded user. For local development only.
const SEED_PASSWORD: &str = "password";

/// Adds alice and bob with a few tasks. Running it again adds nothing new.
pub async fn seed(db: &mut Db) -> toasty::Result<()> {
    let alice = find_or_create_user(db, "alice@example.com").await?;
    let bob = find_or_create_user(db, "bob@example.com").await?;

    let tasks = [
        (
            &alice,
            "Prepare project proposal",
            Some("Outline goals, scope, and timeline."),
            TaskStatus::InProgress,
        ),
        (
            &alice,
            "Review pull requests",
            Some("Check the open PRs before the weekly sync."),
            TaskStatus::Todo,
        ),
        (&bob, "Set up CI pipeline", None, TaskStatus::Done),
    ];
    for (owner, title, description, status) in tasks {
        let existing = Task::filter(
            Task::fields()
                .owner_id()
                .eq(owner.id)
                .and(Task::fields().title().eq(title)),
        )
        .first()
        .exec(db)
        .await?;
        if existing.is_none() {
            toasty::create!(Task {
                title,
                description: description.map(str::to_owned),
                status,
                owner_id: owner.id,
            })
            .exec(db)
            .await?;
        }
    }

    println!("Seeded alice@example.com and bob@example.com (password: {SEED_PASSWORD}).");
    Ok(())
}

async fn find_or_create_user(db: &mut Db, email_address: &str) -> toasty::Result<User> {
    if let Some(user) = User::filter_by_email_address(email_address)
        .first()
        .exec(db)
        .await?
    {
        return Ok(user);
    }
    toasty::create!(User {
        email_address,
        password_digest: user::hash_password(SEED_PASSWORD),
    })
    .exec(db)
    .await
}

/// Runs `users grant-admin <EMAIL>` or `users revoke-admin <EMAIL>`.
pub async fn users(db: &mut Db, args: &[String]) -> Result<(), String> {
    let (role, email_address) = match args {
        [command, email_address] if command == "grant-admin" => (Role::Admin, email_address),
        [command, email_address] if command == "revoke-admin" => (Role::User, email_address),
        _ => return Err(USAGE.to_owned()),
    };

    let email_address = user::normalize_email_address(email_address);
    let mut user = User::filter_by_email_address(&email_address)
        .first()
        .exec(db)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("User not found: {email_address}"))?;
    user.update()
        .role(role)
        .exec(db)
        .await
        .map_err(|error| error.to_string())?;

    let role = if user.is_admin() { "admin" } else { "user" };
    println!("{email_address} is now {role}. It takes effect on the next request.");
    Ok(())
}
