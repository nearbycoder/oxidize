#!/usr/bin/env bash
set -euo pipefail

# Ensure persistent volumes mounted at /app/storage are writable by the unprivileged oxidize user.
if [ "$(id -u)" = "0" ]; then
    mkdir -p /app/storage/app/public /app/storage/app/private /app/storage/logs
    chown -R oxidize:oxidize /app/storage
    exec gosu oxidize "$0" "$@"
fi

mkdir -p /app/storage/app/public /app/storage/app/private /app/storage/logs

if [ -z "${APP_KEY:-}" ]; then
    echo "[oxidize] WARNING: APP_KEY is empty — generating an ephemeral key. Set a permanent APP_KEY in Coolify!" >&2
    export APP_KEY="$(NO_COLOR=1 /app/oxidize key:generate --show | tr -d '\r\n')"
fi

echo "[oxidize] Running database migrations..."
/app/oxidize migrate --force

if [ "${SEED_DEMO:-false}" = "true" ]; then
    echo "[oxidize] Seeding demo data (idempotent)..."
    /app/oxidize db:seed --force || true
fi

if [ "${RUN_QUEUE_WORKER:-true}" = "true" ]; then
    echo "[oxidize] Starting background queue worker..."
    /app/oxidize queue:work &
fi

if [ "${RUN_SCHEDULER:-true}" = "true" ]; then
    echo "[oxidize] Starting scheduler worker..."
    /app/oxidize schedule:work &
fi

if [ "${START_REVERB:-false}" = "true" ]; then
    echo "[oxidize] Starting Reverb WebSocket server on port ${REVERB_SERVER_PORT:-8080}..."
    /app/oxidize reverb:start &
fi

echo "[oxidize] Launching HTTP server on ${SERVER_HOST:-0.0.0.0}:${SERVER_PORT:-8000}..."
exec /app/oxidize
