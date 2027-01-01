#!/usr/bin/env bash
# The security checks a script can make, run by scripts/check.sh in every mode. Three of them:
#
#   1. A team that is not one person (.agents/team is full or lean) has filled in its threat model and
#      its risky paths. An empty .agents/risky-paths sends a change to auth through the auto lane.
#   2. Every accepted finding in .agents/security-exceptions.tsv is well formed and has not expired.
#   3. No secret in what this branch adds: gitleaks over the commits since the base, the staged and the
#      unstaged changes. With --staged (the pre-commit hook), the staged changes only.
#
#   scripts/security.sh [--staged]
#
# Without gitleaks the scan is skipped with a warning on a person's machine and fails in CI (CI is set),
# so the backstop always runs. Install it once: https://github.com/gitleaks/gitleaks#installing
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
staged=0; [ "${1:-}" = --staged ] && staged=1
BASE_REF="${CHECK_BASE:-origin/main}"
MAX_DAYS=90
bad=0
no() { echo "security: $1"; bad=1; }
active() { grep -Ev '^[[:space:]]*(#|$)' "$1" 2>/dev/null; }

# 1. What a team must have decided.
team="$(active .agents/team | head -1 | tr -d '[:space:]')"
if [ "$team" = full ] || [ "$team" = lean ]; then
  [ -n "$(active .agents/risky-paths)" ] \
    || no ".agents/team is $team and .agents/risky-paths lists nothing, so no change ever needs a person. Add a line for auth, money, tenancy, migrations and deploy."
  tm=docs/security/threat-model.md
  if [ ! -f "$tm" ]; then no ".agents/team is $team and there is no $tm. Copy it from the guidelines template and fill it in."
  elif grep -q 'TODO(fill)' "$tm"; then no "$tm still has TODO(fill) lines. Fill each one in, or write None."; fi
fi

# 2. Accepted findings: id, tool, reason, who accepted, expiry date. An expired row is a finding again.
ex=.agents/security-exceptions.tsv
ignore="$(mktemp)"; trap 'rm -f "$ignore"' EXIT
if [ -f "$ex" ]; then
  today="$(date -u +%F)"; limit="$(date -u -d "+$MAX_DAYS days" +%F)"
  while IFS=$'\t' read -r id tool reason who expires extra; do
    case "$id" in ''|'#'*) continue ;; esac
    if [ -z "$tool" ] || [ -z "$reason" ] || [ -z "$who" ] || [ -n "${extra:-}" ] || ! [[ "${expires:-}" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
      no "$ex: the row for '$id' needs five tab-separated fields: id, tool, reason, who accepted it, expiry as YYYY-MM-DD."; continue
    fi
    [[ "$expires" < "$today" ]] && no "$ex: '$id' expired on $expires. Fix the finding, or have the owner accept it again with a new date."
    [[ "$expires" > "$limit" ]] && no "$ex: '$id' expires on $expires, more than $MAX_DAYS days away. Accept it for $MAX_DAYS days at most."
    [ "$tool" = gitleaks ] && printf '%s\n' "$id" >> "$ignore"
  done < "$ex"
fi

# 3. Secrets.
if command -v gitleaks >/dev/null; then
  scan() { gitleaks git --no-banner --redact --exit-code 1 --gitleaks-ignore-path "$ignore" "$@" >"$ignore.out" 2>&1 \
    || { tail -n 30 "$ignore.out"; no "gitleaks found a secret ($*). Rotate it first, then remove it. A false alarm: add its Fingerprint to $ex."; }; }
  if [ "$staged" -eq 1 ]; then scan --pre-commit --staged
  else
    if base="$(git merge-base HEAD "$BASE_REF" 2>/dev/null)"; then scan --log-opts="$base..HEAD"; else scan; fi
    scan --pre-commit --staged; scan --pre-commit
  fi
  rm -f "$ignore.out"
elif [ -n "${CI:-}" ]; then
  no "gitleaks is not installed, and CI must scan for secrets. Install it in the workflow before scripts/check.sh."
else
  echo "security: WARN gitleaks is not installed, so no secret scan ran here. CI runs it. Install: https://github.com/gitleaks/gitleaks#installing"
fi

[ "$bad" -eq 0 ] && echo "security: ok"
exit "$bad"
