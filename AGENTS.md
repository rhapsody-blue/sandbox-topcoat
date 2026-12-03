# Agent guidance

## Documentation maintenance

- Keep `README.md` (how to run things) and this file (how the code is organized and why) in sync with the code. Update them in the same change that makes them stale.

## Project overview

A task management demo with the same CRUD features as `sandbox-rails-hotwire` (the main reference for behavior and UI), `sandbox-rails-vuejs-inertia`, `sandbox-bun-hono-react-router`, and `sandbox-nextjs`. It is built with Rust and Topcoat: server-rendered `view!` templates, routes derived from the module tree, the Topcoat browser runtime for the little client-side behavior there is, Tailwind CSS v4, Toasty, and PostgreSQL. Users sign in with an email address and password and see only their own tasks unless they are admins. There is no JSON API.

## Runtime and dependencies

- Rust 1.100 in the images (`rust-version = "1.99"` in `Cargo.toml`), edition 2024. The host toolchain is not used: run everything through Docker Compose (`docker compose run --rm app ...`).
- Main crates: `topcoat` 0.12 (features listed in `Cargo.toml`; `default-features = false`), `toasty` / `toasty-cli` 0.11 (PostgreSQL, jiff), `argon2` 0.6, `tracing` + `tracing-subscriber`, `serde_json` (`preserve_order`, so log fields keep their order).
- `[profile.dev.package.argon2]` and `blake2` use `opt-level = 3`. Unoptimized Argon2 makes every login and test take seconds.
- Crates and build output live in named volumes (`cargo-registry`, `cargo-git`, `target`). The `target` volume keeps builds fast on macOS and separate from a host-side `target/`.
- `Dockerfile.dev` is the development and test image: Rust with rustfmt and Clippy, the Topcoat CLI (`cargo install topcoat-cli`, installed under `/usr/local` because `CARGO_HOME` is shadowed by the volumes), lefthook (checksum-verified download), `postgresql-client` (for `bin/test`), and `socat` (see Live reload).
- `Dockerfile` is the multi-stage production image. The build stage runs `topcoat asset bundle --release --out /dist/assets`, which builds the release binary and writes its asset bundle. The runtime stage is `debian:bookworm-slim` with the binary in `/usr/local/bin/sandbox-topcoat`, the bundle in `/usr/local/bin/assets` (it must sit next to the executable), and `toasty/` in `/app` for `sandbox-topcoat toasty migration apply`. It runs as the `app` user (uid 1000) on `0.0.0.0:3000`.
- The `app` service runs `bin/setup`: set `core.hooksPath`, `cargo run -- toasty migration apply`, `cargo run -- seed`, then `exec bin/dev` (`topcoat dev`).

### Upgrading Topcoat

The project tracks the latest Topcoat release, but upgrades are manual:

1. Bump `topcoat` in both `[dependencies]` and `[build-dependencies]` of `Cargo.toml`. Topcoat is pre-1.0, so a minor bump (0.12 → 0.13) is a breaking change that `cargo update` never makes; read the changelog first.
2. Bump `TOPCOAT_CLI_VERSION` in `Dockerfile.dev` **and** `Dockerfile` to the same version, then rebuild: `docker compose build`.
3. If the UI components or theme changed upstream, run `topcoat ui` (state in `components.toml`) and review the diff in `src/components/` and `styles.css`. Local changes to those files show up as conflicts.
4. Run the formatter, Clippy, and the test suite, and click through the app.

### Live reload

- `topcoat dev` serves its live-reload script and WebSocket on `127.0.0.1:59039`, a fixed address that the page loads directly (`topcoat::dev::script()`; it renders nothing in release builds). Docker cannot publish a port bound to the container's loopback, so `bin/dev` starts `socat` to relay the container's own address on port 59039 to it. Compose publishes 59039.
- rust-analyzer in the dev container builds into its own target directory (`rust-analyzer.cargo.targetDir`), so it does not hold Cargo's build lock while `topcoat dev` rebuilds.

## Dev container

- `.devcontainer/devcontainer.json` reuses `compose.yaml`, matching the other sandboxes. It attaches to the `app` service (workspace `/app`), also starts `postgres`, and keeps the service's own command (`overrideCommand: false`), so `bin/setup` and `topcoat dev` start as usual. The app is reached at `localhost:3005`.
- Extensions: rust-analyzer (check command `clippy`), Even Better TOML, and Tailwind CSS IntelliSense (pointed at `styles.css`, Rust treated as HTML).
- Inside the dev container, run commands directly (`cargo clippy`, `topcoat fmt`) instead of `docker compose run --rm app ...`. Run the test suite from the host (`docker compose --profile test run --rm test`), because it needs the test database URL.
- `Dockerfile.dev` marks `/app` as a git `safe.directory`, because the bind-mounted repository is owned by the host user.

## Application structure

- **`src/main.rs`**: the binary's commands. No argument starts the server (`topcoat::start`, which reads `HOST` and `PORT`); `toasty ...` runs the Toasty CLI; `seed` loads the development data; `users grant-admin|revoke-admin EMAIL` changes a role.
- **`src/lib.rs`**: the library the binary and the HTTP tests share.
- **Routing** (`src/app.rs`, `module_router!()`): paths come from the module tree under `src/app/`.

  | Module | Handlers | Path |
  | --- | --- | --- |
  | `app` | root layout (HTML document, default metadata) | — |
  | `app::_main` | sidebar layout, `home` (task list) | `/` (`_main` is a group: no path segment) |
  | `app::_main::tasks::new` | `new` (GET), `create` (POST) | `/tasks/new` |
  | `app::_main::tasks::task_id` | `show` | `/tasks/{task_id}` (`module_param!(pub task_id)`) |
  | `app::_main::tasks::task_id::edit` | `edit` (GET), `update` (POST) | `/tasks/{task_id}/edit` |
  | `app::_main::tasks::task_id::delete` | `destroy` (POST) | `/tasks/{task_id}/delete` |
  | `app::login` | `new` (GET), `create` (POST) | `/login` |
  | `app::logout` | POST | `/logout` |
  | `app::up` | health check, plain `OK` | `/up` |

  Forms use plain `POST` (there are no PUT/DELETE forms). Successful writes redirect with `303 See Other`; invalid forms re-render with `422`.
- **Router layers and context** (`router_with_assets` in `src/app.rs`): `.discover()` (runtime procedures and other explicit-path routes), the asset bundle, `LoginRateLimiter`, `SessionLifetime` (30 days), `CookieLayer`, `crate::errors::layer()`, and `RuntimeLayer` (registered last). The server and the tests add the Toasty `Db` with `.with(db)`; read it with `crate::db::db(cx)`.
- **`src/models/`**: Toasty models `User`, `Session`, and `Task`. `TaskStatus` and `TaskPriority` are stored upper case (`TODO`, `IN_PROGRESS`, `DONE` / `LOW`, `MEDIUM`, `HIGH`) to match the other sandboxes; `Role` is `user` / `admin`. `priority` and `due_date` exist in the schema but are not shown or accepted in the UI.
- **`src/tasks.rs`**: task queries and validation, independent of the HTTP layer.
  - `TaskForm::validate()` trims the title, turns a blank description into `None`, and returns `ValidTask` or `FieldErrors` with the shared messages ("Title is required", "Title must be 200 characters or less", "Description must be 2000 characters or less", "Status is not a valid status"). New tasks always start as `TODO`; the status select appears only when editing.
  - `visible_to` and `find_visible` hold the authorization rule (below).
- **`src/ui.rs`**: lucide icons (`ui::icons`, from `iconify::include!`), the `alert`, `logo`, `back_link`, and `page_header` components, and shared class sets (`PAGE_WIDE`, `PAGE_NARROW`, `CARD`, `FIELD`).
- **`src/components/`**: Topcoat UI components (`button`, `card`, `input`) installed by `topcoat ui` and tracked in `components.toml`. Treat them as vendored: prefer wrapping them in `src/ui.rs` over editing them.
- **Page titles**: the root layout sets "Task Manager" and the description; pages override it with `#[page(with(crate::app::title("...")))]` ("New Task | Task Manager", ...). Metadata is fixed per route, so the show page's title cannot contain the task title.
- **Delete confirmation** (`delete_button` in `src/app/_main/tasks.rs`): the delete form opens a modal driven by a runtime signal (`signal`, `@click`, `:hidden`) instead of `window.confirm`. It shows "Delete task?", the task title, Cancel, and a destructive "Delete task" button that submits the form. The list uses the compact (icon) variant.

## Authentication and authorization

### Authentication (`src/auth.rs`)

- Email and password, implemented in the app. Passwords are hashed with Argon2id (`argon2` defaults, PHC strings in `users.password_digest`). `authenticate` verifies against a dummy hash when the email is unknown, so response times do not reveal which addresses exist. Email addresses are trimmed and lowercased.
- Signing in starts a Topcoat session (`session::start`): a random token in the `__Host-session` cookie (`Secure`, `HttpOnly`, `SameSite=Lax`). Only its hash (`session::token_hash`, 32 bytes) is stored in `sessions.token_hash`, with the user, expiry, IP address, and user agent. Logging out deletes the row and the cookie, so a session can be revoked by deleting its row.
- Sessions expire 30 days after login (`SessionLifetime`); the cookie and the row expire together. `current_user` (memoized per request) ignores expired rows.
- `require_user` redirects signed-out requests to `/login` with `303`. For a `GET` other than `/`, it adds `?return_to=PATH`, and the login form sends the user back there. `safe_return_path` accepts only local paths (rejects `//`, `/\`, and control characters).
- Login attempts are rate limited: 10 per 3 minutes per IP (`LoginRateLimiter`, in memory, per process). Over the limit, the form answers `429` with "Too many attempts. Try again later."; wrong credentials answer `422` with "Try another email address or password."
- Visiting `/login` while signed in redirects to `/`. There is no sign-up, password reset, or password change. Development users come from `cargo run -- seed`.
- Topcoat's `OriginPolicy` rejects cross-site `POST`s with `403`, which is the CSRF protection.

### Authorization

- `tasks::visible_to(cx, user)` is the single authorization rule: admins get every task; everyone else only their own (newest first).
- Every task page loads its task through `tasks::find_visible`. Malformed IDs, missing tasks, and other users' tasks all render "Task not found." with `404`, so other users' task IDs are not disclosed. Admins can view, edit, and delete every task.
- New tasks get `owner_id` from the signed-in user; it is never read from the form.
- Grant or revoke the admin role with `cargo run -- users grant-admin|revoke-admin EMAIL` (`src/cli.rs`). The role is read from the database on every request.
- The sidebar shows "Signed in as EMAIL", "(admin)" for admins, and the Log out button.

## Errors (`src/errors.rs`)

- `errors::layer()` is a `LayerFn` with path `None`, so it wraps every request, including ones that match no route (module `#[layer]`s only wrap matched handlers).
- Router errors become their usual responses (redirects, `403`, `405`, ...). A miss renders the "Page not found" page as a complete document (no sidebar, because no layout runs for a miss). Other errors render the "unexpected error" alert with a Retry link for `GET` requests, with status `500`.
- Task-specific misses ("Task not found.") are rendered by the task pages themselves, inside the sidebar layout.

## Styling

- Tailwind CSS v4 through Topcoat (`build.rs` renders `styles.css`; the page links `tailwind::stylesheet!()`). `styles.css` holds the theme tokens of `sandbox-rails-hotwire` (primary `#7466d9`, ...).
- There is no tailwind-merge. Do not pass classes that conflict with a component's defaults (a second `bg-*` or `px-*` does not override the first). Add a variant or a dedicated class set instead, as the delete buttons do.
- Icons are inline lucide SVGs (`build.rs` stages the set). The Geist font is served by Fontsource's CDN (jsdelivr).
- Format `view!` bodies with `topcoat fmt` (the pre-commit hook does it).

## Logging (`src/logging.rs`)

- JSON lines on stdout. Every line has `time` (UTC), `level`, `service: "sandbox-topcoat"`, `message`, then the event's own fields. Log with fields, e.g. `tracing::info!(message = "task.created", task_id = %id)`, not with interpolated strings.
- `errors::layer()` logs one line per request: `message: "request"`, `method`, `path` (query string removed), `status`, `duration_ms`. 5xx responses are logged at `level: "error"`.
- Never log error messages or form values above debug level: they can contain secrets or submitted data. The 500 page logs the error only at `debug`.
- `LOG_LEVEL` sets the minimum level (default `info`). An empty value counts as unset, because Compose passes one when the host has none.

## Database

- PostgreSQL 17 (Compose service `postgres`, host port 5437). `DATABASE_URL` names the database: `sandbox_topcoat_development` for `app`, `sandbox_topcoat_test` for `test`.
- Migrations live in `toasty/migrations/` (generate and apply with `cargo run -- toasty migration generate|apply`). Toasty creates tables, unique indexes, and UUID keys only. The foreign keys (`sessions.user_id` with `ON DELETE CASCADE`, `tasks.owner_id`), CHECK constraints (status, priority, role, title length), and column defaults are appended to the generated SQL by hand. Keep them in sync with the models and `src/tasks.rs` when adding migrations.
- Timestamps are `jiff::Timestamp` (`toasty::stmt::Timestamp`). `sessions.token_hash` is `BYTEA` (`Vec<u8>`).
- `cargo run -- seed` is idempotent: it adds alice, bob, and their sample tasks only when missing.

## Testing

- Unit tests sit next to the code (`#[cfg(test)]` in `src/tasks.rs`, `src/auth.rs`, `src/models/`). HTTP integration tests are one test binary, `tests/http/` (`main.rs` declares the modules).
- Run them with `docker compose --profile test run --rm test [cargo test args]`. `bin/test` recreates the test database (`DROP ... WITH (FORCE)`), applies the migrations, runs `topcoat asset bundle --out target/test-assets`, then `cargo test`.
- `tests/http/support.rs`:
  - `TestApp` builds the real router (`app::router_with_assets`) and calls `Router::handle` in process, with a cookie jar. Requests go to host `localhost`, and form posts carry `Origin: http://localhost` so they pass the origin check; `post_from` sends another `Origin`. The jar keeps the `Secure` session cookie, as a browser does on localhost, and drops cookies with `Max-Age=0`.
  - `sign_in`, `create_user` (unique email per call, optional admin), `create_task`, `find_task`, `set_status`. Tests share the database, so create your own users and data instead of relying on seeds or row counts.
- Gotchas:
  - The asset bundle is written by `topcoat dev` or `topcoat asset bundle`, not by `cargo build`. Test executables live under `target/debug/build/...`, not next to the app binary, so the tests load the bundle from `target/test-assets` explicitly.
  - `.discover()` also registers explicit-path routes defined in the test crate. The `/test/boom` route in `tests/http/errors.rs` (for the 500 page) is registered that way; do not add it to the router again.
- There are no browser tests. The confirmation modal and live reload are checked by hand.

## Code quality

- `topcoat fmt --rustfmt` (rustfmt, then `view!` bodies) and `cargo clippy --all-targets --locked -- -D warnings`. `[lints.clippy] all = "warn"`, `unsafe_code = "forbid"`.
- Git hooks: lefthook (`lefthook.yml`) formats staged `*.rs` files and re-stages them, then runs Clippy.
  - The entry point is `.githooks/pre-commit`; `bin/setup` sets `git config core.hooksPath .githooks`. Inside a container it runs `lefthook run pre-commit`; on the host it runs that in the `app` container (`docker compose run --rm --no-deps -T app ...`). Docker must be running to commit from the host.
  - Do not run `lefthook install`: it would replace the entry point with lefthook's own script, which needs lefthook on the host. Skip the hook once with `git commit --no-verify` (or `LEFTHOOK=0`).
- There is no CI.

## Known limitations

- The show and edit pages have fixed titles; Topcoat metadata cannot depend on the task.
- The delete modal is a plain overlay: it closes with Cancel but not with Escape or a click outside, and it does not trap focus.
- The login rate limit is in memory and per process; it resets on restart and is not shared between instances.
- The Geist font loads from a CDN, so pages need internet access to render in that font.
- Sign-up, password reset, and password change are not implemented.
