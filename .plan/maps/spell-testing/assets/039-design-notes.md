# Design notes: Batch pre-cast for long spells (039)

Worked out by the first implementation thread. No code written yet. Record the judgement calls (marked *) in the decision report.

## Shape

New module `bench-core/src/pre_cast.rs` (add to `lib.rs`), which Live pre-cast at start (040) can reuse:

- `PreCast { caster_block, spell_id, slot_level: Option<u8> }`
- `lasts(spell, level) -> bool`: the static "nothing carries" check
- `cast(state, &PreCast, constants) -> Result<Vec<EngineEvent>, _>`

`BatchSpec` gets `pre_cast: Option<PreCast>`. Add `pre_cast: None` at the other constructors: `spell_panel.rs:257,514`, `baseline.rs:404`, `bench/src/main.rs:1026`, `batch.rs:1654` (test), `tests/calibration.rs:21`. Set it only in `spell_lift.rs` `batch_spec` (line ~338) when `swapped && casting_time == Long`, from the first `spell_panel::is_caster` member. `member_fights` and `replay_fight` both go through it.

## Engine (`engine.rs`)

- Split `cast_spell` (line 957): move everything after the counter window (spend slot, resources `{id}:slot:{level}`, concentration, clause events, `resolve_effect` loop) into `commit_cast`. The pre-cast pushes a `cast` event ("{id} casts {spell}", which `tally_casts` counts) and calls `commit_cast`. No spell-cast windows.
- First actor: `live::start` has already rolled initiative, `round == 1`, and no turn-start runs for the first in order (`start_next_turn`, ~line 2060). Add `open_first_turn(state)`: `tick_source_rounds(state, active)` (plus `fire_on_end`) and `start_of_turn(state, active)` (line 2023). This makes `rounds: N` end at the caster's Nth turn start. `started_round = 1` handles minutes and hours.

## Batch `fight` (batch.rs:789)

After `reactions.decider` is set: log a `PRE-CAST` line, cast, `log.events`, then the `INITIATIVE` line, then `open_first_turn`. Match the combatant by `stat_block_id` on `PARTY_SIDE`. Zero that spell's `tally.healing`* (heal applies per ticket but restores nothing at full HP; `tally_casts` counts as rolled).

## What carries (from `engine::cast_effects(spell, level, block)`)

- `temp_hp`, `heal` (applies, does not count as lasting)
- `timed_modifier` with a duration other than instant, triggering_attack, until_end_of_turn, rounds 0. `bearer: self` always carries.
- Target-borne modifier is harmful* when: add < 0, subtract_dice, disadvantage, halve, speed set 0, reactions none. Harmful ones are dropped, unless the entry also has a helpful target-borne modifier or temp HP (a buff's drawback rides along). Enemy-only debuffs then read not measured.
- `condition`: only `invisible` is helpful*.
- `area`: apply the rule to the inner effect, keep the wrapper.
- Everything else dropped, including `roll_modifier`*: `resolve_effect` treats it as a no-op on cast (trait-only), so the ticket's "roll modifiers" means advantage/disadvantage timed modifiers.
- `lasts` = any carried non-heal effect, or homebrew with `agent_clauses`, or homebrew with `upcast_clause` and level > spell.level. Unresolved clauses are already refused in `spell_lift::run`.

## Targets

- All carried effects `bearer: self` -> caster.
- Any carried `area` -> whole side (the area's own `target_count` still truncates).
- Else first `cap` of the ranking, cap = `cast_effects(..).target_cap`, `None` -> 1* (as Batch targets up to a spell's cap, 032).
- Ranking: new `pub(crate)` fn in `tactics.rs` next to `modifier_plan` (line 886): `bearer_value(BuffOutlook::new(actor), ally, target-borne modifiers)` scored with `w.expected_damage/control/survival`; ties to the caster, then allies by id. Temp HP and conditions score 0, so ties.

## Lift runner and report

- `unmeasured_reason` (spell_lift.rs:122): replace the `long` reason with `long && !pre_cast::lasts` -> "nothing it does lasts on its own side into a fight that starts at full health, with no enemy present before initiative". Update the test at ~line 750 (`each_not_measured_reason_names_its_cause`).
- `Row` gets `pre_cast: Option<String>` (skip if none): "cast before every fight, costs no turn and starts at round 1, so it is a best case[; holds concentration from round 1]. Do not compare its lift with an in-fight spell's as equals." Print it in `spell_report::render_text` (line 254; row notes print at ~356). Check `Row` literals in `spell_report.rs:417` and `spell_lift.rs` `measured_row`/`unmeasured_row`.

## Checked facts

The seven SRD `long` entries have no effects except heals (prayer-of-healing, regenerate), so all read not measured. `delayed` is not run by the engine yet (030).
