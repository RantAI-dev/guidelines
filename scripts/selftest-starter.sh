#!/usr/bin/env bash
# The gate for the starters: a new project from the starter passes its own gate and its flow, a
# generated feature passes too, and each rule of the shape stops the mistake it is there for.
# Needs bun, cargo, and podman or docker. About a minute with a warm build cache.
#
#   scripts/selftest-starter.sh            STARTER_TARGET=<dir> keeps the build cache between runs
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="${STARTER_TARGET:-$work/target}"
fail=0
ok()  { echo "ok    $1"; }
bad() { echo "FAIL  $1"; fail=1; }
commit() { git add -A && git -c user.name=selftest -c user.email=selftest@example.invalid commit -qm "$1" --no-verify; }

mkdir "$work/app" && cd "$work/app" && git init -q -b main
"$here/scripts/new-project.sh" "$work/app" --starter rust-web >/dev/null && scripts/setup-worktree.sh >/dev/null 2>&1 || bad "install"
commit "chore: start"
out="$(scripts/check.sh)"; printf '%s' "$out" | tail -1 | grep -q '^check: PASS (rust web shared' && ok "a new project passes its gate as installed" || bad "gate as installed: $out"

bun scripts/new-feature.ts price-lists price-list >/dev/null || bad "new-feature"
out="$(scripts/check.sh --part repo)"; printf '%s' "$out" | grep -q 'price-lists: it still has TODO(fill)' && ok "a copy that was not filled in fails the gate" || bad "unfilled copy passed"
sed -i 's/TODO(fill).*/filled in/' docs/features/price-lists.md; commit "feat: price lists"
out="$(scripts/check.sh)"; printf '%s' "$out" | tail -1 | grep -q '^check: PASS (rust web shared' && ok "a generated feature with a two-word name passes the gate" || bad "generated feature: $out"

grep -q '^//! Price lists\. What must be true: docs/features/price-lists.md$' rust/crates/features/src/price_lists/mod.rs && ok "a generated feature does not carry the example's description" || bad "description of the copy"

# Every planted mistake, and the words of the message that must name it.
rust=rust/crates/features/src/price_lists; web=web/src/features/price-lists
printf '\nasync fn peek(State(state): State<AppState>) -> ApiResult<()> {\n    sqlx::query("SELECT * FROM price_lists").execute(&state.db).await?;\n    Ok(())\n}\nfn tidy(text: &str) -> String {\n    text.trim().to_owned()\n}\n' >> $rust/routes.rs
printf 'fn tidy(text: &str) -> String {\n    text.trim().to_owned()\n}\n' >> rust/crates/features/src/projects/types.rs
# In front of the store's own functions, whose tenant_id must not hide it; the second one reads no table.
{ printf 'pub(crate) async fn all(db: &PgPool) -> ApiResult<i64> {\n    Ok(sqlx::query_scalar("SELECT count(*) FROM price_lists").fetch_one(db).await?)\n}\npub(crate) async fn now(db: &PgPool) -> ApiResult<Day> {\n    Ok(sqlx::query_scalar("SELECT now()::date").fetch_one(db).await?)\n}\n'; cat $rust/store.rs; } > "$work/store.rs" && cp "$work/store.rs" $rust/store.rs
sed -i '/tenant_id uuid/d' rust/migrations/0003_price_lists.sql
sed -i '/merge(price_lists/d' rust/crates/features/src/lib.rs
printf 'import { useEffect } from "react";\nimport { ProjectForm } from "../projects/ProjectForm";\nexport function formatDay() {\n  useEffect(() => void fetch("/x"));\n  return <button>{String(ProjectForm)}</button>;\n}\n' > $web/Bad.tsx
out="$( (cd rust && cargo test -q -p architecture --no-fail-fast) 2>&1; cd web && bun scripts/check-boundaries.ts 2>&1)"
while IFS= read -r want; do printf '%s' "$out" | grep -qF "$want" && ok "stopped: $want" || bad "not stopped: $want"; done <<'WANT'
`async fn peek` takes no Caller
runs SQL. Move the query
has no tenant_id. Filter by it
`fn tidy` is in features/
table price_lists has no `tenant_id uuid NOT NULL`
features/price_lists is in no list
reaches into the feature projects
calls fetch
uses a bare <button>
uses useEffect
function formatDay is in
WANT
[ "$(printf '%s' "$out" | grep -o 'price_lists/store.rs:[0-9]* has no tenant_id')" = "price_lists/store.rs:2 has no tenant_id" ] && ok "stopped: a query without a tenant in the store, and only that one" || bad "tenant rule in store.rs"
git reset -q --hard; git clean -fdq

out="$(scripts/verify.sh 2>&1)"; printf '%s' "$out" | tail -1 | grep -q '^verify: PASS' && ok "the example's flow passes in a browser" || bad "verify: $out"
[ "$fail" -eq 0 ] && echo "selftest-starter: PASS" || echo "selftest-starter: FAIL"
exit "$fail"
