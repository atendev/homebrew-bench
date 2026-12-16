---
id: 113
title: Build Conjure Elemental
type: task
mode: AFK
status: open
blocked_by: [111, 086, 141]
claimed: false
---

## Question

Build the hold planner value and the Conjure Elemental entry from 096. Entry: a static placed zone, Cube 20 (size class 3), `on: [enter, start_turn]`, `spares: chosen`, `hold: 1`, Dex save, `no_damage_on_success`, `on_failure`: 8d8 Thunder and Restrained with duration `until_save {ability: dex, concentration: true}`. One variant per entry: earth (Thunder), the type the fewest 2024 SRD monsters resist (6 of 341); the other elements are agent clauses. The 4d8 on a failed repeat save is the pattern 106 (Weird) asks about: use what 106 adds; if 106 rejects the vocabulary, the 4d8 becomes an agent clause, not a second zone. Planner: a `hold: N` zone is valued per round on at most N opponents, the best N of the pick, like `pick: N`; bump the policy version if it moves. Upcast: entry-level `extra_dice` +1d8 on both the 8d8 and the 4d8 repeat; check that `extra_dice` reaches the repeat damage and extend it if not. Hand checks: the hold blocks a second Restrained, reopens after a successful repeat save, and a creature that breaks free is not saved again by the zone that turn.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [096 Conjure spells as zones](096-conjure-spells-as-zones.md) (decision and build list in its Resolution) (report: ../assets/096-conjure-spells-as-zones-report.md, Surfaced).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>
