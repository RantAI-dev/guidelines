#!/usr/bin/env bash
# Builds this checkout and serves it for the flows, each time with a new database, so that another
# checkout's migrations cannot get in the way. The access token goes to verify/.token. playwright.config.ts sets LISTEN and WEB_PORT.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
server_url="$(scripts/dev-db.sh)"
DATABASE_URL="${server_url%/*}/verify_$(date +%s)_$$"
export DATABASE_URL API_URL="http://$LISTEN"

(cd rust && cargo build --quiet -p server)
server="${CARGO_TARGET_DIR:-rust/target}/debug/server"
(cd web && bunx vite build --logLevel warn)
"$server" token Verify verify@example.test > verify/.token
"$server" & service=$!
trap 'kill "$service"' EXIT
cd web && bunx vite preview --host 127.0.0.1 --port "$WEB_PORT" --strictPort
