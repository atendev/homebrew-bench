---
id: 037
title: Build flat save bonuses
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the flat save bonuses decided in [Flat save bonuses on concentration and repeat saves](023-flat-save-bonuses-on-concentration-and-repeat-saves.md), behind a new `settings.flat_save_bonuses`: flat bonuses on concentration, repeat and death saves, and die-versus-flat stacking.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Reads.** A concentration save or repeat save reads what a spell save reads: the stat block's `saving_throws` total or the ability modifier, plus every timed `add` on `saving_throws` that reaches the save's ability (`ability: None` or the matching ability), plus dice already rolled. Reuse `save_modifier`, the helper the spell save calls, so there is one rule for flat bonuses. Nothing new is stored. Timed flat bonuses stay `ModifierChange::Add` on `ModifierTarget::SavingThrows` in `active_modifiers`, and ADR 0005's vocabulary stays closed.
- **Stacking.** With the setting on, `modifiers_on` (`encounter.rs:414`) compares a die change only with other die changes, and a flat `add` only with other flat `add`s, so a "+1d4+1 to saves" written as an `add_dice: 1d4` and an `add: 1` both apply, and a recast keeps one of each. The split covers only `add` against `add_dice` and `subtract_dice` on `attack_rolls` and `saving_throws`. Every other change and target keeps the single comparison. With the setting off, the current rule stays. `add_dice` stays `NdM` only.
- **Gate.** Add the bool `flat_save_bonuses` to `EncounterSettings`, with the same serde pattern as `round_durations`. `bench start` and batch set it. Encounters saved before it leave it off and keep the dice-only reads and the old stacking, so `undo`, `replay` and refolds stay unchanged.
- **Death saves.** Under the same gate a death save also reads a flat `add` on `saving_throws{ability: None}`. Ability-specific bonuses never reach a death save. Update the comment at `engine.rs:2227`, which says flat bonuses stay off death saves. A permanent bonus to all saves folded into `saving_throws` still misses death saves, which the engine accepts. A homebrew one that should reach them is flagged at intake.
- **Policy.** Unchanged at v5. `concentration_keep` already prices concentration saves through `save_success`, which adds `mean_save_bonus`, so the engine now matches the policy.
- **Regenerate.** Regenerate the curve, the spell panel and the spell-lift baseline with `--threads 4` or lower and diff every cell. The forecast is that only engine version and fingerprint fields move (four save-targeting timed modifiers exist in `data/`: Bless, Bane, Haste and Slow, and none reaches a concentration, death or repeat save). If a cell moves, keep the regenerated baseline and name the cell and its cause in the resolution.
- **Tests.** The same seed with the setting off and on differs only on concentration, repeat and death saves that carry a flat bonus. Two modifiers from one spell, a die and a flat, both apply with the setting on and collapse to one with it off. The policy's concentration save chance matches the engine's with a flat bonus on.
- **Docs.** Update `CONTEXT.md` (Timed modifier) and ADR 0005, and add a line to the `spell-intake.md` reference on writing "+1d4+1" as two modifiers. Add a CHANGELOG entry and bump the engine version.
- Decision report: [../assets/023-flat-save-bonuses-report.md](../assets/023-flat-save-bonuses-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/flat-save-bonuses-auto-mode`, work at the `feat: flat save bonuses` commit (base `1dc3784`).

Done: setting, reads, death saves, stacking split, tests, docs (CONTEXT, ADR 0005, spell-intake, live-mode), CHANGELOG, engine 0.1.54. `cargo test`: 687 pass, 0 fail. Curve, panel and spell lift regenerated and diffed cell by cell: only `engine_version` moved. Policy stays v6.

Build choices for the report:
- New `lasting_save_modifier` (engine.rs) wraps `save_modifier` behind the gate for concentration and repeat saves.
- A death save's event carries `total` when a flat bonus applies.
- `apply_damage` became `pub(crate)` for the policy-versus-engine test.
- Stacking: only add-versus-die pairs stop competing (`stacks_beside`), so Advantage still loses to either.

Left, in order:
1. Council audit round 1 (0 rounds used; all three seats had quota). Diff: `git diff 1dc3784 -- bench bench-core/src docs .agents CONTEXT.md Cargo.toml`.
2. Decision report at `assets/037-build-flat-save-bonuses-report.md`.
3. `wf-time.py close`, Resolution here, `status: closed`, `claimed: false`, delete this section. Leave map.md alone.
4. Commit, push (no force, no PR), return DONE.

For the master: sibling batch tickets may also take engine 0.1.54.

Read first: this ticket, `assets/023-flat-save-bonuses-report.md`, the diff above.
