# The lean team: product codes, design builds the front end, QA is separate

The five steps are the ones in `SKILL.md`. This page says who holds each. Three roles: the **maker**
(product and engineering in one person), the **designer** (design and front end in one person), and **QA**.

| Step | Who leads | What they do with their agent | Who must approve | It is handed over when |
|---|---|---|---|---|
| 1. Align | Maker | `spec`. Says whether the screens are an existing pattern or a new flow | QA for the examples | The spec is merged |
| 1, for a new flow | Designer | Prototypes first, from the real UI kit. The chosen one's captures go in `docs/specs/<slug>/` | Designer | The images are in the same pull request |
| 2. Slice | Maker | `slice`. The last slice is `Polish: …` and claims the `person` examples | QA | `scripts/spec.sh ready <slug>` passes |
| 3. Build | Maker | `orchestrate`. Service, rules, tests, and a plain screen from the UI kit's own parts | The lanes | The slice's gate is green |
| 3, the polish slice | Designer | Layout, words, empty, loading and error states, small screens, keyboard | Designer | See below |
| 4. Verify | QA | `verify`, for each slice. Tries to break it, and decides which breaks are bugs | QA | `scripts/spec.sh trace <slug> S<n>` has nothing missing |
| Release | Maker | Not before the polish slice is merged | QA | - |
| 5. Improve | Whoever corrected something | `improve` | Another person than the author | `scripts/corrections.sh due` is empty |

- **The maker never approves their own spec.** One person who misreads the need writes the same mistake
  into the spec, the code and the tests. QA reads the spec before the build, not after it.
- **A new flow is designed before it is built.** Changing the path after the build is a rebuild, and
  polish cannot repair it. For an existing pattern the maker starts at once.
- **The plain screen has no styling of its own.** Only the UI kit's parts. If one is missing, the designer
  adds it to the kit, or approves the maker's.
- **The polish slice changes no rule and no API.** Prove it:
  `scripts/guard-diff.sh <base> --scope '^(web/src|verify|docs/features)/'`, with the paths of this project.
  The service's tests pass unchanged. A rule that is wrong goes back to the spec.
- **The same polish three times is a missing part.** Put it in the UI kit, so the next plain screen has it.
