# Build delayed spell effects: decision report

Engine 0.1.60, `POLICY_VERSION` 7. Council verdict: APPROVE at round 4 (claude 8, gemini 9, gpt 9). 760 tests pass.

Gates: the runner's commit gate was replaced by the master's brief (commit without asking, the master merges). CI was skipped; the master runs it on the merged batch.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Policy version, with counter pricing already at 6 | take 7, or build both together | 7, as the ticket's policy version note allows | implementer |
| What else the entry check refuses | only the ticket's four cases, or also bad combinations | also a trigger that does not match its effect, and `rounds: 0` | implementer |
| Reach of an `instant` delayed area | read the radius, or engagement | the target plus creatures engaged with it, whatever the radius (ADR 0017) | implementer |
| A downed bearer's skipped slot | counts as its turn, or the effect waits | counts as its turn | implementer |
| A creature felled by a firing at its own slot | takes the turn anyway, or is skipped | skipped | implementer |
| Policy value of a delayed area | enemies only, or net of allies | engaged allies count against it | implementer |
| Target count of a spell with no immediate targets | no targets, or read the delayed effects | taken from the delayed effects (`TargetCount::for_cast`) | implementer |
| `rounds: N` after the source leaves initiative | cast round plus remaining turns, or cast round plus N | cast round plus N, stored as `PendingDelayed.fallback_round`. The old form fired early once the source had counted a turn | gemini seat raised it, implementer reproduced and fixed it |

The last fix changes no committed baseline: batch never removes a creature from the order and no SRD spell has a `rounds` delay, so the three tables were not regenerated again.

## Audit rounds

| Round | claude | gemini | gpt | Outcome |
| --- | --- | --- | --- | --- |
| 1 | not recorded | not recorded | not recorded | fixed: old-save refold tests, exact 0 HP assertion, area valuation test |
| 2 | 6 | 7 | 10 | fixed: trigger-less old save loaded end to end, `rounds` fallback. Rebutted: "ADR 0005 not updated" |
| 3 | 6 | 9 | 9 | claude's points rebutted or declined, below |
| 4 | 8 | not re-run | not re-run | approve |

Round 3, claude seat:

- "`bench schema spell` not regenerated" (blocking): rebutted. No spell schema file is tracked; the command builds it from the types, and its output carries `trigger` and `delayed_index`.
- "`felled` skip depends on a firing": rebutted. The loop above it already skips every downed creature.
- "old-save fixtures not in the diff": rebutted. All three are tracked; the audit diff left them out for size.

## Declined minor problems

- The changelog does not say that 14 standard caster fixtures lose Vitriolic Sphere's agent clause. The ticket's data note orders the clause dropped, and the `failed_save` trigger now models it.

## Found outside this ticket

Round durations on modifiers and conditions have the same fallback shape that was fixed here for delayed effects: `tick_source_rounds` lowers the count, and `expire_long_durations` adds what is left to `started_round`. By reading the code, one ends early when its source leaves initiative after counting a turn, against ADR 0005's "`started_round` plus N". Not reproduced by a test and not changed.
