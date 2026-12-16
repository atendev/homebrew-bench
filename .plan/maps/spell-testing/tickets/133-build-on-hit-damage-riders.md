---
id: 133
title: Build on-hit damage riders
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build 125's builds B1 to B3 vocabulary: the `extra_damage` timed-modifier rider (`from: source` marks and `from: bearer`), crit doubling, `extra_dice` reaching the rider's dice, the `weapon` and `melee_weapon` attack filters, the Hex and Hunter's Mark entries, mark-before-Action, the recast rule, and batch valuation of a mark. Follow 125's Resolution for the shape, order, tests, ADR and policy bump.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [125 On-hit damage riders: Hex, Hunter's Mark and Divine Smite](125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md) (report: ../assets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite-report.md) (build B1).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-on-hit-damage-riders`, SHA after this commit (see `git log -1`). Handoff 1 of this ticket. Audit rounds used: 0 (no council yet). Read the 125 Resolution and its research assets first, in small ranges.

**Done (2 commits)**
- `effect.rs`: `AttackFilter::{Weapon, MeleeWeapon}` with `matches_roll(attack, by_spell, engaged)`; `ModifierTarget::ExtraDamage {dice, type, from: RiderFrom(source|bearer), attack}`; `check_die_target` refuses any change but `none`; `holds_for_ally` true for `from: bearer`; `pre_cast.rs` `harmful` marks `from: source` as harmful.
- `encounter.rs`: transient `by_spell` flag on `EncounterState`; `engine.rs` sets it in `cast_spell` and clears it in `resolve_action`.
- `engine.rs`: `hit_riders` rolls marks then bearer riders inside the `Effect::Attack` hit arm, crit-doubled, `adjust_damage` per type, "rider" events. `add_dice` grows a rider's dice (extra_dice). `spell.rs` test `sizes` reads rider dice.
- Tests in `bench-core/src/engine/tests/riders.rs` (13 pass).
- `data/spells/effects.json`: `hex` and `hunters-mark` entries (bonus_action, concentration, 1d6 mark; Hex adds Disadvantage on Strength checks). Absence test in `spell.rs` now lists only the other five.

**Left, in order**
1. Test that a spell attack through `cast_spell` (Fire Bolt) never matches `weapon` and Hex entry cast end to end.
2. `tactics.rs` batch valuation of a mark: rider average (crit-weighted, after resistance) x caster's expected hits per round on the Action plan's target x min(horizon, rounds target survives) x concentration keep; slot cost via `resource_cost`.
3. Mark-before-Action: a Bonus plan that casts a mark runs before the Action (`take_turn`, batch.rs ~950).
4. Recast rule: `breaks_own_concentration` (tactics.rs ~801) lets the planner recast when every instance it holds sits on a creature at 0 HP or gone. General for all concentration spells.
5. `POLICY_VERSION` 16 -> 17 (tactics.rs:23, pinned test ~4204); engine 0.1.83 -> 0.1.84 (Cargo.toml, CHANGELOG); amend ADR 0012.
6. ADR 0031 "On-hit damage riders"; CONTEXT terms "damage rider" and "mark".
7. Regen once at the end: curve, panel, spell baseline (`--threads 4`, `nice -n 19`). Three `spell_baseline` tests fail until then.
8. Council audit, decision report to `assets/133-build-on-hit-damage-riders-report.md`, Timing close, resolution, PR if used.

**Split hint if a second handoff comes:** items 2-4 and 5 (batch valuation) as one build, items 6-7 (docs, regen) as another.
