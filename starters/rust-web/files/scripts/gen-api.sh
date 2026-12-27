#!/usr/bin/env bash
# Writes the web's types from the service's routes: rust -> web/openapi.json -> api.gen.ts.
#
#   scripts/gen-api.sh           write both files
#   scripts/gen-api.sh --check   fail if they are out of date (the gate runs this)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd rust && cargo run --quiet -p server -- openapi) > "$out/openapi.json"
(cd web && bunx openapi-typescript "$out/openapi.json" --output "$out/api.gen.ts" >/dev/null)

if [ "${1:-}" = --check ]; then
  cmp -s "$out/openapi.json" web/openapi.json && cmp -s "$out/api.gen.ts" web/src/contracts/api.gen.ts \
    && { echo "gen-api: ok"; exit 0; }
  echo "gen-api: the web's types do not match the service. Run scripts/gen-api.sh and commit what it writes."; exit 1
fi
cp "$out/openapi.json" web/openapi.json
cp "$out/api.gen.ts" web/src/contracts/api.gen.ts
echo "gen-api: wrote web/openapi.json and web/src/contracts/api.gen.ts"
