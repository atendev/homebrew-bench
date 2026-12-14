---
id: 091
title: Build summoned combatants
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build creature summons from 081: a `summon` effect with an inline stat block template (numbers may name the cast level, spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus; the loader refuses any other reference or non-integer result), the 10-combatant cap checked at the largest input values, initiative slot directly after the summoner, `command: free | bonus_action`, the vanishing terminal state, the win check, no casualties, RNG order, live and batch control, per-cast diagnostic credit, CONTEXT.md terms and the ADR "Summoned combatants" at the next free number. Engine and live.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Baselines move only in version fields. No baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-summoned-combatants-auto`, last code SHA 90fa61a. Audit round 0 (council not run yet). Work in `bench-core/src`. ADR number 0025. All 831 lib tests pass.

**Done**
- `summon.rs`: `Summon{count, command, stat_block}`, `SummonCommand{Free,BonusAction}`, formula `calc` (cast_level, spell_attack_bonus, spell_save_dc, spellcasting_modifier, proficiency_bonus; floor division), `Inputs::LOW/HIGH`, `Summon::check` (count at 32 corners <= 10, >= 1 at HIGH, no nested summon, template loads at LOW and HIGH), `count_at`, `stat_block_at`. Template/count numbers are an integer or `{"calc": "..."}`.
- `Effect::Summon` (effect.rs), `Effect::check_summons`, spell.rs `check_summons` in `parse` and `check_homebrew_list` plus a test.
- `EndState::Vanished`, `Combatant.summon: Option<SummonLink{summoner, spell_id, command, commanded}>` (encounter.rs). Engine arm for `Effect::Summon` in `resolve_effect` (engine.rs ~875) is a STUB returning Illegal.

**Left, in order (commit after each, tdd)**
1. `resolve_summon` in engine.rs: build inputs from caster block (`cast_context`, engine.rs ~1741; cast level needs passing into `bind_effect`/`cast_effects`), resolve template, snapshot the block (move `new_combatant`/`add_snapshot` from live.rs:1270-1300 to pub(crate); on id conflict suffix the block id -2, -3), id/name like live.rs `add_combatant` L:1160, same side as summoner, ranges Near to all others (both directions), engagement empty, `summon: Some(link)`, insert in `initiative_order` after the summoner and after its consecutive existing summons, `initiative_rolls[summon] = summoner's roll`, no RNG draw, log a `summon` event. Cap 10, count < 1 makes none.
2. Vanish: a helper setting `Vanished`, hp 0, clearing conditions/concentration; call from `end_held` (E:3569, spell ends or concentration lost, match link.spell_id), from apply_damage drop at 0 HP (E:3055-3075, a summon goes Vanished never Dead/Unconscious), when the summoner is Dead or removed (live.rs remove_combatant L:1238). Add `Vanished` to every `EndState` site listed in the engine fact map (E:805,1509,1847,2273,2442,2662,2971-3075,3276,3615,3664; delayed.rs:15,124,177; tactics.rs ~20 sites such as 524,643,681,1244; cast_card.rs:305; digest). `can_act` and `cannot_concentrate` already treat non-Active as down.
3. Command: engine action id `command` (bonus action, any actor with summons of `bonus_action` command) sets `commanded=true` on all of its summons; clear a summon's flag at end of its turn. `free` counts as always commanded. An uncommanded summon may only take `dodge`, a built-in action (engine has no Dodge; model it as a logged no-op or attackers' disadvantage, pick the cheaper and record it in the ADR); refuse other actions with "command first or Dodge". In `tactics::choose` return Dodge for an uncommanded summon. Batch command scoring belongs to ticket 2.
4. Batch: `decided` (batch.rs:921-934) counts only non-summon Active; `pc_deaths` (B:908-913) and role warnings (`failure_labels` B:1096) skip summons; `Log::tally_casts` (B:1211-1243) credits a summon's damage/heal to the cast that made it (map summon id to (caster, spell)); side totals keep summons.
5. Live: `add_combatant` precedent; the agent drives monster summons, the user rolls dice for party summons (PcDice path); live refuses a non-command, non-dodge action for an uncommanded summon; digest shows summon owner.
6. RNG test: a fight with no summon draws exactly as before (compare cursor/outcome with a fixed seed).
7. Docs: ADR `docs/adr/0025-summoned-combatants.md` (layout of ADR 0024), CONTEXT.md terms (Summon, Summoned combatant, Vanished, Commanded) in the `**Term**:` / `_Avoid_:` format, CHANGELOG and engine version bump if the repo does one per engine change (check Cargo.toml 0.1.78; baselines move only in version fields, do not regen), JSON schema regen if a snapshot test needs it.
8. Council audit (five rounds max), decision report at `.plan/maps/spell-testing/assets/091-build-summoned-combatants-report.md`, timing close, resolution in this ticket, push, return DONE.

**Read first**: summon.rs, engine.rs resolve_effect (623-895), commit_cast (1132), end_held (3569), live.rs add_combatant (1137-1226), batch.rs 906-934 and 1211-1243. Engine fact maps came from two Explore subagents; their line numbers are from 90fa61a.
