# 122 Hideous Laughter damage-triggered repeat save: decision report

Auto mode. The main thread wrote one round of 13 questions with recommendations; a sonnet grilling subagent decided them. Design only: no engine code, no regen. Gate: wayfinder-runner council audit (AGENTS.md defines no ticket loop). Skipped gates: user interview, commit gate, CI (master's brief).

## Decisions

All recommendations came from the main thread and were accepted by the grilling subagent unless noted.

| # | Question | Options | Choice |
|---|---|---|---|
| 1 | Worth adding? | A yes; B keep the clause; C approximate with `ends_on_damage` | A. Three Dominate spells and the aboleth share the trigger. C ends the spell on every hit |
| 2 | Where? | A `until_save`; B saving throw; C new effect | A. It says when the duration's save rolls |
| 3 | Shape? | A `on_damage: normal/advantage` plus `turn_end: false`; B one `when` enum; C two bools | A. Subagent added: refuse with `ends_on_damage` |
| 4 | Trigger? | as written | Each `apply_damage` above 0, temp HP included, any source, after the concentration save; nothing when down or dropping |
| 5 | Which instances? | as written | Existing group key; only groups with the key; mixed groups refused at load |
| 6 | The save's own damage? | A refuse; B damage first; C let it trigger | B, for these saves only |
| 7 | With `repeat_damage` or `save_count`? | refuse; allow | Refuse at load |
| 8 | Several damage types? | A fix here; B disclose and surface | B |
| 9 | Advantage? | as written | One more source in the usual combination; same event and dice path |
| 10 | Planner discount? | A none, widen 160; B now | A |
| 11 | Vintage and epoch? | as written | New step `DamageRepeatSaves`; no epoch bump |
| 12 | Builds? | as written | Build plus Hideous Laughter; then the Dominates with a wide regen |
| 13 | Records? | as written | ADR 0005 bullet and glossary by the build; no new ADR |

Added by the grilling subagent and adopted as tests or build notes: re-read live instances on every trigger; the caster's own damage triggers it; one success ends Prone and Incapacitated together; the message names the trigger; stop if other rows go stale.

## Evidence

- SRD text: `data/srd/2024/5e-SRD-Spells.json` (Hideous Laughter, Dominate Beast, Person, Monster), `5e-SRD-Monsters.json` (Aboleth, Harpy).
- Damage path: `bench-core/src/engine/damage.rs` (`apply_damage`, `wake_on_damage`, `deal_damage_list`); order in `resolve_save`, `bench-core/src/engine/resolve.rs`.
- Groups: `bench-core/src/engine/repeat_save.rs` (`grouped_repeat_saves`).
- Lift: `data/baseline/spell-lift.json`, `hideous-laughter`, headline row at cast level 1, `win_lift.mean` 0.095.
- Party files: `grep -rl hideous-laughter data/party` finds nothing. `grep -rlE 'dominate-(person|monster)' data/party` finds `standard-spells.json` and `standard/standard-caster-13.json` to `standard-caster-20.json`.

## Audit

- Single mode, Claude seat (haiku). Gemini and GPT skipped: no quota, per the master's brief.
- Round 1: APPROVE 8, two minor problems. The missing citations for the lift and the party files were added to Evidence.
- Round 2, confirming: APPROVE 8, two minor notes, both declined below.
- Verdict: COUNCIL APPROVE | round 2 single-mode (haiku) | claude 8 | gemini skipped | gpt skipped.

## Declined minor problems

- The seat's grep did not show the 0.095 value. Declined: the main thread parsed the file and read `win_lift.mean` 0.095 on the headline row.
- The ticket is typed HITL but had no user interview. Declined: the run was started in auto mode, and the seat accepted this.
