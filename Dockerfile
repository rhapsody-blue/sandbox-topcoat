# syntax=docker/dockerfile:1

# Production image: a release build of the app with its asset bundle, on a slim
# Debian base, running as a non-root user.
#
#   docker build -t sandbox-topcoat .
#   docker run --rm -e DATABASE_URL=... sandbox-topcoat sandbox-topcoat toasty migration apply
#   docker run --rm -p 3000:3000 -e DATABASE_URL=... sandbox-topcoat
#
# The session cookie is `Secure`: serve the app over HTTPS (behind a TLS proxy).

ARG RUST_VERSION=1.100

FROM docker.io/library/rust:${RUST_VERSION}-bookworm AS build

# Keep TOPCOAT_CLI_VERSION in step with the `topcoat` crate in Cargo.toml.
ARG TOPCOAT_CLI_VERSION=0.12.1
RUN cargo install topcoat-cli --version "${TOPCOAT_CLI_VERSION}" --locked --root /usr/local

WORKDIR /app
COPY . .

# Build the release binary and bundle the assets it embeds (stylesheet,
# runtime script, fonts). The app loads the bundle from `assets/` next to the
# executable. build.rs downloads the Iconify icon set, so the build needs the
# network.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    topcoat asset bundle --release --out /dist/assets && \
    cp target/release/sandbox-topcoat /dist/

FROM docker.io/library/debian:bookworm-slim

RUN apt-get update -qq && \
    apt-get install --no-install-recommends -y ca-certificates && \
    rm -rf /var/lib/apt/lists /var/cache/apt/archives && \
    useradd --system --uid 1000 --home-dir /app --shell /usr/sbin/nologin app

WORKDIR /app
COPY --from=build /dist/sandbox-topcoat /usr/local/bin/sandbox-topcoat
COPY --from=build /dist/assets /usr/local/bin/assets
# `sandbox-topcoat toasty migration apply` reads the migrations from ./toasty.
COPY toasty ./toasty

USER app
ENV HOST=0.0.0.0 \
    PORT=3000 \
    LOG_LEVEL=info
EXPOSE 3000
CMD ["sandbox-topcoat"]
