# syntax=docker/dockerfile:1
# ─────────────────────────────────────────────────────────────────────────────
# Atsume THE HELP / Kitting OS — multi-stage container build.
#
# Size strategy (target final image < 80MB):
#   * Build against the musl target (x86_64-unknown-linux-musl) so the binary
#     is fully static — no glibc, no shared-lib runtime dependency.
#   * Ship on alpine:3.20 (~7MB base) instead of debian-slim (~75MB base).
#   * `[profile.release]` already does strip + thin LTO + panic=abort.
#   => alpine base + a single static binary + git/ca-certificates lands well
#      under 80MB.
# ─────────────────────────────────────────────────────────────────────────────

# ---- Builder stage ----------------------------------------------------------
FROM rust:1.95-alpine AS builder

# musl-dev provides the musl libc headers; the rust:alpine image is already
# musl-based, so the alpine host target IS the musl target. We still add the
# target explicitly to be edition/CI agnostic. perl + make cover any crate that
# needs to build native deps; git is occasionally needed by build scripts.
RUN apk add --no-cache musl-dev perl make git
RUN rustup target add x86_64-unknown-linux-musl

WORKDIR /build

# sqlx is configured with the rustls runtime; compile-time query checking (if
# used) must not need a live DB during the image build.
ENV SQLX_OFFLINE=true

# --- Dependency cache layer ---
# Copy only the manifests first and build a dummy binary so the (slow) crate
# compilation is cached and only re-run when Cargo.toml / Cargo.lock change.
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
RUN mkdir -p src \
    && echo 'fn main() { println!("dummy"); }' > src/main.rs \
    && echo '' > src/lib.rs \
    && cargo build --release --target x86_64-unknown-linux-musl \
    && rm -rf src

# --- Real build ---
# Copy the whole project AFTER the dep cache layer. migrations/, static/, and
# the Askama templates (under src/) are all required at build time — Askama
# compiles templates into the binary and sqlx may reference migrations.
COPY . .

# Touch the entrypoints so cargo rebuilds the crate itself (the dummy sources
# above were cached with an older mtime).
RUN touch src/main.rs src/lib.rs \
    && cargo build --release --target x86_64-unknown-linux-musl \
    && cp target/x86_64-unknown-linux-musl/release/atsm-help /atsm-help

# ---- Final stage ------------------------------------------------------------
FROM alpine:3.20 AS runtime

# git: the app clones the manuals repo at startup.
# ca-certificates: required for HTTPS git clone / outbound TLS.
RUN apk add --no-cache git ca-certificates

# Non-root runtime user.
RUN addgroup -S app && adduser -S -G app -H -h /app app

WORKDIR /app

# Static binary + runtime assets, owned by the non-root user.
COPY --from=builder --chown=app:app /atsm-help /app/atsm-help
COPY --chown=app:app static     /app/static
COPY --chown=app:app migrations /app/migrations

USER app

EXPOSE 8080
ENV APP_PORT=8080 \
    APP_HOST=0.0.0.0

# Liveness probe — alpine ships wget in busybox.
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
    CMD wget -q -O /dev/null http://127.0.0.1:8080/healthz || exit 1

ENTRYPOINT ["/app/atsm-help"]
