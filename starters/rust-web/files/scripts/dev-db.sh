#!/usr/bin/env bash
# Makes sure this checkout has its Postgres running in a container, and prints its URL. One for each
# checkout, because sqlx names a test's database after the test: two checkouts on one server would
# delete each other's. For the same reason, run the tests of one checkout once at a time.
# CI sets DATABASE_URL and never starts one.
#
#   scripts/dev-db.sh          start it if needed, print the URL
#   scripts/dev-db.sh stop     remove the container and its data
set -euo pipefail
[ -n "${DATABASE_URL:-}" ] && { echo "$DATABASE_URL"; exit 0; }
root="$(git rev-parse --show-toplevel)"
name="dev-db-$(printf %s "$root" | cksum | cut -d' ' -f1)"
engine="$(command -v podman || command -v docker)" || { echo "dev-db: install podman or docker, or set DATABASE_URL" >&2; exit 1; }
if [ "${1:-}" = stop ]; then "$engine" rm -f "$name" >/dev/null; exit 0; fi

if [ "$("$engine" inspect -f '{{.State.Running}}' "$name" 2>/dev/null)" != true ]; then
  # The databases of worktrees that were deleted.
  "$engine" ps -a --filter label=dev-db.checkout --format '{{.Names}}' | while read -r old; do
    [ -d "$("$engine" inspect -f '{{index .Config.Labels "dev-db.checkout"}}' "$old")" ] || "$engine" rm -f "$old" >/dev/null
  done
  # Another process may start it at the same moment; the loop below waits for whichever came first.
  "$engine" start "$name" >/dev/null 2>&1 || "$engine" run -d --name "$name" --label "dev-db.checkout=$root" \
    -p 127.0.0.1::5432 -e POSTGRES_PASSWORD=postgres \
    docker.io/library/postgres:16 -c max_connections=500 -c fsync=off >/dev/null 2>&1 || true
fi
for _ in $(seq 60); do
  "$engine" exec "$name" pg_isready -q -U postgres -h 127.0.0.1 2>/dev/null && { echo "postgres://postgres:postgres@$("$engine" port "$name" 5432/tcp | head -1)/postgres"; exit 0; }
  sleep 0.5
done
echo "dev-db: $name is not ready after 30 seconds. Its log: $engine logs $name" >&2; exit 1
