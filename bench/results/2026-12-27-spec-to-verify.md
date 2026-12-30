# Pilot: the spec-to-verify workflow against the one before it, 27 December 2026

One task (a `refund` command for a small command-line order tool), two runs a side. DeepSeek V4.1
Flash 1214 at its highest effort played every role. Old: this repository at `6dbc139`. New: at
`bc748a9`. The request, the owner's answers, 21 hidden tests and the comparison rule were fixed
before the first run.

| Run | Side | Hidden tests | Sessions | Output tokens | Model busy | Blind quality, of 25 |
|---|---|---|---|---|---|---|
| k1 | old | 20 of 21 | 3 | 76k | 9 min | 18 |
| k4 | old | 18 of 21 | 3 | 93k | 11 min | 17 |
| k2 | new | 21 of 21 | 7 | 254k | 33 min | 18 |
| k3 | new | 20 of 21 | 7 | 179k | 25 min | 22 |

**No signal.** The rule asked that both runs of one side beat both of the other, on tests or on
quality. Neither happened. The new workflow used about 2.6 times the output tokens.

## What was seen

- The interview asked which order statuses may be refunded in 2 of 2 new runs. Of the old runs, one
  wrote down a wrong assumption that the owner corrected, and one shipped the fault with every check green.
- One of two verifiers found that refunding a line with a negative price made the whole data file
  unreadable. The builder, the reviewer and every script had passed it.
- Six of six reviews said NO FINDINGS, that change included.

## Faults in the workflow, and what became of them

| Fault | Now |
|---|---|
| `slice` cut one small command into 5 and 6 slices, a limit apart from what it bounds | The skill starts from one slice and names the reasons to cut |
| `verify` did not say to try every kind of value the data may hold | Step 5 says so |
| `verify.sh` printed PASS on the run whose verifier reported `failed` | `verify/findings.md`: an open line fails the run |
| `red-green.sh` passed a set in which 6 of 15 tests were green before the work | `--each` runs every name by itself |
| `review-brief.md` compares with the plan only, so it cannot see a hole in the plan | Not changed. `risk-brief.md` and the challenge to the spec look there; neither was part of this pilot |

The first four were fixed on 30 December 2026. The pilot was not run again, so the scripts are shown to
work by `scripts/selftest.sh`, and the changed wording of the skills is untested.

## Limits

Two runs a side and one small task, which the old workflow already nearly solved. The operator, who
also judged, had written the workflow and knew the sides. The owner's part capped the new side at two
slices. Reviewers and verifiers kept their thread between slices. No pull requests and no CI.
