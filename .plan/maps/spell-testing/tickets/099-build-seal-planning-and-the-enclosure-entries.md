---
id: 099
title: Build seal planning and the enclosure entries
type: task
mode: AFK
blocked_by: [098]
---

## Question

Build the batch seal valuation from 082 (threat removal at factor 1.0 over the buff horizon, times the chance concentration holds; the legality predicate in the policy; no self-sealing; a seal feature in `row_fingerprint/features.rs`, no `POLICY_VERSION` bump) and the Resilient Sphere (Dex save, `on_failure` seal, `size_max: large`), Forcecage (Area cube 10, seal, `size_max: large`, no save) and Wall of Force (Area sphere radius 10, seal, no save) entries. Area seals catch only opponents that pass seal-reach. Note in the entries that the area pick catches only a size-class count.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Follow-up: 082 notes Banishment and Maze (078) can use a seal in place of Incapacitated. That follow-up is ticket 164.

**Note for 099** (from 119). Three planner points affect every seal entry, so they belong there:

- `breaks_own_concentration` (`bench-core/src/tactics/threat.rs`) sees only modifiers, and conditions on opponents. A caster holding a bare seal would freely cast another concentration spell and release the foe. It must see seals.
- `concentration_keep` (`threat.rs`) counts damage from every able opponent. It must leave out the creature the plan is about to seal, or a seal on a solo boss is undervalued.
- `effect_value` sums a cast's effects (`bench-core/src/tactics/value.rs`), so a seal plus Incapacitated would count the same threat twice. Take the larger per target.

## After the engine overhaul

All three planner points still hold: `breaks_own_concentration` and `concentration_keep` (`tactics/threat.rs`) do not see seals, and `effect_value` (`tactics/value.rs`) sums. Do not bump `POLICY_VERSION` (ADR 0036); add a seal feature. The planner reads seals through `engine::query`, because `tests/import_direction.rs` limits what it may import.

## Resolution

<Filled in at close: the decision and the reason for it.>
