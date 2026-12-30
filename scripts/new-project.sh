#!/usr/bin/env bash
# Copies the template into a project. Existing files are never overwritten: they are listed, and
# you merge them by hand.
#
#   scripts/new-project.sh /path/to/project
#   scripts/new-project.sh /path/to/project --starter rust-web    also a working service and web app
#                          with one example feature, and the command that copies it (new projects only)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
usage="usage: scripts/new-project.sh /path/to/project [--starter rust-web]"
target="${1:?$usage}"; starter=""
case "${2:-}" in
  "") ;;
  --starter) starter="${3:?$usage}"; [ -d "$here/starters/$starter/files" ] || { echo "no starter named $starter: $(ls "$here/starters")" >&2; exit 1; } ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
[ -d "$target" ] || { echo "no such directory: $target" >&2; exit 1; }
git -C "$target" rev-parse --git-dir >/dev/null 2>&1 || { echo "$target is not a git repository (run git init first)" >&2; exit 1; }

# The part of a file between two lines, replaced by the starter's own text.
splice() {  # file, first line (kept), last line (kept), file with the new text
  awk -v first="$2" -v last="$3" -v text="$4" '
    !done && index($0, first) == 1 { print; while ((getline line < text) > 0) print line; skip = 1; done = 1; next }
    skip && index($0, last) == 1 { skip = 0 }
    !skip' "$1" > "$1.tmp" && cat "$1.tmp" > "$1" && rm "$1.tmp"
}

copied=0; skipped=()
if [ -n "$starter" ]; then
  [ -z "$(ls -A "$target" | grep -vxE '\.git|README\.md|LICENSE' || true)" ] || { echo "$target already has files. A starter is for a new project; for this one, leave --starter out." >&2; exit 1; }
  cp -R "$here/starters/$starter/files/." "$target/"
fi
while IFS= read -r -d '' src; do
  rel="${src#"$here/template/"}"
  dest="$target/$rel"
  if [ -e "$dest" ] || [ -L "$dest" ]; then skipped+=("$rel"); continue; fi
  mkdir -p "$(dirname "$dest")"
  cp -P "$src" "$dest"
  copied=$((copied + 1))
done < <(find "$here/template" \( -type f -o -type l \) -print0)

# Which guidelines this project started from, so that someone can later see what has changed since.
stamp="$target/.agents/guidelines-version"
[ -e "$stamp" ] || echo "$(cat "$here/VERSION") $(git -C "$here" rev-parse --short HEAD 2>/dev/null || echo unknown)" > "$stamp"

git -C "$target" config core.hooksPath .githooks

if [ -n "$starter" ]; then
  parts="$here/starters/$starter/parts"
  { cat "$parts/agents.md"; sed -n '/^## Conventions/,$p' "$target/AGENTS.md"; } > "$target/AGENTS.md.tmp"
  mv "$target/AGENTS.md.tmp" "$target/AGENTS.md"
  splice "$target/scripts/check.sh" "# Parts. A part is" "# A changed file here can affect" "$parts/check-parts.sh"
  splice "$target/scripts/verify.sh" "# ---- CONFIGURE" "EVIDENCE_DIR=" "$parts/verify-surface.sh"
  splice "$target/scripts/verify.sh" "# guidelines repository under stacks/" "# -----" "$parts/verify-functions.sh"
  cat "$parts/protected-paths" >> "$target/.agents/protected-paths"
  cat "$parts/risky-paths" >> "$target/.agents/risky-paths"
  cat "$parts/codeowners" >> "$target/CODEOWNERS"
  cat "$parts/error-codes.tsv" >> "$target/.agents/error-codes.tsv"
  cat "$parts/gitignore" >> "$target/.gitignore"
  cat "$parts/env.example" >> "$target/.env.example"
  sed -i -f "$parts/ci.sed" "$target/.github/workflows/ci.yml"
  sed -i 's|^\[ -f bun.lock \] .*|&\n[ -f web/bun.lock ]    \&\& (cd web \&\& bun install --frozen-lockfile)|' "$target/scripts/setup-worktree.sh"
  (cd "$target" && scripts/error-codes.sh --write >/dev/null)
  echo "installed the $starter starter into $target"
  cat "$parts/next.txt"
  exit 0
fi

echo "copied $copied files into $target"
if [ "${#skipped[@]}" -gt 0 ]; then
  echo "already there, left alone (merge by hand from $here/template):"
  printf '  %s\n' "${skipped[@]}"
fi
cat <<'NEXT'

Next, in this order:
  1. AGENTS.md            replace every TODO(fill) line with facts you checked. No overview of the code.
  2. scripts/check.sh     edit the CONFIGURE block: delete the stacks you do not have, fix the commands.
     scripts/verify.sh    set SURFACE to web, api, cli or none. Until then CI's verify job fails.
  3. .agents/protected-paths   add this repo's contract tests, applied migrations and lint configs.
     .agents/risky-paths       add auth, money, tenancy, migrations, deploy. Empty means nothing needs a person.
     .agents/error-codes.tsv   if this repo serves an API: add an @emit line, run scripts/error-codes.sh --write.
                               New endpoints, errors and logs follow docs/conventions.md.
  4. CODEOWNERS           replace the three @TODO names. Whoever owns docs/specs/ approves what "done" means.
     .agents/team         full or lean: who holds which step (docs/teams.md in the guidelines)
  5. Run scripts/check.sh until it prints "check: PASS".
  6. Protect the main branch on the git host: require the ci-required check, block force pushes.

Or hand all six to your agent: "Use the RantAI guidelines here." (install the skill once with
./install.sh skill). For a repository that already has code, also say "then load the
adopt-guidelines skill and start at step 1". To build a feature afterwards: "Load the feature
skill. I want <what a user should be able to do>."
NEXT
