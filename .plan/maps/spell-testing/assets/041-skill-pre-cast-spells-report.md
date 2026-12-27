# 041 Skill: pre-cast spells: decision report

Ticket: [Skill: pre-cast spells](../tickets/041-skill-pre-cast-spells.md). Task ticket, docs only, built in auto mode as a child of wayfinder-master (two threads: build and round 1 audit, then handoff pickup for rounds 2 to 4). Gate: wayfinder-runner (AGENTS.md defines no ticket loop).

Branch `t3/pre-cast-skill-run2`, started from the handoff commit `5df566e` and merged with `wayfinder/spell-testing-master` (0e74b13 and later).

## What was built

- `references/spell-batch.md`: a pre-cast paragraph in the row section (what carries, who gets it), a `Pre-cast.` and a `Clause-only pre-cast.` bullet in "Reading a row", and a sharper `Not measured` example.
- `references/live-mode.md`: `--pre-cast <caster>:<spell>[@<slot>][:<target>,<target>]` under Set up step 4, with target, slot, carry and warning rules, and the `long` refusal pointing at the flag.
- `CHANGELOG.md`: one line under Added. No engine change, so no version bump.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | Where the pre-cast rules live | one new reference / extend the batch and live references | extend `spell-batch.md` and `live-mode.md`, as the ticket's Notes say | main thread |
| 2 | Which effects the docs say carry | list what the engine keeps / say "buffs" loosely | list them from `carried()` and `stays()` (`bench-core/src/pre_cast.rs:192-215`): temp HP, heals, timed modifiers that stay, only `invisible`; instant, turn-ending, triggering-attack and zero-round ones do not | main thread, after gpt round 1 |
| 3 | Live target-count rule against carried effects | document by the spell's full effects / by the carried ones | carried ones: `ready()` sets `resolved.effects = carried(...)` (`pre_cast.rs:161`), so the declaration check sees only those. Rebutted claude's round 1 blocking finding with that line | main thread |
| 4 | Heal-only and no-carry spells in batch | say they read zero / "not measured" | "not measured" when there is no clause in play and nothing carries but a heal; `unmeasured_reason` (`spell_lift.rs:122-126`) with `lasts()` (`pre_cast.rs:26-30`) | main thread, after gemini round 1 |
| 5 | Clause-only `long` spell | call it unmeasured / measured but flagged | measured, and the lift covers only the slot and concentration cost; the engine never applies the clause's text. The `Not measured` bullet was reworded in round 3 so the two bullets no longer overlap | main thread, after claude round 2 |
| 6 | Whether the caster is among batch targets | leave unsaid / say so | say so: the batch tactics policy picks up to `target_count` on the caster's side, caster included | main thread, after gemini round 1 |
| 7 | Evidence for "the report lists nothing dropped" and "casts one per fight" | add test or code | cited instead: `spell_report.rs:356` prints only the `Pre-cast:` label; `spell_lift.rs:883` asserts `casts == 1` | main thread |

## Audit

Council-audit, auto mode, full (all three seats had quota). The first thread ran round 1. This thread ran rounds 2 to 4, counting on.

| Round | claude (haiku) | gpt | gemini | Outcome |
| --- | --- | --- | --- | --- |
| 1 | DISAPPROVE 5 | DISAPPROVE 7 | APPROVE 8 | fixes and rebuttals above |
| 2 | DISAPPROVE 7 (blocking: clause-only and not-measured bullets overlap) | APPROVE 10 | APPROVE 9 | reworded the Not measured bullet |
| 3 | APPROVE 8 | not run | not run | reworded "never reads" to "never applies the clause's text" |
| 4 | APPROVE 8 | APPROVE 10 | APPROVE 10 | gate open |

Declined minor problems (claude, rounds 3 and 4, one seat each): the batch target-selection and "report does not list what was dropped" claims, and where `row.pre_cast` is set, were not in the seat's evidence file. Both were checked by the main thread (`spell_report.rs:356`, `spell_lift.rs:589` and `:265`, `spell_lift.rs:883`).

## Evidence

- Earlier thread: `cargo test` 760 passed, 0 failed, 1 ignored; live and batch smoke runs matched the docs (12 casts for 6 members x 2 fights).
- Strings the docs quote were checked in code: `stat_block.rs:391` (the `long` refusal) and `live.rs:329` (the "nothing it does lasts" warning).
- Docs only, so no baseline moved.
