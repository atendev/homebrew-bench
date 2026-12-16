---
id: 036
title: Policy valuation cache and hot maps
type: task
mode: AFK
status: open
blocked_by: [035]
claimed: false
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

