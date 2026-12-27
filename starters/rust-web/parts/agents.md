# TODO(fill): project name

TODO(fill): two or three sentences. What this is, who calls it, what the moving parts are.

## Add a feature

**Do not start from an empty file.** `projects` is the example; a new feature starts as its copy:

```bash
bun scripts/new-feature.ts price-lists price-list    # plural, singular
```

It writes the table, the service side, the screen, the tests and the page on the map, adds them to
every list, and prints the order to change them in. The copy passes the gate except for the
lines you must fill in, which it names. Read these first, and copy how they do it: `rust/crates/features/src/projects/`
and `web/src/features/projects/`.

| You need | Use, and do not write your own |
|---|---|
| Who is calling, what they may do | `caller: Caller` in the handler, `caller.require_admin()?` |
| A request that is wrong | `Check` in `types.rs`. It reports every bad field at once |
| Not found, a duplicate, a wrong state | `?` on the query gives 404 and 409. `AppError::conflict("…")` for a rule of yours |
| A rule that depends on a row's state | `get_for_update` inside the transaction, then the rule, then the write |
| A field that must be sent and may be null | `Nullable<Day>`. A plain `Option` lets a forgotten field erase the value |
| A rule two callers can race for | Test it with `post_at_once` |
| A list | `PageQuery` and `Page` in Rust, `usePages` and `PagedList` in the web |
| A time, a calendar date | `Instant`, `Day` and `Day::today` in Rust, `formatDay` in the web |
| To call the API from the web | A hook in the feature's `queries.ts`, with `read(api.GET(…))` |
| Why an action failed | `<FormError of={[redeem, disable]} />`, with every action of the row |
| A button, field, list, error or screen | `web/src/ui`. If a part is missing, add it there, not in the feature |

## Commands

| What | Command |
|---|---|
| Everything, before any handoff | `scripts/check.sh` (budget: 10 minutes) |
| Only the parts your change can affect, while iterating | `scripts/check.sh --changed` (budget: 2 minutes) |
| One feature's service tests | `cd rust && DATABASE_URL=$(../scripts/dev-db.sh) cargo test -p features projects` |
| One feature's screen tests | `cd web && bun test src/features/projects` |
| The web's types, after a route or a type changed in Rust | `scripts/gen-api.sh` |
| What "done" means for a feature | `scripts/spec.sh list` · `scripts/feature-map.sh list` |
| Does it work when the product runs | `scripts/verify.sh` |
| Run it locally | `README.md` |

## Where code lives

- `rust/crates/platform/` — what every feature needs: caller, errors, checks, lists. Knows no feature.
- `rust/crates/features/src/<name>/` — one folder per feature: `types.rs` what goes in and out,
  `store.rs` all SQL, `routes.rs` the handlers, `tests.rs` over HTTP on a real database.
- `rust/crates/server/` — settings, start-up, the routes put together. Uses features and platform.
- `rust/migrations/` — one new file per change. A merged one is never edited.
- `web/src/` — `contracts` < `lib` < `ui` < `features/<name>` < `app`. A folder imports only from the
  ones before it. `queries.ts` is the only file of a feature that calls the API.
- `docs/features/<name>.md` — what must be true of each feature. Read it before you change one.

## Rules the gate enforces

`scripts/check.sh` and CI fail on these, and the message says what to do instead. A rule that exists
only as a sentence here will be broken.

1. Rust: no `unwrap`, `panic!` or indexing outside tests; functions up to 60 lines.
2. The shape above, tenant filters, and a caller on every handler: `rust/crates/architecture/`.
3. Web: the shape above, no bare `<button>` or `fetch`, no `useEffect` in a feature:
   `web/scripts/check-boundaries.ts`. Only the colours of `web/src/app/app.css` exist.
4. No helper is written twice, no large block is copied, nothing is unused: `scripts/duplicates.sh`,
   `knip`.

5. Every endpoint is attacked by `rust/crates/features/tests/sweep.rs`, a new one too: no token,
   another tenant, a missing field, bodies that do not fit, a list that costs more with more rows.
6. The first screen downloads at most 150 kB: `web/scripts/bundle-size.ts`.

**When a rule is wrong for one case**, first do what its message says. If that cannot work, write why at
the line and go on; the pull request then waits for a person (`scripts/merge-lane.sh`), who decides.
Never add the `owner-approved` label yourself.

- A message that ends in `[rule]`: `// shape-allow effect: the chart library draws into a DOM node`, on
  the line above. In JSX: `{/* shape-allow … */}`.
- A lint: `#[expect(clippy::…, reason = "…")]` or `// biome-ignore …: …`.
- `unsafe`: no comment lifts it. It goes in a small crate of its own, which the owner allows in
  `rust/crates/architecture/tests/crates.rs`.

