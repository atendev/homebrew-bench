# 180 decision report: stat block auras that act at the start of a turn

Resolved in auto mode. The main thread wrote the questions and recommendations. One grilling subagent (sonnet) answered two rounds. No engine code was written.

| # | Question | Options | Decision | Made by |
| --- | --- | --- | --- | --- |
| 1 | Shape | keep refusing; `zone` on a trait; a new `aura` variant | `zone` on a trait | recommendation, accepted |
| 2 | Limits | which zone keys and moments a trait may use | origin `self_`; no `duration`, `turns`, `move`, `hold`, `appear` or `usage` | recommendation, accepted; the subagent also refused `enter`, see 13 |
| 3 | Life | always on; switched on | always on from joining the fight to the bearer's death | recommendation, accepted |
| 4 | Two bearers | shared once-per-turn record; one per bearer and trait | one per bearer and trait | recommendation, accepted |
| 5 | Duration | `until_end_of_turn`; `until_end_of_next_turn`; new `until_start_of_next_turn` | the new one, counted on the affected creature | recommendation, accepted |
| 6 | Immunity after a success | clause; a meaning for `immunity_after_success` on an aura's save | the key, as aura immunity | recommendation, accepted; the subagent added that `zone enter` and `leave` never clear it |
| 7 | Incapacitated bearer | clause; `while_able` | `while_able` | recommendation, accepted |
| 8 | Sight | clause; `needs_sight` | `needs_sight`; "true form" stays a clause | recommendation, accepted |
| 9 | Who is affected | change the reading; keep ADR 0025's | keep it; `spares: chosen` for "any enemy" and "of its choice" | recommendation, accepted |
| 10 | Planner | value the aura; no change | no change, recorded as a limit | recommendation, accepted |
| 11 | Versions | vintage or epoch step; none | none for the build | recommendation, accepted; see 15 for the fixtures |
| 12 | Tickets | one or several | build, then fixtures with a regen; 181 moves behind the build | recommendation, accepted |
| 13 | `enter` on a trait | refuse; allow | allow, because homebrew auras use it and the author picks the moments | main thread challenged, subagent agreed |
| 14 | Does Death Glare see the Frightened target? | only if the target acts first; in either order | in either order | main thread challenged, subagent conceded |
| 15 | Vintage step when fixtures switch | needed; not needed | not needed, since a save holds its own stat block copies | main thread challenged, subagent agreed |
| 16 | Edge states | condition ends with the bearer; keeps its own end | keeps its own end; a healed bearer has its aura again | recommendation, accepted |
| 17 | Names and credit | spell id; trait id with no source spell | trait id, no source spell | recommendation, accepted |
| 18 | Records | new ADR; amend ADR 0025 | amend in the build; two glossary terms now | recommendation, accepted |
| 19 | Intake | none; text and a moment table | text and a table, in the build | recommendation, accepted |

## Facts checked

- Nine fixtures have such an aura: Ghast, Hezrou, Pit Fiend and Sea Hag at the start of a turn, and Azer Sentinel, Balor, Fire Elemental, Remorhaz and Salamander at the end of the bearer's turn. All are `unmodeled`.
- `ZoneFired` keys on creature and spell id only.
- `immunity_after_success` is in the type and no engine code reads it. Ticket 117 gave it a meaning on repeating spells.
- The `zones` fingerprint feature already reads traits (`bench-core/src/row_fingerprint/features.rs`).

## Gates skipped

The commit question, the CI steps and the Jev audit, as the master's brief says. `deslop` was not run because the diff has no code.

## Audit

Council in single mode (Claude haiku). The Gemini weekly quota was used up and Copilot had 17 credits left, so those two seats were skipped.

- Round 1: DISAPPROVE, 6. Blocking: switching fixtures needs a vintage step. Rebutted: ADR 0035's vintage protects replays of saves, a save reads its own stat block copies (`bench-core/src/engine.rs:331`), and a new fight always runs the current vintage. Minor: the ticket did not say it narrows ticket 117's refusal. Fixed. Minor: report row 15 has the vintage gap too. Rebutted with the same evidence.
- Round 2: APPROVE, 8, no problems. No minor problem was declined.
