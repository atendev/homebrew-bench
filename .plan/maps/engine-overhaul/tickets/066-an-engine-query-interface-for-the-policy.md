---
id: 066
title: An engine query interface for the policy
type: task
mode: AFK
status: closed
blocked_by: [062, 064]
claimed: true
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

The policy imports engine items from `engine::query` only (`use crate::engine::query::{...}` in `tactics.rs`; grep of `tactics.rs` and `tactics/*.rs` outside tests finds no other `engine` path). `query.rs` re-exports what the engine also uses and defines the policy-only reads (`mean_attack_bonus`, `mean_save_bonus`, `per_day_group_left`, `reaction_refusal`, `opportunity_eligible`) and `state_with_summon`, so the policy no longer calls `add_snapshot` or `new_combatant`. The `movable_zones` and `repick_zone` forwarders in `engine/cast.rs` are gone; the engine re-exports the zone functions under those names (one-word `pub(super)` to `pub(crate)` edit in `zone.rs`). The other export wrappers had already become real functions. The three tables are byte-identical (curve, lift, panel at `--fights 1`), tests pass, no RULES_EPOCH bump, no regen. Council round 1: claude 8, gemini 9 APPROVE, 1 minor declined. Report: `assets/066-an-engine-query-interface-for-the-policy-report.md`.

Timing: wall 18m, active 17m, user 0s, wait 1m, blocked 0s | setup 12m, audit 5m (1 round) | tools 45 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 125k | cost $1.35 sonnet-5-5 + $0.01 haiku-5-5
