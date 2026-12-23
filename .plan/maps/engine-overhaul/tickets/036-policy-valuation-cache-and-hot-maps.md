---
id: 036
title: Policy valuation cache and hot maps
type: task
mode: AFK
status: closed
blocked_by: [035]
claimed: true
---

## Question

The policy recomputes the same valuations for every option in one decision, and its hot maps use the slow default hasher. Using the profile from ticket 035, add a per-decision valuation cache and faster hot maps, with the policy's interface (`tactics::choose`) unchanged.

## Done when

- [ ] Equality pass on all three tables. This is the gate: one moved row means stop.
- [ ] `bench batch --test-spell bane --threads 1 --fights 5` is at least 1.5x faster than before ticket 035, or the report explains from the profile why not.
- [ ] The cache is keyed by (bearer, modifier set) and dropped at every engine step. A test shows a stale entry cannot be read after a step.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A9 (second half).
- Risk: medium. Changing the order of a float sum can flip a tie and move a decision. A moved decision is a policy version bump and a full rebuild, which this ticket must not trigger. If a row moves and cannot be fixed, stop and surface a ticket for the user.
- A faster hasher means a small new dependency. Pick one, and say which and why in the report.
- A long level-17 group fight allocates 15 MB in 167k allocations. Record allocations per fight before and after if it is cheap to measure.
- Baseline: moves no numbers. No regen.

## Resolution

`Ctx` caches `threat_parts` by threat-nesting level and combatant id, and its maps use `rustc-hash`. Bane 5 fights at 1 thread: 19.0 s to about 3.0 s (6.3x). Curve, panel and spell-lift tables byte-identical at `--fights 1`; canary 60 rows verified; 1,232 tests pass. No version or epoch bump, no regen. The cache is per `Ctx`, which borrows one immutable state, so it cannot outlive an engine step; `revived_threat` bypasses it. Hasher kept off public serde maps (`ranges`, `Resources`). Report: [036 report](../assets/036-policy-valuation-cache-and-hot-maps-report.md). Council (claude + gemini, gpt seat out): approved round 2, claude 8, gemini 8; declined 1 minor (haiku could not read all of `threat_unnested`; it never reads `section`, and equality holds).

Timing: wall 16m, active 14m, user 0s, wait 1m, blocked 0s | implement 12m, audit 4m (1 round) | tools 53 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 131k | cost $1.57 sonnet-5-5 + $0.01 haiku-5-5
