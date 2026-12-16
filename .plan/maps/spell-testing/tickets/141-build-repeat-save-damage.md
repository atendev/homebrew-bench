---
id: 141
title: Build repeat-save damage
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build 106's `repeat_damage: [Damage]` key on the saving throw: loader rules, engine resolution at the repeat-save moment, live dice treatment, upcast `extra_dice`, and planner valuation (average repeat damage times the sum of p^k over the buff horizon). `engine_version` and the policy version both bump. It adds no entries and moves no baseline, so it is not a regen ticket.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [106 Weird fear plus repeating damage](106-weird-fear-plus-repeating-damage.md) (report: ../assets/106-weird-fear-plus-repeating-damage-report.md) (Build 1).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/repeat-save-damage-auto-mode`. Council round so far: 0 (no audit run). Tag `wfm-spell-testing-141-1797386584` (child of master, no CI, no merge, commit every time, report to `.plan/maps/spell-testing/assets/141-build-repeat-save-damage-report.md`, engine 0.1.85, ADR 0032, policy v17 to v18, no baseline regen).

Design source: `../assets/106-weird-fear-plus-repeating-damage-report.md` (decisions 1 to 12).

Done (wip commit, compiles, no tests yet):
- `bench-core/src/effect.rs`: `SavingThrow.repeat_damage: Vec<Damage>` (serde default, refuses `[]`), `SavingThrow::repeat_group()` (ability + source_ability of direct `until_save` elements of on_failure; refuses none, mixed, missing source_ability, written dc), `check_repeat_damage` called from `check_repeat_dc_under` SavingThrow arm (also refuses a written `repeat_save`; runs in stat-block and spell loaders).
- `bench-core/src/encounter.rs`: `RepeatDamage {bearer, source, source_ability, ability, dc, damage}` and `EncounterState.repeat_damage` (skip if empty); literals patched in live.rs, engine.rs, tactics.rs, escape.rs test.

Left, in order:
1. Tests first (new `bench-core/src/engine/tests/repeat_damage.rs`, add `mod repeat_damage;` in engine.rs tests list near line 4137; helpers `repeater`, `held`, `repeat`, `saver_with`, `fx`, `scaled_effects`, `ember_bolt` live in engine.rs tests): one failed group deals once (two instances one group); passing save deals none and drops record; two groups deal in group order; down bearer and bearer downed by group 1 take nothing from later groups; repeat_saves off ignores; upcast `extra_dice` reaches repeat when die size matches else landing only (also landing-empty case); loader refusals; `repeat_damage` event per failed group; live player-dice treatment via `roll_dice(state, stream, source, ..)` and `player_dice.all_entered_since(source)`.
2. Engine: in `resolve_save` (engine.rs ~1097), on failure with `settings.repeat_saves` and non-empty `repeat_damage`, after on_failure effects resolve, call `save.repeat_group()` and push/replace a `RepeatDamage` keyed (bearer, source=actor, name, ability, dc=save.dc). In `grouped_repeat_saves` (~3160): collect failed groups in order, prune records of this bearer with no matching group, then for each failed group with `shared` Some find its record; skip unless bearer `end_state == EndState::Active`; roll each Damage via `roll_dice(state, stream, source,..)` + modifier, `adjust_damage`, `apply_damage(.., Some(source), marked, false, ..)`, push a `repeat_damage` event first. Do it before `state.rng = stream.state()`, after instances end. `add_dice` (~1662): for `SavingThrow` also grow `repeat_damage` entry (matching type else index 0) when `grow_dice` size matches; Some if either landing or repeat grew. Optionally scale repeat dice in cantrip `bind_effect` (~2063).
3. Planner `tactics.rs` `Effect::SavingThrow` arm (~1905): add avg repeat damage (after `adjusted`) x `weighted_rounds(h, p_repeat_fail * keep, false)` x `p_fail` where h = BUFF_HORIZON cut to `rounds_left(actor)`, keep = `concentration_keep(actor)` when the direct until_save has `concentration: true` else 1; 0 when `!state.settings.repeat_saves`. Bump `POLICY_VERSION` 17 to 18 (tactics.rs:23, its test ~4347, batch.rs test string "v17").
4. Bump Cargo.toml and Cargo.lock to 0.1.85; add `docs/adr/0032-repeat-save-damage.md`, an ADR 0012 amendment line, CHANGELOG entry, CONTEXT.md term "Repeat-save damage", and `v18` in `.agents/skills/homebrew-bench/references/batch-mode.md`. Do not regenerate baselines.
5. Run `nice -n 19 cargo test` (bench-core and bench), clippy, then the council audit (round 1), decision report, commit, push, PR against `wayfinder/spell-testing-master`, `wf-time.py close`, resolution into ticket (remove this section).

Read first: the 106 report, engine.rs ranges named above (small ranges only), effect.rs `repeat_group`.
