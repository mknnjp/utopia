# Dockerfile for the Laravel Rust build of Utopia.
#
# Builds the API-only Rust binary in release mode, then copies only the
# runtime artifacts into a small Alpine image. At runtime the binary needs
# `storage/` and the embedded `database/migrations`.

FROM rust:1.99-alpine3.22 AS builder

WORKDIR /app

# Rust toolchain dependencies.
RUN apk add --no-cache musl-dev openssl-dev pkgconfig

COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY database/migrations ./database/migrations

RUN cargo build --release

FROM alpine:3.21

WORKDIR /app

RUN adduser -D utopia
RUN apk add --no-cache curl

# Binary is named after the Cargo package: utopia-laravel-rust.
COPY --from=builder /app/target/release/utopia-laravel-rust /app/utopia-laravel-rust
COPY --from=builder /app/database/migrations ./database/migrations

# storage/ is written to at runtime (uploads, logs, sessions).
RUN mkdir -p /app/storage && chown -R utopia:utopia /app/storage

USER utopia

EXPOSE 8000

ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=8000

ENTRYPOINT ["/app/utopia-laravel-rust"]
