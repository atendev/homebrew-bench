---
id: 066
title: An engine query interface for the policy
type: task
mode: AFK
status: open
blocked_by: [062, 064]
claimed: false
---

## Question

The policy reaches into the engine through 16 `pub(crate)` items at about 29 sites, and the engine carries nine 3-line wrappers that exist only to export internals. Replace that with one deliberate, read-only query interface.

## Done when

- [ ] The policy imports engine items from the query module only. A grep proves it.
- [ ] The nine export wrappers (`engine.rs:3612-4175` at 1177f6e) and the forwarders to zone (`engine.rs:1415-1422`) are gone.
- [ ] The policy no longer calls `add_snapshot` or `new_combatant` on the encounter directly (`tactics.rs:866-868`), or the report says why one call must stay.
- [ ] Equality pass on all three tables. Tests pass.

## Notes

- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A12 (export wrappers), A8 (the policy's reach into the engine), the seam survey.
- The 16 items: `aura_reading`, `escape_modifier`, `escape_dc`, `reaction_refusal`, `per_day_group_left`, `opportunity_eligible`, `opportunity_attack_candidates`, `Within`, `disposition_with`, `automatic_save_failure`, `save_disposition`, `mean_attack_bonus`, `mean_save_bonus`, `walk_speed`, `can_act`, `STOPS_ACTING` (used at `tactics.rs:15, 336, 968, 2007-2072, 2192-2208`).
- Ticket 062 already moved the shared math. What is left here are reads of engine state.
- The interface is what a `bench-policy` crate would depend on, if ticket 069 says yes.
- Baseline: moves no numbers. No regen.

## Resolution

