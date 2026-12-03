# sandbox-topcoat

Task management application built with Rust, [Topcoat](https://crates.io/crates/topcoat) (server-rendered views, module-based routing, browser runtime, Tailwind CSS), [Toasty](https://crates.io/crates/toasty), and PostgreSQL. It has the same CRUD features and roughly the same UI as `sandbox-rails-hotwire`, `sandbox-rails-vuejs-inertia`, `sandbox-bun-hono-react-router`, and `sandbox-nextjs`.

## Requirements

- Docker Desktop (or another Docker Compose-compatible engine)

Rust, the Topcoat CLI, and Node.js are not needed on the host. Everything runs in containers.

## Getting Started

Start the development server. `bin/setup` installs the Git hooks, applies the database migrations, seeds the development data, and runs `topcoat dev` (rebuild, restart, and live reload on source changes):

```sh
docker compose up
```

The first start compiles every dependency and takes a few minutes. The application is then available at <http://localhost:3005>. Inside the container the app listens on 3000; Compose publishes it on host port 3005 so it can run next to the other sandboxes. Live reload uses port 59039.

Open <http://localhost:3005>. You are sent to the login page. Sign in with one of the development users (local development only):

| Email address | Password |
| --- | --- |
| `alice@example.com` | `password` |
| `bob@example.com` | `password` |

`docker compose up` seeds them together with sample tasks. Seeding only adds what is missing, so it is safe to run again:

```sh
docker compose run --rm app cargo run -- seed
```

Each user sees only their own tasks. Admins see and manage every task. Grant or revoke the admin role; the change applies on the next request:

```sh
docker compose run --rm app cargo run -- users grant-admin alice@example.com
```

```sh
docker compose run --rm app cargo run -- users revoke-admin alice@example.com
```

There is no sign-up page or password reset.

## Dev Container

Open the repository in VS Code and choose **Dev Containers: Reopen in Container**. It attaches to the `app` service (with `postgres`) and starts the development server as `docker compose up` does; the app is at <http://localhost:3005>. Inside the container, run commands directly (for example `cargo clippy`). Run the test suite from the host with `docker compose --profile test run --rm test`.

## Logs

The app writes JSON lines to standard output, one line per request plus other log entries. Follow them with:

```sh
docker compose logs -f app
```

Set the minimum level with `LOG_LEVEL` (`trace`, `debug`, `info`, `warn`, `error`; default `info`), for example `LOG_LEVEL=debug docker compose up`. See the Logging section of `AGENTS.md` for the fields.

## Database

PostgreSQL 17 runs in the `postgres` service. It is published on host port 5437 for GUI clients (user `user`, password `password`, database `sandbox_topcoat_development`).

The schema comes from Toasty migrations in `toasty/`. After changing a model in `src/models/`, generate a migration, then apply it:

```sh
docker compose run --rm app cargo run -- toasty migration generate
```

```sh
docker compose run --rm app cargo run -- toasty migration apply
```

Toasty does not generate foreign keys, CHECK constraints, or column defaults. Add them to the generated SQL by hand (see the Database section of `AGENTS.md`).

Open a database console:

```sh
docker compose exec postgres psql -U user sandbox_topcoat_development
```

## Testing

| Layer | Location | Tooling |
| --- | --- | --- |
| Unit | `#[cfg(test)]` modules in `src/` | `cargo test` |
| HTTP integration | `tests/http/` | `cargo test` driving the router in process, against the test database |

Run the whole suite. The `test` service recreates and migrates the `sandbox_topcoat_test` database, bundles the assets, and runs `cargo test`:

```sh
docker compose --profile test run --rm test
```

Arguments are passed to `cargo test`, for example to run one test file or the tests whose names match a filter:

```sh
docker compose --profile test run --rm test --test http
```

```sh
docker compose --profile test run --rm test authorization
```

There are no browser (end-to-end) tests.

## Code Quality

Format the code (rustfmt, then Topcoat's formatter for `view!` and other macro bodies):

```sh
docker compose run --rm --no-deps app topcoat fmt --rustfmt
```

Run Clippy:

```sh
docker compose run --rm --no-deps app cargo clippy --all-targets -- -D warnings
```

A pre-commit hook (lefthook, `lefthook.yml`) formats the staged Rust files, re-stages them, and runs Clippy. `docker compose up` installs it. To install it without starting the server:

```sh
docker compose run --rm --no-deps app git config core.hooksPath .githooks
```

From the host the hook runs inside the `app` container, so Docker must be running when you commit.

## Deployment

`Dockerfile` builds the production image: a release binary and its asset bundle on Debian slim, running as a non-root user.

```sh
docker build -t sandbox-topcoat .
```

Apply the migrations, then start the server:

```sh
docker run --rm -e DATABASE_URL=postgresql://... sandbox-topcoat sandbox-topcoat toasty migration apply
```

```sh
docker run -d -p 3000:3000 -e DATABASE_URL=postgresql://... sandbox-topcoat
```

The session cookie is `Secure`, so serve the app over HTTPS (browsers accept it on `http://localhost` only). `/up` is the health check endpoint.

## Environment Variables

| Variable | Description |
| --- | --- |
| `DATABASE_URL` | PostgreSQL connection URL. Docker Compose sets it for the `app` and `test` services |
| `HOST`, `PORT` | Address the server listens on. Compose and the production image use `0.0.0.0:3000` |
| `LOG_LEVEL` | Minimum log level (`trace`, `debug`, `info`, `warn`, `error`). Defaults to `info`; the `test` service defaults to `warn`. Docker Compose forwards the host value |
