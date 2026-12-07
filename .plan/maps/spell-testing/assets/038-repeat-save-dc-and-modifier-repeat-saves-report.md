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

AUDIT_PLACEHOLDER

## Surfaced tickets

- Build repeat saves (task, blocked by Build flat save bonuses).
- Repeat save timing (grilling).
- Durations that end on concentration loss or a repeat save (grilling).
- SRD spell entries with repeat saves (grilling, blocked by the three above).
