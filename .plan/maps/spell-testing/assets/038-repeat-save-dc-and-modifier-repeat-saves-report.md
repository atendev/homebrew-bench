# Decision report: Repeat save DC and modifier repeat saves

Grilling ticket, resolved in auto mode as a child of wayfinder-master. The main thread read the code, wrote each question with options and a recommendation, and a grilling subagent (sonnet) decided them in two rounds. A three-seat council (claude, gemini, gpt) audited the resolution. No engine code changed.

## Decisions

| # | Question | Options | Choice | Made by | Reason |
| --- | --- | --- | --- | --- | --- |
| Q1 | Where does a repeat save's DC come from? | A: optional `dc` on `until_save`, filled from the enclosing save's resolved DC when absent; B: authors always write `dc`; C: keep DC 10 | A | grilling subagent, accepting the main thread's recommendation | By the rules the repeat save uses the original DC, and the save is the only place the engine knows it. |
| Q2 | An `until_save` with no `dc` outside any save | A: refuse at load; B: DC 10; C: actor's spell save DC | A | grilling subagent | Homebrew never gets a default. No data file uses `until_save`. |
| Q3 | Does a timed modifier with `until_save` get a repeat save? | A: yes, same time and DC, `on_end` fires on success; B: refuse it at load; C: leave it (never ends) | A | grilling subagent | Such a modifier never ends today. |
| Q4 | Several save-ended instances from one spell on one target | A: one roll per group sharing `source`, `source_ability`, ability and DC; B: one roll per instance | A | grilling subagent | A success ends the spell for that target, which is one save. Needs `source_ability` on `ConditionInstance`. |
| Q5 | Gate | A: one `EncounterSettings` bool; B: two bools; C: no flag | A | grilling subagent | The three parts only make sense together. Old saves refold as recorded. |
| Q6 | Scope | Out: repeat save timing, concentration-plus-save durations, converting SRD entries. In: glossary term, schema and docs, no baseline change forecast | As recommended, plus flag-off regression tests | grilling subagent (added the tests) | Each out-of-scope item changes mechanics on its own. |
| Q6 note | Should the timing ticket reuse the flag? | reuse; own flag | Own flag | grilling subagent (raised it) | Moving the roll changes recorded histories by itself. |
| Q7 | Sequencing | blocked by Build flat save bonuses; independent | Blocked | grilling subagent | Both builds edit `process_repeat_saves`. |
| Q8 | Which `until_save` counts as under a save? | A: direct element of `on_failure` only; B: any depth, carrying the DC through `on_end` | A | grilling subagent | One rule for the load check and the engine. |
| Q9 | Flag name | A: `repeat_saves`; B: `repeat_save_dc` | A | grilling subagent | The flag covers more than the DC. |
| Q10 | Does the load refusal depend on the flag? | A: no, always applied; B: only with the flag on | A, plus a test with the flag on and off | grilling subagent | It is a data-shape check, like `triggering_attack`. |
| Q11 | An instance with no `dc` while the flag is on (via `bench override`) | A: DC 10 with a log note; B: drop it | A | grilling subagent | Hand edits are the DM's call. |

## Audit

Council APPROVE in round 3 of 5: claude 8, gemini 9, gpt 9. The work was split across two threads: round 1 ran in the first thread, which handed off, and rounds 2 and 3 ran after the pickup.

| Round | claude | gemini | gpt |
| --- | --- | --- | --- |
| 1 | DISAPPROVE 6 | DISAPPROVE 7 | APPROVE 9 |
| 2 | APPROVE 8 | APPROVE 9 | not dispatched |
| 3 (confirming) | APPROVE 8 | APPROVE 9 | APPROVE 9 |

Ledger, with who made each call:

| # | Seat | Severity | Problem | Outcome (made by main thread) |
| --- | --- | --- | --- | --- |
| 1 | claude | blocking | Grouping by `source` lumps two spells from one caster. | Rebutted: the key includes `source_ability`, which names the spell, and an instance without one never groups. Decision 5 now says both. The seat dropped it in round 2. |
| 2 | claude | minor | No test for two spells from one caster. | Fixed: test added to the build notes. |
| 3 | gemini | blocking | Copying `source_ability` into `ConditionInstance` unconditionally changes the hashes of refolded old saves. | Fixed: the copy happens only with `repeat_saves` on; refold-hash test added. |
| 4 | gemini | blocking | No evidence that `ConditionEffect` has `source_ability`. | Fixed: decision 5 cites `effect.rs:277` and the `Effect::Condition` arm at `engine.rs:651`. |
| 5 | gemini | minor | A written `dc <= 0` should be refused. | Fixed in decision 3, with a test. |
| 6 | gemini | minor | Group order and removal order were unspecified. | Fixed: groups run in order of first member; roll all, remove by identity, then fire `on_end`. |
| 7 | gemini | minor | The load check must walk `on_end`, unlike `holds_triggering_attack`. | Fixed in decision 3, with a test. |
| 8 | gemini | minor | Decision 1's rationale ignored that `bind_effect` knows `ctx.save_dc` for spells. | Fixed: monster action saves have no cast context, so the resolved save is the one place every DC is concrete. |
| 9 | claude | minor | Whether a recast of the same spell groups with the earlier cast was not stated. | Fixed: it groups, as a stated simplification, since instances carry no cast id. |

Declined minor problems: none.

## Surfaced tickets

- Build repeat saves (task, blocked by Build flat save bonuses).
- Repeat save timing (grilling).
- Durations that end on concentration loss or a repeat save (grilling).
- SRD spell entries with repeat saves (grilling, blocked by the three above).
