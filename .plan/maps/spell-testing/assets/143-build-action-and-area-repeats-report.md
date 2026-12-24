# Decision report: Build action and area repeats (143)

Built in auto mode as a child of wayfinder-master. The design is ticket 090's Resolution.

## Decisions

| # | Question | Choice | Made by |
| --- | --- | --- | --- |
| 1 | What does `repeat: null` mean | Absent, as for every optional entry key. `true` and other strings are refused with both values named | Implementer |
| 2 | Live target count for an area repeat | No new check. It takes the targets named, as a live cast of that area does. An inner `attack` keeps its own `target_count` | Implementer, reading 090's "as in a live cast" |
| 3 | `self_` origin from the caster's position | Nothing to do: the engine has no grid and an area takes named targets | Implementer |
| 4 | Action repeat as an extra action | The policy never plans it. Live refuses it under a one-attack extra action (Haste). An unrestricted extra action takes it, as it takes a cast today | Implementer |
| 5 | `dismissal_cost` of a held action repeat | Netted the same way as `repeat_gain` | Implementer |
| 6 | `repeat_gain` baseline | Best `plan_for_inner` score among abilities with no slot or limited use and no concentration cast, cached per planning pass | Implementer, per 090 |
| 7 | Policy version, `RULES_EPOCH`, rules vintage | None bumped. Existing entries play the same, and every changed entry is a fingerprinted input. A live save with a homebrew `repeat: true` entry is now refused on load, as 090's loader rule says. A save that cast Sunbeam now gains its grant on replay; no vintage step, following 094 for entry changes | Implementer |
| 8 | Regen | Curve, panel and spell tables, stale rows only | Implementer, per the ticket |

## Audit

Single mode (the Gemini and GPT seats had no quota).

- Round 1: claude DISAPPROVE 7. Blocking: live targets and the fresh pick had no evidence (fixed, new test). Minor: no loader-limit test (fixed); two declined.
- Round 2: claude APPROVE 8. Two minor notes: it did not run tests, and it did not review the regenerated `curve.json`.

Declined minor problems: `"repeat": null` reads as absent (decision 1); the baseline cache keys on actor id alone, which is enough because a planning context reads one immutable state.

Skipped gates: requirements confirmation, the step 5 commit question (the master's brief says to commit), and CI (the master runs it on the merged batch).
