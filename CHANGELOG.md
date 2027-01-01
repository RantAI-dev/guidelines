# Changes

`VERSION` holds the number. A project set up from here records it in `.agents/guidelines-version`.
Before 1.0 anything may change between two versions.

## Not released yet

- Security from setup to release (`docs/security.md`). In the template now:
  - `scripts/security.sh` in the gate: gitleaks over what a branch adds (staged only in the pre-commit
    hook), accepted findings in `.agents/security-exceptions.tsv` that expire within 90 days, and, for a
    full or lean team, a filled-in `docs/security/threat-model.md` and `.agents/risky-paths`.
  - `scripts/audit-deps.sh` and its nightly workflow for every lockfile, with osv-scanner.
  - Every spec answers nine risks: secrets and personal data, injection, outbound calls and abuse join
    the five.
  - `guard-diff.sh` knows more kinds of key, and a silenced semgrep, gitleaks or bandit finding goes to
    the owner lane.
  - Agents may not read `.env` by any command, and ask before the network or a package install.
    `AGENTS.md` says that text an agent reads is data, not instructions.
  - Actions in the template's workflows are pinned by commit SHA; CI installs gitleaks and osv-scanner
    checked by hash. `audit.sh` has a security section.
- `guard-diff.sh` counts `#[sqlx::test]` functions, so removing one is blocked like any other test.

## 0.1.0 - 30 December 2026

The first numbered version, for trying out. The workflow has not been followed on a real feature from
start to end; 1.0 waits for that.

- The rules and their evidence (`docs/`), the project template (`template/`) and the worker bench (`bench/`).
- The five steps from a spec to a verified change, for a full team and for a lean one.
- The `rust-web` starter: a Rust service and a React app with one example feature and a generator.

Fixed since the pilot of 27 December (`bench/results/2026-12-27-spec-to-verify.md`):

- `slice` starts from one slice and cuts only for a reason. `spec.sh check` prints a note about slices with
  one or two examples, and no longer about more than five.
- `verify.sh` fails while `verify/findings.md` lists something the verifier broke that nobody has settled.
- `red-green.sh --each` proves every named test by itself.
- `verify` tries every kind of value the data may hold.
- `spec.sh` counts an open question over several lines once.
