---
id: 099
title: Build seal planning and the enclosure entries
type: task
mode: AFK
status: open
blocked_by: [098]
claimed: false
---

## Question

Build the batch seal valuation from 082 (threat removal at factor 1.0 over the buff horizon, times the chance concentration holds; the legality predicate in the policy; no self-sealing; policy version bump) and the Resilient Sphere (Dex save, `on_failure` seal, `size_max: large`), Forcecage (Area cube 10, seal, `size_max: large`, no save) and Wall of Force (Area sphere radius 10, seal, no save) entries. Area seals catch only opponents that pass seal-reach. Note in the entries that the area pick catches only a size-class count.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Follow-up: 082 notes Banishment and Maze (078) can use a seal in place of Incapacitated. If 078 lands first, add a follow-up to switch the two entries.

**Note for 099** (from 119). Three planner points affect every seal entry, so they belong there:

- `breaks_own_concentration` (`bench-core/src/tactics/threat.rs:132`) sees only modifiers, and conditions on opponents. A caster holding a bare seal would freely cast another concentration spell and release the foe. It must see seals.
- `concentration_keep` (`threat.rs:83`) counts damage from every able opponent. It must leave out the creature the plan is about to seal, or a seal on a solo boss is undervalued.
- `effect_value` sums a cast's effects (`bench-core/src/tactics/value.rs:58`), so a seal plus Incapacitated would count the same threat twice. Take the larger per target.

## Resolution

<Filled in at close: the decision and the reason for it.>
