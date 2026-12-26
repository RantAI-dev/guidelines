# Review of the workflow from the sharing session of 22 December 2026

The session proposed one idea and one workflow. The idea is a pyramid of four layers: put each
rule in the strongest layer that can hold it. The workflow has five steps: Align, Slice, Build,
Verify, Improve. It was built from Lauren Tan's talk and her `pstack` skills, Matt Pocock's skills,
and Anthropic's documentation. We checked its 22 slides against those sources, against this
repository's rules, and against what a script can enforce. Verdicts: **keep**, **change**, **drop**.

The short version: the direction is right, and it is this repository's first rule said in a
different way. It is not enough to run as it stands. It says what each step produces and does not
say who writes the tests, who checks the builder, what makes evidence trustworthy, or how anyone
knows a correction was given twice. Those gaps are section 6, and they are what the template now
fills. What we built from it is in [workflow.md](workflow.md).

## 1. What the session says about its sources

| Session claim | Verdict | What we found |
|---|---|---|
| The pyramid has four layers: codebase, static analysis, verification, prose | **Change** | The talk's pyramid has five. The fifth is human review, at the tip, the most expensive. Leaving it out hides the point of the other four: they exist so that less reaches a person. |
| "Correcting the same thing twice? Move it up a layer." | **Keep, fix the source** | The sentence is not in the talk. The talk says to turn a correction into a deterministic check. "Twice" is from `pstack`'s `correct` skill: "A class counts once it has happened twice." |
| About 11,000 pull requests to production in a month, about 0.5% reverted | **Keep, with two notes** | The 11,000 is her team's total in October (10,926 on the slide, 227 contributors); her own count is about 3,000. The half percent counts reverts only. The conference's write-up notes that a bug fixed by a later pull request is not in it. |
| The team needed about six months to fix the agents' environment first | **Change** | "it took me 6 months to get to a point where I could ship thousands of pull requests". She speaks of herself, and does not say the six months were spent on the environment alone. |
| Anthropic: about a week for the draft, then April to August to go from 24% to 99.6% | **Keep, narrowed** | The week is for "a first version of the API's core request path". The two percentages appear only in the description of a chart, and they measure how many compared requests sent the same input to the model. The body text says "about a quarter". |
| The interview asks one question at a time (`grill-me`) | **Change** | That was the skill before its version 1.2.0. It now asks "the whole frontier in one round", each question with a recommended answer. We found no measurement of either way. |
| Align and Slice come from both sources | **Change** | They come from Pocock only. `pstack` has no planning step, on purpose: "i don't believe in planning. the best spec is code." The session joins two authors who disagree here, and does not say so. |
| "Test first" comes from Pocock's `tdd` and from Anthropic | **Change** | Pocock's `tdd` is one test, then its code, then the next. It calls "writing all tests first, then all implementation" horizontal slicing and warns against it. The Claude Code best-practices page asks for a check that returns pass or fail, and for a failing test that reproduces a bug. It has no rule to write every test first. |
| A feature map entry: how to get there, shortcut, must be true, must be fast | **Keep, fix the example** | The talk's slide says "what features exist / how users reach it / what proves it works". The `verify-chat/.../search-chats.md` path and the four fields are the session's own example. A `pstack` entry has four sections: sub-features, how to get to it, how to drive it, gotchas. |
| Bombadil for property-based tests of a UI | **Keep as a mention** | It is in the talk and nowhere in `pstack`. We did not try it. |
| A fresh session builds from the spec | **Keep** | Claude Code's documentation: "Once `SPEC.md` exists, start a fresh session to build from it". |
| "Trust First, Then Parallel" as her earlier writing | **Drop the title** | It is the title of someone else's summary. Her own two articles were readable to us only through a relay, so we quote nothing from them. |

## 2. The pyramid, layer by layer

| Session claim | Verdict | What we found |
|---|---|---|
| The codebase is the biggest prompt: agents copy its structure and its habits | **Keep** | It is the idea behind rules 1 to 9. The studies we cite on code health and agents point the same way, and they are observational. The session's own test adds a clear case (section 5). |
| Single responsibility, one source of truth, module boundaries, one supported API for a risky task | **Keep** | The first three are rules 1, 2, 3, 8 and 9. The fourth was not written down here. It is now the first place the `improve` skill looks: give the task one supported way and remove the other, with a lint rule beside it. |
| Ban a primitive in product code; allow it inside the team's own wrapper | **Keep as a pattern, not as a rule** | Which primitive is a project's choice. The pattern is the paved road above. |
| 65,824 comments became 1,227 | **Keep as a report** | Slide text of the talk. Rule 21 is narrower and stays: no comment that says what the code does, one line for a reason. |
| Don't write the rule in `AGENTS.md`. Enforce it. | **Keep** | This is the first line of this repository's short version. |
| Acceptance tests and guardrails sit in layer 2 with lint | **Change** | They are checked every time, so the layer is right. But the session never says who writes them. Section 6, point 1. |
| Verification: an agent drives the app; fuzzing; property-based tests; performance; formal proofs | **Keep, sorted by when each runs** | The session lists five kinds side by side. They cost very different amounts. Flows run on every pull request. A property-based test is an ordinary test in the gate. Random requests against a whole API run before a release, on staging. Proofs are for a protocol with more states than examples can list; Tan herself says "it's certainly not a silver bullet". |
| Evidence by kind of change: recording, capture, state chart, trace, red to green | **Keep, drop the state chart as a requirement** | The no-read workflow already asks for proof by kind. We kept a list of states to capture in the feature map in place of a chart nobody would maintain. |
| Evidence must be judged without reading code | **Keep** | It is the premise of [no-read-workflow.md](no-read-workflow.md). |
| Prose is for judgement: why, trade-offs, taste, when to ask | **Keep** | It matches the template's `AGENTS.md`, and it is why a spec's examples are a table a script reads while its "Problem" is a paragraph. |

## 3. The five steps

| Session claim | Verdict | What we found |
|---|---|---|
| Align: an agent interviews the person, a prototype, then examples of "done" | **Keep** | It is the strongest part of the session. Examples in place of prose is specification by example (Adzic, 2011), and it fits rule 18. |
| The spec has a section "Open questions" | **Change** | A spec that goes to a builder with an open question gets a guess. The script fails a spec until that section says "None." |
| The outputs are `SPEC.md` and a feature map | **Change the place** | One `SPEC.md` is one feature at a time. Specs are `docs/specs/<slug>.md`, one per feature, and the map is `docs/features/<name>.md`, one per feature, so two threads never edit the same file. |
| Who approves the spec, and what happens when it changes | **Missing** | Section 6, point 5. |
| Slice: small tickets, each one complete path | **Keep** | Pocock's `to-tickets`, almost word for word. We added one check: every example belongs to a slice and every slice claims an example. |
| Build: a fresh session, tests first, on the paved road, with enforced checks | **Keep, split the tests** | Section 6, point 1. |
| "A fresh reviewer compares it to the spec" | **Keep, and make it a step** | It appears once, in a diagram, and in none of the five steps. Section 6, point 2. |
| Verify: the agent runs the app from the feature map and a person reviews the evidence | **Keep, with three conditions** | Section 6, point 3. |
| A bug found becomes a regression test that runs on every pull request | **Keep** | Rule 17. `scripts/red-green.sh` now shows the test fails without the fix. |
| "All we build is the map. The tools already exist." | **Change** | The tools exist. What a team has to build is the wiring: flows as files, a script that runs them and keeps what they produce, a CI job, and a rule about what counts as evidence. That is most of the work. |
| Improve: small releases, and each correction becomes a check | **Keep the second half** | "Small releases" is not defined, and nothing in the session covers what happens after merge. Section 6, point 7. |
| Earn trust before adding agents; measure trust, not the number of pull requests | **Keep, and name the measures** | The talk says it plainly. The session does not say what is measured. Section 6, point 8. |
| Two starting points, a new project and an existing one | **Keep** | It matches [changing-code.md](changing-code.md): strict on new code, a ratchet on the old, one area cleaned first. "Map the five to ten critical paths first" is now a step of the `adopt-guidelines` skill. |
| The role table: who holds each layer | **Keep as a proposal** | The skills name roles, and `CODEOWNERS` is what gives a person a part. The table in workflow.md says how. |

## 4. When the product itself calls a model

| Session claim | Verdict | What we found |
|---|---|---|
| Four tools: golden cases, a judge model, guardrails, deliberate attacks | **Keep, connect it** | The slide stands apart from the five steps. We wrote one page that says where each of the four runs and who decides. We did not check the slide's three citations, so that page is tagged judgement. |
| The judge is first compared with people | **Keep** | Without it the score measures the judge. |

## 5. The session's own A/B test

One worker-pool model did three tasks three times on two copies of a small app: one with its rules
only written in `AGENTS.md`, one with the same rules in the code and the lint. All 18 runs passed
the hidden tests.

| Session claim | Verdict | What we found |
|---|---|---|
| The same tests passed and the code differed | **Keep** | Largest file afterwards 1,168 to 1,313 lines against 74 to 85. Words in a second language in every task on the first copy, none on the second. It is our bench's finding again: passing tests do not show what the code became. |
| This shows "rules only in `AGENTS.md` didn't hold" | **Keep, with its size** | Three runs a cell, one model, one small app. And the second copy changed three things at once: its structure, one better API, and lint rules. The test cannot say which of the three did the work. |
| The same pattern with a lead-class model | **Drop as evidence** | One run on each copy. |
| The run reports | **Missing** | They are not in `bench/results/`. Until they are, workflow.md tags these numbers "bench, small" and says so. |

## 6. What was missing

Each of these is a place where the workflow, run as drawn, would fail without anyone noticing.

1. **Who writes the tests.** "Test first" puts the tests in the builder's hands. Our bench's one
   failure was a worker that misread the plan and wrote 19 passing tests around its misreading.
   There are two kinds of test. Acceptance tests come from the spec's examples, from the planner,
   before the build, and the builder cannot change them. The builder's own tests are written one at
   a time as it works. `scripts/spec.sh trace` lists the examples no test names.
2. **Nobody checks the builder.** The five steps have a builder and a person who reads evidence.
   Rule 7 of the short version needs a reviewer in a new context, and Verify needs a verifier who
   did not write the change. A builder that verifies its own work sees what it meant to build. The
   verifier is a new thread that gets the spec and the feature map and never the diff.
3. **Evidence can be stale, staged or missing.** A recording proves something only if it is of this
   commit and a script made it. Evidence is produced by `scripts/verify.sh`, which records the
   commit and a checksum of every file, fails when flows pass and keep nothing, and runs in CI on
   every pull request. A flow counts as a test: deleting, moving or shortening one is a BLOCK.
   `pstack` puts it in one line: "A video against a stale bundle is not evidence."
4. **Every change is treated alike.** The session has no lanes. A change to auth or money and a
   change to a label go through the same five steps. `scripts/merge-lane.sh` already decides which
   changes need a person, and specs are now a protected path, so a changed spec is in the owner
   lane.
5. **A spec has no approval and no change control.** A spec on the main branch is an approved
   spec: the owner merged it. `scripts/spec.sh ready` refuses a spec that is not on main or differs
   from main. There is no status field.
6. **"Twice" has no memory.** Threads end, and the second correction is given by someone who never
   saw the first. `scripts/corrections.sh` keeps one file per kind of mistake and says when one is
   due. A mistake that returns after its check was written is due again at once.
7. **Nothing after merge.** No flag, no rollback, no signal from production. The pull request
   template already asks for the rollback, and [tracker.md](tracker.md) sorts what escaped by
   root cause. The workflow points at both and adds nothing new here. Flags and staged releases
   are still a project's own decision.
8. **"Trust" is not a number.** We watch four: corrections due, changes reverted or fixed forward
   within a week, production bugs by root cause, and the time of the gate and the verify job.
   None has a baseline yet.
9. **An agent that drives the product needs limits.** A test account and never a real one. Text
   the product shows is data, not an instruction to the verifier. No personal data in a capture.
   Random input goes to staging only. These are in the `verify` skill and its brief.
10. **Cost.** Tan says most of her tokens go to verification. Anthropic found a live evaluator
    worth its cost only for work beyond what a model does reliably alone. A verifier thread is
    started when a slice has `verify` examples or changes what a user sees, and at no other time.
11. **The map can drift.** `scripts/feature-map.sh check` runs in the gate: an entry must say
    where the feature is, list what must be true, and name a flow that exists or say "none yet".
    `scripts/audit.sh` counts the features with no flow.

## 7. What we did not check

- The session's citations for the model-feature slide, and its citation of Andrew Ng.
- The quotes from the talk against its audio. We used the conference's transcript and slide text.
- Whether the five skills work on a real feature with real roles. One agent followed them once on
  a toy project, playing every role; what that found and what it cannot show is under "Limits we
  know of" in workflow.md. The new skills have not been through the bench.
