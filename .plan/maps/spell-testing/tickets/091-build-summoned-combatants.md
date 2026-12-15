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

Branch `t3/build-summoned-combatants-auto-2`, last code SHA 544dc63. Audit round 0 (council not run). 843 lib tests pass. Work in `bench-core/src`. ADR number 0025. Run cargo with `nice -n 19`.

**Done (commits 72c4ae8, 0e67389, d4a4105, 544dc63)**
- Earlier: `summon.rs`, `Effect::Summon`, `EndState::Vanished`, `Combatant.summon: SummonLink`, loader checks.
- Step 1: `resolve_summon` in engine.rs (template resolved in `bind_effect` via `CastContext.level`/`proficiency_bonus`; `Summon.spell_id` is a serde-skipped field set by `tag_summon` in `commit_cast`). `new_combatant`/`add_snapshot` moved to encounter.rs (pub(crate)). Cap is 10 per cast (count clamped), not per fight.
- Step 2: `vanish`/`vanish_summons` in engine.rs (0 HP, `break_concentration` by spell id, dead summoner, `end_concentration_on_leaving` so live remove works). `EndState::is_gone()` used at delayed.rs:15,124 and tactics.rs ranked_opponents.
- Step 3: `summon_action` in engine.rs (built-in `command` bonus action and `dodge`, logged no-op that spends the action); `finish_turn` clears `commanded`; `tactics::choose` returns None for an uncommanded bonus_action summon. Tests in `engine/tests/summon.rs`.
- Step 4 code: batch.rs `decided` ignores summons, `failure_labels` skips summons, `tally_casts` credits summon damage/heal to `link.spell_id`. `pc_deaths` needs no change (summons never go Dead). No test yet for this step.

**Left, in order (commit after each)**
1. Test for step 4 (build a small state, check `decided` with only a summon standing, and `tally_casts` credit). A batch-level test with a spell that summons also works.
2. Live (live.rs): agent drives monster summons, user rolls dice for party summons (PcDice path); live refuses a non-command, non-dodge action for an uncommanded summon (engine already refuses); digest shows summon owner (digest.rs). Check remove_combatant (live.rs ~1238) vanishes summons: it calls `end_concentration_on_leaving`, which now does.
3. RNG test: a fight with no summon draws exactly as before (fixed seed, compare `state.rng`/outcome). resolve_summon draws nothing (tested).
4. Docs: `docs/adr/0025-summoned-combatants.md` (layout of ADR 0024; record Dodge as logged no-op, policy None for uncommanded, per-cast cap, `Summon.spell_id` skip field), CONTEXT.md terms (Summon, Summoned combatant, Vanished, Commanded; `**Term**:` / `_Avoid_:` format), CHANGELOG and engine version bump if the repo does one per engine change (Cargo.toml 0.1.78; baselines move only in version fields, no regen), JSON schema regen if a snapshot test needs it. Fix the unused `shape` warning is not ours; leave it.
5. Council audit (five rounds), report `.plan/maps/spell-testing/assets/091-build-summoned-combatants-report.md`, timing close, resolution in ticket (delete this section), push, PR against `wayfinder/spell-testing-master`, return DONE.

**Read first**: engine/tests/summon.rs, engine.rs `summon_action`, `resolve_summon`, `vanish`; batch.rs `decided`, `tally_casts`.
