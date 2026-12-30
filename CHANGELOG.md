# Changes

`VERSION` holds the number. A project set up from here records it in `.agents/guidelines-version`.
Before 1.0 anything may change between two versions.

## Not released yet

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
