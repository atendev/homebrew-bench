# 147 Build save counts: decision report

Built 116's `saving_throw.save_count`: loader rules, engine tally, live event and tally strings, planner walk over tally states, an ADR 0005 subsection and the CONTEXT term. No entries, no regen.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Planner policy version | bump from v18 (stales 6,820 curve rows and 531 spell rows) or keep | keep v18; this ticket has no regen and no entry uses the key | implementer |
| Where the tally lives | on each group instance, or `EncounterState.save_tallies` | `save_tallies` | implementer |
| `bench show` tally (116 names it) | add the command or skip | skipped, `bench show` does not exist | implementer |
| Which round's state prices round k | before or after the k-th repeat save; sum or mean | after, mean; reading before the save prices Flesh to Stone's conversion at 0 over the 2-round horizon, and a sum would exceed the flat per-save value (ADR 0005) | implementer, gemini raised it in round 1 and dropped it |
| Extras beyond 116 | add or leave | triggering-attack walk covers `save_count.conditions`; empty `source_ability` is refused | implementer |
| Held discount for tied group modifiers | discount in both places or once | once: the modifier's own value carries it | claude seat, round 2 |
| Target immune to the whole group | price the conversion or zero | zero, matching the engine, which starts no tally | gemini seat, round 2 |

## Audit

| Round | claude | gemini | gpt | Outcome |
| --- | --- | --- | --- | --- |
| 1 | DISAPPROVE 6 | DISAPPROVE 6 | skipped | held-value and converted-condition bugs fixed |
| 2 | APPROVE 8 | APPROVE 8 | skipped | three minors fixed or declined |
| 3 | APPROVE 9 | APPROVE 9 | skipped | changed hunks only, approved |

gpt was skipped: Copilot had 17 credits left (20 needed).

## Declined minor problems

- No test for a down bearer's frozen tally or for `on_end` firing on conversion (round 1).
- The planner averages an alive share over the horizon and applies it to a modifier value that is already weighted by round. The share is approximate (round 2, claude).
- `Effect::applies_condition` does not look at `save_count.conditions`. Its production use is the zone `hold` load rule, which is about what holds the target at landing (round 2, gemini).

## Known limit

A counted save with `successes: 1` can price below the same save without a count.

## Gates skipped

Auto mode: no confirmation before or after building, and the commit gate committed without asking.
