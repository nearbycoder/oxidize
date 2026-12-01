# syntax=docker/dockerfile:1.7

# Stage 1: Build Inertia + React + Tailwind v4 frontend assets with Vite Plus
FROM node:22-bookworm-slim AS frontend
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public

RUN npm run build

# Stage 2: Build the single release binary with Rust 1.99.1
FROM rust:1.99.1-bookworm AS backend
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs rust-toolchain.toml ./
COPY database ./database
COPY src ./src

# Keep ThinLTO + strip from Cargo.toml while parallelizing codegen units for faster, lower-RAM container builds.
ENV CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8
RUN cargo build --release --locked

# Stage 3: Ultra-slim production runtime for Coolify
FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    gosu \
    libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app oxidize

COPY --from=backend /app/target/release/oxidize /app/oxidize
COPY --from=frontend /app/public /app/public
COPY resources/views /app/resources/views
COPY docker/entrypoint.sh /app/entrypoint.sh

RUN mkdir -p /app/storage/app/public /app/storage/app/private /app/storage/logs \
    && chmod +x /app/entrypoint.sh \
    && chown -R oxidize:oxidize /app

ENV APP_ENV=production \
    APP_DEBUG=false \
    TRUSTED_PROXIES=* \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr \
    DB_CONNECTION=sqlite \
    DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc \
    SESSION_DRIVER=cookie \
    CACHE_STORE=memory \
    QUEUE_CONNECTION=database \
    WORKFLOW_STORE=database \
    FEATURE_STORE=database \
    SEARCH_ENGINE=database \
    MEDIA_DISK=public

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

ENTRYPOINT ["/app/entrypoint.sh"]
