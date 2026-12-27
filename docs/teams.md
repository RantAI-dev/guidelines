# Two workflows: a full team and a lean one

[workflow.md](workflow.md) describes five steps. The steps, the files and the checks are the same for
every team. What differs is who holds each step and where the work changes hands. A project says which
one it follows in `.agents/team`, and may change it later without moving a file.

| | Full | Lean |
|---|---|---|
| Who | Product, design, engineering and QA are different people | Product codes. Design builds the front end. QA is separate |
| The page agents and people follow | [team-full.md](../template/.agents/skills/feature/team-full.md) | [team-lean.md](../template/.agents/skills/feature/team-lean.md) |
| Who writes the spec | Product, with design, QA and engineering in the same pull request | The maker |
| Who approves it | Product or engineering, whoever did not write it, and QA | QA |
| A screen like one that exists | Built to the pattern by engineering | Built plain by the maker, finished by the designer in a last slice |
| A new path or layout | Design first, then the build | Design first, then the build |
| Main risk | Waiting for each other | One person misreads the need and nobody notices |
| What answers it | One pull request that all read on its first day | QA approves the examples before the build |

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

*Evidence:* judgement, all five. They follow from how the two teams are staffed. Neither workflow has been
run on a real feature yet.

## Set it up

Write `full` or `lean` in `.agents/team`, then fill in `CODEOWNERS`. On a line with several names, the yes
of one is enough; to need two, give each its own path, as below. A later line wins over an earlier one.

| Path | Full | Lean |
|---|---|---|
| `/docs/specs/` | product and engineering | QA |
| `/docs/specs/*/` (the images) | design | the designer |
| `/docs/features/` | QA | QA |
| The UI kit and the colours | design | the designer |
| `/scripts/`, `/.agents/`, `/.github/` | engineering | a maker, and one more person |

If agents open pull requests with a person's login, that person cannot approve them. Give agents a login
of their own.
