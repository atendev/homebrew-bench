# Decision report: Live pre-cast at start

Council: APPROVE at round 4 of 5 (claude 9, gemini 10, gpt 10), at `440e673`. Full `cargo test` passes there (720 tests). Engine 0.1.58.

## Decisions

| # | Question | Options | Choice and reason | Who |
|---|---|---|---|---|
| 1 | How does a monster declare a pre-cast? | A stat block field; the same flag as PCs | Same `bench start --pre-cast` flag. Having time to prepare is a fact about the encounter, and batch and stat block fingerprints stay as they were. | implementer |
| 2 | Who picks PC targets? | Policy ranking; the user | The user, as for `bench action`. Targets must be on the caster's side, without repeats and within the count. | implementer |
| 3 | Which spells can be pre-cast? | Any; `long` only | `long` only. Anything else is cast in the fight. | implementer |
| 4 | Homebrew slot above the entry's level | Accept; refuse without an upcast rule | Needs `scaling` or `upcast_clause`. | implementer |
| 5 | Second concentration pre-cast by one caster | Replace the first; refuse | Refused. | implementer |
| 6 | Pre-cast that leaves nothing lasting | Refuse; warn | Warn. The slot is still spent and the agent may have something to resolve by hand. | implementer |
| 7 | Stat block action casting a homebrew `long` spell | Allow; keep refusing | Still refused, and the message points to `--pre-cast`. | implementer |
| 8 | Party member with no spell slots | Free cast; refuse | Refused for a leveled spell. A monster with none casts at no cost, as in a fight. | implementer |
| 9 | Entry that carries no effect (agent clauses only) | Require a target; require none | Needs no target. Any named still pass the side, repeat and count checks, and the cast lands on the caster when none is named. | gemini seat raised it (round 2), main thread chose |
| 10 | Self-only entry given its caster's own id | Accept as harmless; refuse | Refused, as ADR 0022 says. The round 2 fix still accepted it once. | gemini (round 2) and gpt (round 3) |

## Audit

| Round | Verdicts | Outcome |
|---|---|---|
| 1 | gpt APPROVE 9; claude DISAPPROVE 7; gemini no reply, cancelled | Claude's points rebutted or declined |
| 2 | claude DISAPPROVE 6 (ADR amendment not shown in its brief); gemini DISAPPROVE 7 | ADR hunk supplied; decisions 9 and 10 |
| 3 | claude APPROVE 8; gemini APPROVE 9; gpt DISAPPROVE 7 | Decision 10 completed |
| 4 | claude APPROVE 9; gemini APPROVE 10; gpt APPROVE 10 | Approved |

## Declined minor problems

- "A monster without spell slots casts free" (claude, round 1). `spend_slot` charges no slotless monster during a fight either.

## Worth knowing

- An entry with no target cap that is not an area spell takes any number of named allies in live mode. Batch gives it one.
- The live-mode skill docs are not updated here. That is ticket 041.

## Gates

Runner gates from the master brief applied: commit without asking, no CI run, no PR, no merge, map.md left to the master.
