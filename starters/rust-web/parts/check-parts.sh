# set of files and the checks that can break when they change. For each name in PARTS define
# <name>_paths (an extended regex over repository paths), <name>_full and <name>_fast.
rust_paths='^rust/|^docs/features/|^web/src/features/'
rust_full() {
  DATABASE_URL="$(scripts/dev-db.sh)" || return 1
  export DATABASE_URL
  (cd rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
}
rust_fast() { (cd rust && cargo fmt --check); }

web_paths='^web/'
web_full() { (cd web && bun run typecheck && bun run lint && bun run boundaries && bun run unused && bun run test && bun run build && bun run size); }
web_fast() { (cd web && bunx biome check --staged --no-errors-on-unmatched); }

# The web's types are the service's types, and no block of code is written twice.
shared_paths='^rust/|^web/'
shared_full() { scripts/gen-api.sh --check && scripts/duplicates.sh; }
shared_fast() { :; }

PARTS=(rust web shared)

