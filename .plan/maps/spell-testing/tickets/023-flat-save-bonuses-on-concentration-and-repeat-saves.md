---
id: 023
title: Flat save bonuses on concentration and repeat saves
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Concentration and repeat saves add a die but no flat timed save modifier. Do spell saves read flat bonuses, and how are old saves gated?

Decide:

- Which flat bonuses count (a timed save bonus, a Bless-style die plus a flat number, proficiency) and where they are stored
- Whether concentration saves and repeat saves read them
- How saves recorded before the change are gated, so replays and the committed baselines stay valid

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: the map's old fog item, carried from the [archived map](../../../archive/homebrew-bench-map.md) (Flat save bonuses on concentration and repeat saves).
- [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md) governs the effect vocabulary; [Rounds per round for spell durations](015-rounds-per-round-for-spell-durations.md) shows how a behaviour change was gated behind a setting.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

Decided in auto mode. The full record is in the [decision report](../assets/023-flat-save-bonuses-report.md).

Behind a new setting, `settings.flat_save_bonuses`, every save the engine rolls reads the same bonuses. Concentration saves, repeat saves and death saves read flat timed save bonuses the way a spell save already does.

1. **Which bonuses count.** A concentration save or repeat save reads what a spell save reads. That is the stat block's `saving_throws` total (proficiency included) or the ability modifier, plus every timed `add` on `saving_throws` that reaches the save's ability (with `ability: None` or the matching ability), plus the dice already rolled. The build reuses `save_modifier`, the helper the spell save calls, so there is one rule for flat bonuses. Legacy modifiers make no difference here: they exist only in saves from before 0.1.6, which never have the setting on.
2. **Where they are stored.** Nothing new is stored. Timed flat bonuses stay `ModifierChange::Add` on `ModifierTarget::SavingThrows` in `active_modifiers`. Proficiency and any permanent flat bonus (a magic item, or a trait such as "+2 to saving throws") fold into the stat block's `saving_throws` totals at import. Auras stay agent judgment. ADR 0005's vocabulary stays closed.
3. **A die plus a flat number.** A homebrew "+1d4+1 to saves" is written as two timed modifiers from one spell, an `add_dice: 1d4` and an `add: 1`. Today `modifiers_on` (`encounter.rs:414`) keeps only the most potent of the modifiers that share `source_ability` and `target`, so the `add: 1` is dropped. The build changes this: with the setting on, the rule compares a die change only with other die changes, and a flat `add` only with other flat `add`s. Both parts apply, and a recast still keeps one of each. The split covers only `add` against `add_dice` and `subtract_dice` on `attack_rolls` and `saving_throws`, the targets that take dice. Every other change and target (`advantage`, `disadvantage`, `set`, `halve`, `double`, `none`, and `add` on any other target) keeps the current single comparison. With the setting off, the current rule stays as it is. `add_dice` stays `NdM` only.
4. **Gate.** Add the bool `flat_save_bonuses` to `EncounterSettings`, with the same serde pattern as `round_durations`. `bench start` and batch set it. Encounters saved before it leave it off and keep the dice-only reads and the old stacking, so `undo`, `replay` and refolds stay unchanged. The build regenerates the curve, the spell panel and the spell-lift baseline and diffs every cell. Each moved cell is named with its cause. A scan of all 457 JSON files under `data/` (SRD stat blocks, the effects file, party and fixtures) finds four save-targeting timed modifiers: Bless `add_dice`, Bane `subtract_dice`, Haste `advantage` and Slow `add: -2` on Dexterity saves. No file uses `until_save`. Slow's flat bonus never reaches a Constitution concentration save, a death save (only `ability: None` reaches those) or a repeat save (none exist in the data). Recast stacking only changes for a spell with both a die and a flat bonus on the same target, and no SRD spell has one. So the expected result is that only engine version and fingerprint fields move. That is a forecast, not a requirement. If a cell does move, the build keeps the regenerated baseline and names the cell and its cause in its resolution, as the round-durations build did.
5. **Death saves.** Death saves come under the same gate. A death save also reads a flat `add` on `saving_throws{ability: None}`. Under the rules, a death save is a saving throw tied to no ability score, so a bonus to all saving throws applies to it. The engine already rolls Bless's die on death saves on this reading (archived ticket "Dice-valued roll bonuses"), and leaving flat bonuses out was only a refold guard. Ability-specific bonuses never reach a death save. This settles the death-save fog item from the archived map, which this map never carried over. The comment at `engine.rs:2227`, which says flat bonuses stay off death saves (ticket 093), is updated. A permanent bonus to all saves folded into `saving_throws` (point 2) still misses death saves, because those totals are per ability. The engine accepts that gap: no SRD stat block or standard party member carries such a bonus. A homebrew one that should reach death saves is flagged at intake.
6. **Policy.** The policy is unchanged and stays at v5. `concentration_keep` (`tactics.rs:645`) prices each concentration save through `save_success` (`tactics.rs:1376`), which adds `mean_save_bonus`, the flat `add`s plus each die at its mean. The policy already counts flat bonuses on concentration saves, so the engine now matches the policy.
7. **Out of scope.** The repeat save's hard-coded DC 10, and the missing repeat save for a timed modifier with `until_save`, change mechanics and need their own gate. They become the grilling ticket "Repeat save DC and modifier repeat saves".

Surfaced:

- Build flat save bonuses (task, unblocked). It covers points 1, 3, 4 and 5 behind `settings.flat_save_bonuses`: flat bonuses on concentration, repeat and death saves, and die-versus-flat stacking in `modifiers_on`, with the current reads and stacking kept when the setting is off, plus updates to `CONTEXT.md` (Timed modifier) and ADR 0005, and a line in the spell-intake reference on writing "+1d4+1" as two modifiers. Tests: the same seed with the setting off and on differs only on concentration, repeat and death saves that carry a flat bonus; two modifiers from one spell, a die and a flat, both apply when the setting is on and collapse to one when it is off; the policy's concentration save chance matches the engine's with a flat bonus on.
- Repeat save DC and modifier repeat saves (grilling, unblocked).

Timing: wall 8m, active 6m, user 0s, wait 2m, blocked 0s | grill 2m, audit 5m (2 rounds) | tools 51 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 143k | cost $2.45 opus-5-5 + $0.01 haiku-5-5 + $0.13 sonnet-5-5
