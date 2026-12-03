# CLAUDE.md

@AGENTS.md

## Claude Code specific notes

- Always run commands via `docker compose run --rm app ...` (never with the host toolchain). Run tests with `docker compose --profile test run --rm test [cargo test args]`.
- After changes, run `docker compose run --rm --no-deps app topcoat fmt --rustfmt`, `docker compose run --rm --no-deps app cargo clippy --all-targets -- -D warnings`, and the relevant tests.
