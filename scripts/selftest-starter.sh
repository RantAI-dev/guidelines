#!/usr/bin/env bash
# The gate for the starters: a new project from the starter passes its own gate and its flow, a
# generated feature passes too, and each rule of the shape stops the mistake it is there for.
# Needs bun, cargo, and podman or docker. About a minute with a warm build cache.
#
#   scripts/selftest-starter.sh            STARTER_TARGET=<dir> keeps the build cache between runs
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"; trap '(cd "$work/app" && scripts/dev-db.sh stop) 2>/dev/null; rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="${STARTER_TARGET:-$work/target}"
fail=0
ok()  { echo "ok    $1"; }
bad() { echo "FAIL  $1"; fail=1; }
commit() { git add -A && git -c user.name=selftest -c user.email=selftest@example.invalid commit -qm "$1" --no-verify; }

mkdir "$work/app" && cd "$work/app" && git init -q -b main
"$here/scripts/new-project.sh" "$work/app" --starter rust-web >/dev/null && scripts/setup-worktree.sh >/dev/null 2>&1 || bad "install"
commit "chore: start"
out="$(scripts/check.sh)"; printf '%s' "$out" | tail -1 | grep -q '^check: PASS (rust web shared' && ok "a new project passes its gate as installed" || bad "gate as installed: $out"

# CI refuses an AGENTS.md that says TODO(fill), so the only ones left are lines to fill in.
grep 'TODO(fill)' AGENTS.md | grep -vqE '^(# |- )?TODO\(fill\)' && bad "AGENTS.md mentions TODO(fill) in a sentence, so CI can never pass" || ok "AGENTS.md can pass CI once it is filled in"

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
is a handler that takes no Caller
runs SQL. Move the query
has no tenant_id. Filter by it
`fn tidy` is in features/
table price_lists has no `tenant_id uuid NOT NULL`
features/price_lists is in no list
reaches into the feature projects
calls fetch
uses a bare element
uses an effect (useEffect)
function formatDay is in
WANT
[ "$(printf '%s' "$out" | grep -o 'price_lists/store.rs:[0-9]* has no tenant_id')" = "price_lists/store.rs:2 has no tenant_id" ] && ok "stopped: a query without a tenant in the store, and only that one" || bad "tenant rule in store.rs"
git reset -q --hard; git clean -fdq

# The sweep: a leak that no shape check sees, a forgotten field, a query for each row, a missing index.
store=$rust/store.rs
sed -i 's/WHERE tenant_id = $1 AND id = $2"/WHERE (tenant_id = $1 OR true) AND id = $2"/' $store
sed -i 's/WHERE tenant_id = $1 AND (/WHERE (tenant_id = $1 OR true) AND (/' $store
python3 - "$store" $rust/types.rs <<'PY'
import re, sys
p, t = sys.argv[1:]
s = open(p).read()
s = s.replace("    Ok(Page::new(rows", "    for row in &rows {\n        sqlx::query(\"SELECT 1 FROM price_lists WHERE tenant_id = $1 AND id = $2\").bind(tenant_id).bind(row.id).execute(&mut *db).await?;\n    }\n    Ok(Page::new(rows", 1).replace(".fetch_all(db)", ".fetch_all(&mut *db)", 1)
open(p, "w").write(s)
s = open(t).read()
s = re.sub(r"(    #\[schema\(min_length)", r"    #[serde(default)]\n    #[schema(required)]\n    pub(super) note: Option<String>,\n\1", s, count=1).replace("Ok(Self { name })", "Ok(Self { note: self.note, name })")
open(t, "w").write(s)
PY
sed -i '/CREATE INDEX/d' rust/migrations/0003_price_lists.sql
out="$(cd rust && DATABASE_URL="$(../scripts/dev-db.sh)" cargo test -q -p architecture -p features --test sweep --test features --no-fail-fast 2>&1)"
while IFS= read -r want; do printf '%s' "$out" | grep -qF "$want" && ok "sweep: $want" || bad "sweep missed: $want: $(printf '%s' "$out" | tail -40)"; done <<'WANT'
GET /v1/price-lists/{id} answers 200 OK for another tenant's record
GET /v1/price-lists shows a record of another tenant
POST /v1/price-lists without note answers 201
GET /v1/price-lists sends
table price_lists has no index for a tenant's list
WANT
git reset -q --hard; git clean -fdq

# The ways around a rule, an exception with a reason, and one that nothing needs.
shape() { (cd rust && cargo test -q -p architecture --no-fail-fast) 2>&1; (cd web && bun scripts/check-boundaries.ts 2>&1); }
says() { if printf '%s' "$out" | grep -qF "$1"; then ok "stopped: $2"; else bad "not stopped: $2"; fi; }
printf '%s\n' 'import React, { useLayoutEffect as run } from "react";' '// useEffect in a comment is no use of it' 'export function Chart() {' '  run(() => {});' '  React.useEffect(() => {});' '  return null;' '}' > $web/Chart.tsx
printf 'struct Raw;\nimpl<'"'"'de> Deserialize<'"'"'de> for Raw {}\n' >> $rust/types.rs
printf 'fn refuse() -> AppError {\n    AppError::conflict("This is used up.")\n}\n' >> $rust/store.rs
sed -i '/^\[lints\]/,$d' rust/crates/server/Cargo.toml
out="$(shape)"
says 'Chart.tsx:1 uses an effect' "useLayoutEffect under another name"
says 'Chart.tsx:5 uses an effect' "React.useEffect"
[ "$(printf '%s' "$out" | grep -c 'uses an effect')" = 2 ] && ok "a comment about useEffect is no effect" || bad "effect: $out"
says '[own-parser]' "a parser of its own in a feature"
says '[store-rule]' "a rule in the store"
says 'server has no lints' "a crate without the lints of the workspace"
git reset -q --hard; git clean -fdq

why='the chart library draws into a DOM node'
printf '%s\n' 'import { useEffect } from "react";' 'export function Chart() {' "  // shape-allow effect: $why" '  useEffect(() => {});' '  return null;' '}' > $web/Chart.tsx
printf 'fn refuse() -> AppError {\n    // shape-allow store-rule: %s\n    AppError::conflict("This is used up.")\n}\n' "$why" >> $rust/store.rs
out="$(shape)"; printf '%s' "$out" | grep -qE '\[(effect|store-rule)\]|needs that' && bad "exception refused: $out" || ok "an exception with a reason passes the shape checks"
commit "feat: a chart"; out="$(scripts/merge-lane.sh HEAD~1)"; [ $? -eq 10 ] && [ "$(printf '%s' "$out" | grep -c 'suppression:.*shape-allow')" = 2 ] && ok "and it waits for the owner, who sees each reason" || bad "lane of an exception: $out"
sed -i 's/^  useEffect.*//' $web/Chart.tsx; sed -i 's/shape-allow store-rule: .*/shape-allow store-rule: ok/' $rust/store.rs
out="$(shape)"; says 'allows `effect` and nothing under it needs that' "an exception that nothing needs"; says '[store-rule]' "an exception without a real reason"
git reset -q --hard HEAD~1; git clean -fdq

out="$(scripts/verify.sh 2>&1)"; printf '%s' "$out" | tail -1 | grep -q '^verify: PASS' && ok "the example's flow passes in a browser" || bad "verify: $out"
[ "$fail" -eq 0 ] && echo "selftest-starter: PASS" || echo "selftest-starter: FAIL"
exit "$fail"
