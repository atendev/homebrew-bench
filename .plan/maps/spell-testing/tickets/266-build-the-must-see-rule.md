---
id: 266
title: Build the must-see rule
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-31T03:52:31Z
---

## Question

Build the `must_see` rule as 258 decided, with the tests it lists. No shipped entry changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md), "Tickets to add" item 1 (report: ../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md).
- No regen.

## Answer

**Built.** A spell entry or stat block ability can say `must_see: target`, `point` or `nothing`, and a teleport can say `needs_sight`, as [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md) decided. No shipped entry has either key, and no table moved.

- **Check.** One rule in `bench-core/src/engine/sight.rs`, run for actions, casts, repeats and legendary actions before anything is spent, and by the batch planner. A teleport riding on something else is skipped with a `no_effect` event.
- **Version.** New `SightTargeting` rules vintage; no epoch. Older saves replay as before.
- **Loaders.** `needs_sight` beside `must_see: "point"` is refused. A `--spell` file saying "you can see" or "you see" must state the need; "see or hear" is left out.
- **Shown.** The cast card prints a `Sight:` line. There is no command that lists a creature's actions with their needs, so "the live action list shows the need" is met only as far as `bench state` shows an ability's own `must_see`.
- **Left for ticket 2.** Multiattack steps and reactions don't read sight yet. Pre-casts are not checked, since they skip the action path.
- **Proof.** Workspace tests pass; `bench baseline verify --sample 40 --threads 4` reproduced 120 of 120 rows.
- **Excluded.** A `sight` feature epoch (258 ruled it out), and checking inside `cast_spell`, which would have covered Multiattack steps a ticket early.

Report: [266 report](../assets/266-build-the-must-see-rule-report.md).
