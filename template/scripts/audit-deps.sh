#!/usr/bin/env bash
# Fails when a dependency in a committed lockfile has a known vulnerability, with osv-scanner, which
# reads every ecosystem the template has (bun, npm, pnpm, Cargo, uv, pip, Go). Not part of the gate: a
# new advisory would turn every open pull request red. CI runs it each night and when a lockfile changes
# (.github/workflows/audit-deps.yml).
#
#   scripts/audit-deps.sh
#
# An advisory with no fixed version is the owner's decision: a row in .agents/security-exceptions.tsv
# with the tool osv-scanner and the advisory id, for at most 90 days. Install the scanner once:
# https://google.github.io/osv-scanner/installation/
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
lockfiles="$(git ls-files | grep -E '(^|/)(bun\.lock|package-lock\.json|pnpm-lock\.yaml|yarn\.lock|Cargo\.lock|uv\.lock|poetry\.lock|requirements[^/]*\.txt|go\.mod)$' || true)"
[ -n "$lockfiles" ] || { echo "audit-deps: no committed lockfile, nothing to audit"; exit 0; }
command -v osv-scanner >/dev/null || { echo "audit-deps: osv-scanner is not installed: https://google.github.io/osv-scanner/installation/" >&2; exit 2; }

config="$(mktemp)"; trap 'rm -f "$config"' EXIT
if [ -f .agents/security-exceptions.tsv ]; then
  while IFS=$'\t' read -r id tool reason who expires _; do
    case "$id" in ''|'#'*) continue ;; esac
    [ "$tool" = osv-scanner ] || continue
    printf '[[IgnoredVulns]]\nid = "%s"\nignoreUntil = %s\nreason = "%s (accepted by %s)"\n\n' \
      "$id" "$expires" "${reason//\"/\'}" "${who//\"/\'}" >> "$config"
  done < .agents/security-exceptions.tsv
fi

args=(); while IFS= read -r f; do args+=(--lockfile "$f"); done <<<"$lockfiles"
osv-scanner scan source --config "$config" "${args[@]}"
code=$?
case "$code" in
  0) echo "audit-deps: ok ($(printf '%s\n' "$lockfiles" | wc -l | tr -d ' ') lockfile(s))" ;;
  1) echo "audit-deps: FAIL. Update the dependency. If there is no fixed version, the owner decides (.agents/security-exceptions.tsv)." ;;
  *) echo "audit-deps: osv-scanner stopped with exit $code; see its output above." ;;
esac
exit "$code"
