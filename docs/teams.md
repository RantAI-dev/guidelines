# Two workflows: a full team and a lean one

[workflow.md](workflow.md) describes five steps. The steps, the files and the checks are the same for
every team. What differs is who holds each step and where the work changes hands. A project says which
one it follows in `.agents/team`, and may change it later without moving a file.

| | Full | Lean |
|---|---|---|
| Who | Product, design, engineering and QA are different people | Product codes. Design builds the front end. QA comes once, at the end |
| The page agents and people follow | [team-full.md](../template/.agents/skills/feature/team-full.md) | [team-lean.md](../template/.agents/skills/feature/team-lean.md) |
| Who writes the spec | Product, with design, QA and engineering in the same pull request | The maker |
| Who approves it | Product or engineering, whoever did not write it, and QA | The designer, after a new agent has challenged it |
| Who looks for security, data loss and speed | QA and engineering, and the risk review for risky paths | The risk review for every slice, and the scripts |
| When QA looks | At the draft spec, and at each slice | At the whole feature, before the release |
| A screen like one that exists | Built to the pattern by engineering | Built plain by the maker, finished by the designer in a last slice |
| A new path or layout | Design first, then the build | Design first, then the build |
| Main risk | Waiting for each other | One person misreads the need and nobody notices |
| What answers it | One pull request that all read on its first day | The challenge, and a second person who approves the spec |

## The rules both share

**1. A new flow is designed before it is built; an existing pattern need not be.** The spec's Design
section says which it is. Code first is fine when the UI kit already decides the look. When the path
itself is new, polish afterwards changes the paint on the wrong room.
*Enforced by* `scripts/spec.sh check`: the kind must be stated, and an existing pattern names what it is like.

**2. The approved design is an image in the repository.** The design tool is for exploring. A link can
change after the yes, and an agent may not be able to open it.
*Enforced by* `scripts/spec.sh check`: a new flow without an image, or with one that does not exist, fails.

**3. Nobody approves what they wrote.** *Enforced by* the git host, once a review from code owners is
required: an author cannot approve their own pull request.

**4. Design owns the UI kit.** A fix there reaches every screen; a fix in a feature reaches one.
*Enforced by* `CODEOWNERS`.

**5. In the lean team, a feature with a screen ends in a polish slice**, and is not released before it.
Without it the plain version stays. *Enforced by* `scripts/spec.sh check` for the slice. The release is a
person's decision and no script holds it back.

**6. Every spec answers nine risks**: access, bad input, the same moment, data loss, load, secrets and
personal data, injection, outbound calls, abuse. Each names the example that settles it, or says why it
cannot happen. *Enforced by* `scripts/spec.sh check`.

*Evidence:* judgement, all six. They follow from how the two teams are staffed. Neither workflow has been
run on a real feature yet.

## What stands in for QA in the lean team

| QA would ask | What asks it now | Kind |
|---|---|---|
| Did you think of …? | The Risks table, and the challenge by an agent that did not write the spec | Script and agent |
| Can somebody without a login, or from another tenant, get in? | `sweep.rs` in the `rust-web` starter, against every endpoint | Script |
| What if a field is missing, or is nonsense? | The same | Script |
| Is it slow with much data? | The same for the number of queries; an index for each tenant's list; 150 kB for the first screen | Script |
| Is a dependency known to be unsafe? | `scripts/audit-deps.sh`, each night and when a lockfile changes | Script |
| Did a key end up in the code? | `scripts/security.sh` (gitleaks) in the gate, and the guard's own patterns | Script |
| Can I break it in a way nobody listed? | `risk-brief.md` for each slice, and `verify` | Agent |

On the six coupon runs of 27 December ([sources](sources.md)) the sweep found the fault that erased a
date, which our 29 hidden tests had passed, and a second endpoint that accepted what its description
refuses. It had no false alarm in the other four. *Evidence:* our own runs. It was written after we knew of
the first fault, so this shows that it catches the class, not that it would have been thought of.

**What nothing here replaces:** whether the feature is worth having, whether it is understood by somebody
who did not build it, load by many users at once, limits on how often a caller may ask, and a penetration
test. A project that is not from the starter has the table, the two agents and the audit of its own stack,
but no sweep.

## Set it up

Write `full` or `lean` in `.agents/team`, then fill in `CODEOWNERS`. On a line with several names, the yes
of one is enough; to need two, give each its own path, as below. A later line wins over an earlier one.

| Path | Full | Lean |
|---|---|---|
| `/docs/specs/` | product and engineering | the designer, and another maker if there is one |
| `/docs/specs/*/` (the images) | design | the designer |
| `/docs/features/` | QA | a maker or the designer |
| The UI kit and the colours | design | the designer |
| `/scripts/`, `/.agents/`, `/.github/` | engineering | a maker, and one more person |

If agents open pull requests with a person's login, that person cannot approve them. Give agents a login
of their own.
