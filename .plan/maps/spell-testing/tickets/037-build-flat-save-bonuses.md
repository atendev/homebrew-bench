---
id: 037
title: Build flat save bonuses
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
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

Built as decided, in engine 0.1.54. `settings.flat_save_bonuses` is set by `bench start` and batch and off for older saves. With it on, concentration and repeat saves add the same flat timed bonuses a spell save adds, a death save adds a flat bonus to all saves, and a flat `add` and a die on attack rolls or saving throws both apply. The policy stays v6. The regenerated curve, spell panel and spell lift differ only in `engine_version`, so no cell moved. `cargo test`: 687 pass. Council approved in round 1.

Decision report: [../assets/037-build-flat-save-bonuses-report.md](../assets/037-build-flat-save-bonuses-report.md).

Timing: wall 49m, active 49m, user 0s, wait 0s, blocked 0s | implement 43m, audit 5m (1 round) | tools 89 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 151k | cost $2.18 sonnet-5-5 + $0.01 haiku-5-5
