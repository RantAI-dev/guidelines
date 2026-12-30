# From a spec to a verified change

[orchestration.md](orchestration.md) says how one feature is built once someone has written down
what it is. [no-read-workflow.md](no-read-workflow.md) says what must be true so that nobody has to
read the diff. This page covers the rest of the path: how a feature gets written down, how it is
cut, how it is shown to work when the product runs, and how a correction becomes a check.

It started from an internal sharing session on 22 December 2026 that put two public bodies of work
together: Lauren Tan's talk and her `pstack` skills, and Matt Pocock's skills. We checked that
session's outline against those sources and against our own rules. What held, what we changed and
what was missing is in [review-of-workflow.md](review-of-workflow.md). Sources are in
[sources.md](sources.md), and the evidence tags are the ones in [engineering.md](engineering.md).

## The idea: put each rule in the strongest layer that can hold it

Tan orders the places where a rule can live by how much they cost to rely on, cheapest first:

| Layer | What it is | Where it is in the template |
|---|---|---|
| 1. Codebase | API design, architecture, boundaries. The wrong thing is hard to write. | The contracts folder, one supported API for each risky task, the size limit |
| 2. Static analysis | Lint, types, compiler, tests, CI. It runs every time, for everyone. | `scripts/check.sh`, `scripts/guard-diff.sh`, `scripts/ratchet.sh`, `scripts/spec.sh` |
| 3. Verification | The product is run and what it does is observed. | `scripts/verify.sh`, the flows in `verify/`, `scripts/red-green.sh` |
| 4. Prose | Rules, skills, AGENTS.md. It can be read, or not. | `AGENTS.md`, the skills, the "Problem" and "Decisions" of a spec |
| 5. Human review | A person looks. The scarcest thing there is. | The owner lane, the approval of a spec, examples marked `person` |

"The first two layers are deterministic." Her rule for moving between them: "whenever you're
correcting your agent, think about how you can make that a deterministic check instead of adding
another line to your rules". *Evidence:* reported. One team's account, with its own numbers; this
is also rule 13 in [engineering.md](engineering.md), which another team reports too.

Our own small test points the same way. On 21 December 2026 one worker-pool model did three tasks
three times on each of two copies of a small app. The copies had the same rules. In one the rules
were only sentences in `AGENTS.md`; in the other they were in the code and the lint. All 18 runs
passed the same hidden tests. The code differed: the largest file afterwards was 1,168 to 1,313
lines on the first copy and 74 to 85 on the second. The first copy's runs added words in a second
language in every task (3 to 30) and comments in two of the three; the second copy's added
neither. *Evidence:* bench, small. Three runs a cell, one model, and the second copy changed three
things at once (structure, one better API, lint), so it cannot say which of them did the work. The
run reports are not in this repository yet.

## The five steps

| Step | Skill | What it leaves behind | The script that says it is done |
|---|---|---|---|
| 1. Align | `spec` | `docs/specs/<slug>.md`, and the feature's entry in `docs/features/` | `scripts/spec.sh check`; the owner merges the spec |
| 2. Slice | `slice` | The Slices table in the spec, and backlog rows | `scripts/spec.sh ready <slug>` |
| 3. Build | `orchestrate` | A small pull request with green checks | `scripts/check.sh`, `scripts/guard-diff.sh`, `scripts/red-green.sh`, `scripts/spec.sh trace` |
| 4. Verify | `verify` | A flow in `verify/`, and evidence with the pull request | `scripts/verify.sh`, in CI on every pull request |
| 5. Improve | `improve` | A new lint rule, type, test, flow or API | `scripts/corrections.sh due` |

The `feature` skill is the map of all five: it asks the scripts where a feature stands and says
which skill comes next. Each step starts in a new thread and carries files, not conversation.

### 1. Align: a spec is mostly examples

**An agent interviews the person, in rounds.** The person who wants the feature does not write the
spec and does not need to code. An agent asks, proposes an answer with every question, and looks
up whatever the repository can answer. *Evidence:* reported. Claude Code's documentation gives
the prompt: "Interview me until you could write the spec, then write it to SPEC.md." Pocock's
`grilling` skill asked one question at a time until its version 1.2.0 and now asks "the whole
frontier in one round"; we found no measurement of either. Five questions a round is our judgement.

**Every assumption becomes an example.** "Drafts are saved automatically and are not lost" leaves
the builder to guess. "Switch chat before 500 ms → the draft is still there" does not. Each
example is one situation and what must then be true, it is positive, boundary or negative, and it
has an id that tests will name. *Evidence:* reported. This is specification by example (Adzic,
2011). Vaccari's version for agents: "customer tests, not developer tests, become the primary
contract between humans and AI".

**Each example says who checks it.** `test`: the gate runs it. `verify`: a flow drives the running
product. `person`: the owner looks, for taste only. The choice is made in the spec, where it is
cheap, and it is the pyramid applied one row at a time. *Evidence:* judgement. This part is ours.

**A prototype settles what a description cannot.** Two or three throwaway variants, the person
picks one, the branch is deleted. *Evidence:* reported (both sources ship a prototype step).

**The two sources disagree about specs, and we take a middle.** Tan: "i don't believe in planning.
the best spec is code." Pocock's path is interview, spec, tickets. Ours: the spec is short, it is
mostly a table of examples, it holds no implementation plan, and anything a prototype can settle
is settled by a prototype. *Evidence:* judgement.

*Enforced by* `scripts/spec.sh check` in the gate: it fails on an open question, on fewer than two
examples, on a spec with no example at an edge, and on an example that is not a situation and an
outcome. Specs are a protected path, so the pull request that adds or changes one is in the owner
lane. A spec on the main branch is an approved spec. There is no status field to forget.

### 2. Slice: one path a user can walk

A slice goes through every layer and can be checked when it merges. The first one is the thinnest
end-to-end path, and it sets the pattern later slices copy. *Evidence:* reported. Pocock's
`to-tickets`: "Each slice cuts a narrow but COMPLETE path through every layer", "A completed slice
is demoable or verifiable on its own", "Each slice is sized to fit in a single fresh context
window". We found no study of how to cut work for agents; the size in the skill (about 400
changed lines) is judgement, set under the 600 lines at which `scripts/merge-lane.sh` sends a change
to the owner.

**As few slices as fit.** Each costs a build, a review and a verification. An earlier version of the
skill also counted examples, about five to a slice, and in both runs of our pilot it cut one small
command into five or six. *Evidence:* [our pilot](../bench/results/2026-12-27-spec-to-verify.md), two runs.

*Enforced by* `scripts/spec.sh check`: every example belongs to a slice and every slice claims an
example, so there is no slice that cannot be checked and no example nobody builds.

### 3. Build: two kinds of test, written by two different hands

The build itself is [orchestration.md](orchestration.md). What this workflow adds is where its
tests come from.

- **Acceptance tests come from the examples, before the build, from the planner.** They are
  protected, and each names its example, so `scripts/spec.sh trace` can list which examples have
  no test. *Evidence:* bench (rule 18: a worker's own tests share its misreading).
- **The builder's own tests are written one at a time**, a test and then the code for it.
  *Evidence:* reported. Pocock's `tdd` calls "writing all tests first, then all implementation"
  horizontal slicing and warns against it. That warning is about the builder's tests. It does not
  argue against a planner fixing "done" first.
- **A test must be shown to fail without the change.** `scripts/red-green.sh` runs this branch's
  tests on the base commit, where they must fail, and on this one, where they must pass.
  *Evidence:* judgement for the script; the rule is rule 17. Tan's `tdd` skill, which is for bug
  fixes only: "Prefer no new test over a bad test."

### 4. Verify: the product is run, and what it did is kept

**Tests passing is not the product working.** Anthropic moved an API to another language with an
agent writing the code: "Our Rust API passed about 98% of its tests in April, yet only about a
quarter of inputs matched on production traffic". Their conclusion: "Verification, not generation,
had become the bottleneck." *Evidence:* measured, one migration.

**A feature map says where to go and what must be true.** One file per feature in
`docs/features/`: how a user reaches it, what is checked, any limit, the states to capture, and
the flow that drives it. Tan's slide: "what features exist / how users reach it / what proves it
works". In `pstack` each entry also lists the exact commands that drive it. Ours names a flow
file instead, so the steps are something that runs and cannot drift from a description of them.
*Evidence:* reported for the map; judgement for our shape of it.

**Evidence depends on the kind of change**, and a person must be able to judge it without reading
code: a recording or trace for a path, a capture for each state, a transcript for a change with no
screen, a number for a limit, the red-green line for a bug fix. Tan: "our code review process has
now really shrunk into looking at verification artifacts instead". *Evidence:* reported.

**What keeps the evidence honest.** Agents report more than they did; one of our bench workers
wrote "none" under deviations after deleting a public export. So:

| Risk | What answers it |
|---|---|
| The builder verifies its own work and sees what it meant | The verifier is a fresh thread that gets the spec and the map, not the diff |
| A fault that no example covers, beside a green run | `scripts/verify.sh` fails while `verify/findings.md` has an open line |
| "Verified" with nothing to show | `scripts/verify.sh` fails when the flows pass and keep nothing. An empty file is nothing |
| Evidence from another build | The manifest records the commit; the web config never reuses a running server |
| It ran once, on someone's machine | Flows are files. CI runs them on every pull request and keeps the folder as an artifact |
| A flow is quietly removed or thinned | `scripts/guard-diff.sh` treats `verify/` as tests: a flow that is deleted, moved away or made shorter is a BLOCK |
| A `verify` example is "covered" by a unit test, or by a comment | `scripts/spec.sh trace` counts only a flow under `verify/`, and not a comment line |
| The flow passes and the screen is wrong | The verifier opens the captures; the owner looks at the `person` examples |

`pstack` says the same in its own words: "A video against a stale bundle is not evidence."
*Evidence:* judgement for the table; each row is a failure we or a source have seen.

**What it costs.** Tan: most of her tokens go to verification. Anthropic found an agent evaluator
that drives the live product worth its cost only "when the task sits beyond what the current model
does reliably solo", and that the model was "a poor QA agent" out of the box. So a verifier thread
is started when a slice has `verify` examples or changes what a user sees. For the rest, the flows
that already exist run in CI and that is enough. *Evidence:* reported.

**Where each kind of check runs.** Flows: on every pull request, as their own required CI job with
the gate's 15-minute limit. A rule that must hold for every input: a property-based test, inside
the gate. Random requests against a whole API, and a long run of odd actions through every mapped
feature: before a release, on staging. Model checking and proofs (Tan uses TLA+ and Lean for two
hard problems and says "it's certainly not a silver bullet") are not in the template; reach for
them when a protocol has more states than examples can list. *Evidence:* judgement.

### 5. Improve: a correction given twice becomes a check

`pstack`'s `correct` skill: "A class counts once it has happened twice", and "Fix each class at
the highest level that works": architecture, then types and lint, then a test, with written rules
last, "only for judgment calls". And: "Prove each check fails on a real past mistake."
*Evidence:* reported.

What we add is the count. "Twice" depends on someone remembering the first time, and threads end.
`scripts/corrections.sh` keeps one file per kind of mistake and says when one is due. A correction
that comes back after it was turned into a check is due again at once: the check was too weak.
`scripts/audit.sh` reports what is due, and the `sweep` skill takes one each week.
*Evidence:* judgement.

## Two starting points

| | A new project | A project that exists |
|---|---|---|
| Codebase | The first slice sets the pattern every later one copies. Review that one closely. | Clean one area where the next feature lands; the rest waits behind the ratchet |
| Static analysis | Strict from the first commit | Strict on new code now; old code is frozen and can only improve (`scripts/ratchet.sh`) |
| Verification | The map grows by one entry per spec | Map the five to ten paths the business cannot lose first, with a flow each |
| Prose | The person is interviewed; the spec is written from their answers | A scout reads what the code does; the person corrects the draft |
| Main risk | A wrong first pattern, copied everywhere | Agents copying old debt |

Setup for both is the `rantai-guidelines` skill; the second column continues in
[changing-code.md](changing-code.md).

## Who does what

The skills name roles, not job titles. Who holds which step in a full team and in a lean one, where one
person has several roles, is in [teams.md](teams.md). In short:

| Person | Their part | How the repository gives it to them |
|---|---|---|
| Whoever wants the feature (product) | Answers the interview, decides what "done" means, approves the spec | Code owner of `docs/specs/` |
| QA | Says what must be true of each feature, reads the evidence, decides which breaks are bugs | Code owner of `docs/features/` |
| Design | Chooses between prototypes, approves the images of a new flow, looks at the `person` examples | Code owner of the images in `docs/specs/*/` and of the UI kit |
| Engineering | Keeps layers 1 and 2 strong, approves the owner lane | `.agents/risky-paths`, `CODEOWNERS` |
| Everyone | Says what they keep correcting | `scripts/corrections.sh add` |

## When the product itself calls a model

The same layers apply, filled differently: golden cases in place of single tests, a judge model
checked against people, guardrails in the running product, and deliberate attacks whose every
success becomes a case. The procedure is one page in the template:
[verify/ai-features.md](../template/.agents/skills/verify/ai-features.md). *Evidence:* judgement.
We did not check that page against sources.

## What to watch

Tan's team reports about 11,000 pull requests merged in a month with reverts "steady at about
half a percent". That is a count of reverts: as the conference's own write-up notes, a bug fixed
by a later pull request is not in it. The number of pull requests is not a goal. We watch four
things, none of which we have a baseline for yet:

- corrections that are due (`scripts/corrections.sh due`), and any that came back after a check;
- pull requests reverted or fixed forward within a week, out of those merged;
- bugs found in production, by root cause ([tracker.md](tracker.md), "Incidents close the loop");
- the time of the gate and of the verify job.

**Add agents after the loop is clean, not before.** Tan: "automating that loop just produces more
slop", said of an inner coding loop that already produces it. By her own account it took six
months to reach the point of shipping thousands of pull requests. *Evidence:* reported.

## Limits we know of

- **Nothing here has been run on a real feature yet.** The scripts are covered by
  `scripts/selftest.sh`, and the web configuration was run once against a small page. The five
  skills were followed once, to the letter, by one agent that played every role on a toy
  command-line project and was told to try to cheat. It found eleven defects, and the ones in
  this workflow are fixed and now in the selftest. That is one agent checking its own work, with
  no separate worker, reviewer or person: it tests the wording and the scripts, not the roles.
  The skills have not been through the bench. A [pilot](../bench/results/2026-12-27-spec-to-verify.md)
  of two runs a side found no difference in quality against the workflow before it, at about 2.6
  times the output tokens.
- **A finding is only as good as the line the verifier writes.** `scripts/verify.sh` fails while
  `verify/findings.md` has one, but a verifier that says it only in its report still leaves a pass, and
  a line added and removed on the same branch leaves no trace in the diff.
- **The brief, the review brief and the working agreements did not change**, so the bench was not
  re-run. The verifier's brief is new and untested on any model.
- **A test covers an example by naming it.** Nothing checks that the test asserts what the example
  says. The reviewer walks the plan sentence by sentence for that. The same holds for a flow: one
  rewritten to check nothing, at the same length, passes every script. The verifier opening the
  captures and the owner reading the evidence are what stand against that.
- **`scripts/red-green.sh` without `--each` runs the test command as a whole.** One failing test at
  the base makes it red, so a test that proves nothing can ride beside one that does. In our pilot 6 of
  15 did. With `--each` every name is run by itself. A new test also fails at
  the base when the code it imports does not exist yet; for a new feature that is the expected red.
- **A slice that adds protected acceptance tests is always in the owner lane.** The guard cannot
  tell the lead's new tests from a change to old ones, and we did not loosen it. So for now the
  owner approves the evidence of every such slice. Whether tests derived from an approved spec
  should pass on green is the owner's decision.
- **The verify job passes while no feature on the map names a flow**, so that the first pull
  requests of a project can merge. `scripts/audit.sh` counts the features with no flow.
- **The verify job adds a CI job to every pull request** of a product with a running surface. If
  it outgrows 15 minutes, run only the flows of the features a change touches, by the owner's
  decision, as the gate does with parts.
- **Evidence artifacts expire** (30 days in the template). A release that must keep its proof
  longer needs its own store.
- **Our A/B runs are 18 runs on one small app.** They show what can happen, not how often.
