#!/usr/bin/env bash
# Makes sure Postgres is running in a container and prints its URL. Each test makes a database of its
# own on it, so every checkout can share one server. CI sets DATABASE_URL and never calls this.
#
#   scripts/dev-db.sh          start it if needed, print the URL
#   scripts/dev-db.sh stop     remove the container and its data
set -euo pipefail
name="${DEV_DB_CONTAINER:-starter-dev-pg}"; port="${DEV_DB_PORT:-55439}"
[ -n "${DATABASE_URL:-}" ] && { echo "$DATABASE_URL"; exit 0; }
engine="$(command -v podman || command -v docker)" || { echo "dev-db: install podman or docker, or set DATABASE_URL" >&2; exit 1; }
if [ "${1:-}" = stop ]; then "$engine" rm -f "$name" >/dev/null; exit 0; fi

if [ "$("$engine" inspect -f '{{.State.Running}}' "$name" 2>/dev/null)" != true ]; then
  "$engine" start "$name" >/dev/null 2>&1 || "$engine" run -d --name "$name" -p "127.0.0.1:$port:5432" \
    -e POSTGRES_PASSWORD=postgres docker.io/library/postgres:16 -c max_connections=500 -c fsync=off >/dev/null
fi
for _ in $(seq 60); do
  "$engine" exec "$name" pg_isready -q -U postgres -h 127.0.0.1 && { echo "postgres://postgres:postgres@127.0.0.1:$port/postgres"; exit 0; }
  sleep 0.5
done
echo "dev-db: $name is not ready after 30 seconds" >&2; exit 1
