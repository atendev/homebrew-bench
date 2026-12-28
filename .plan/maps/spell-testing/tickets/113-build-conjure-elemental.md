---
id: 113
title: Build Conjure Elemental
type: task
mode: AFK
blocked_by: [111, 086]
---

## Question

Build the hold planner value and the Conjure Elemental entry from 096. Entry: a static placed zone, Cube 20 (size class 3), `on: [enter, start_turn]`, `spares: chosen`, `hold: 1`, Dex save, `no_damage_on_success`, `on_failure`: 8d8 Thunder and Restrained with duration `until_save {ability: dex, concentration: true}` (SRD repeats this save at the start of the target's turn, which the engine cannot do yet; see below). One variant per entry: earth (Thunder), the type the fewest 2024 SRD monsters resist (6 of 341); the other elements are agent clauses. The 4d8 on a failed repeat save is the pattern 106 (Weird) asks about: use `repeat_damage`, which exists. Planner: a `hold: N` zone is valued per round on at most N opponents, the best N of the pick, like `pick: N`; bump the policy version if it moves. Upcast: entry-level `extra_dice` +1d8 on both the 8d8 and the 4d8 repeat; check that `extra_dice` reaches the repeat damage and extend it if not. Hand checks: the hold blocks a second Restrained, reopens after a successful repeat save, and a creature that breaks free is not saved again by the zone that turn.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [096 Conjure spells as zones](096-conjure-spells-as-zones.md) (decision and build list in its Resolution) (report: ../assets/096-conjure-spells-as-zones-report.md, Surfaced).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## After the engine overhaul

- SRD: the Restrained target repeats the save at the **start** of its turn. `Duration::UntilSave` (`effect.rs`) has `turn_end` and `on_damage` only. Decide between a new start-of-turn moment (with a `RulesVintage` step) and accepting end of turn.
- `hold` exists in the engine but not in the planner.
- `repeat_damage` exists, so the agent-clause fallback is moot.
- The `spares` gap in [112](112-build-conjure-animals-and-celestial.md) applies: `zone_plan` (`tactics/zone.rs`) counts allies in a placed zone's roster as harm even under `spares: chosen`.

## Resolution

<Filled in at close: the decision and the reason for it.>
