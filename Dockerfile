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
    util-linux \
    && rm -rf /var/lib/apt/lists/*

# Throttle Rust compilation to 2 cores at lowest CPU/IO priority so Coolify builds
# never saturate co-hosted apps (~25-30% peak CPU on an 8-vCPU host).
ENV CARGO_BUILD_JOBS=2 \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=4 \
    RAYON_NUM_THREADS=2

# Pre-compile and cache third-party dependencies in a separate Docker layer so
# normal app code deploys only recompile `oxidize` (~30-60s instead of ~8-10m).
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
RUN mkdir -p src && \
    printf 'pub fn _deps_cache() {}\n' > src/lib.rs && \
    printf 'fn main() {}\n' > src/main.rs && \
    if ionice -c 2 -n 7 true 2>/dev/null; then \
        ionice -c 2 -n 7 nice -n 19 cargo build --release --locked; \
    else \
        nice -n 19 cargo build --release --locked; \
    fi && \
    rm -rf src \
        target/release/.fingerprint/oxidize-* \
        target/release/.fingerprint/app-* \
        target/release/libapp.* \
        target/release/oxidize* \
        target/release/deps/libapp-* \
        target/release/deps/oxidize-*

COPY build.rs ./
COPY database ./database
COPY src ./src

RUN if ionice -c 2 -n 7 true 2>/dev/null; then \
        ionice -c 2 -n 7 nice -n 19 cargo build --release --locked; \
    else \
        nice -n 19 cargo build --release --locked; \
    fi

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
