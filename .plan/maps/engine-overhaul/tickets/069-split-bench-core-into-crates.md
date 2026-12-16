---
id: 069
title: Split bench-core into crates?
type: grilling
mode: HITL
status: open
blocked_by: [027]
claimed: false
---

## Question

Should `bench-core` (about 40k lines in one crate) be split into `bench-rules`, `bench-policy`, `bench-sim` and `bench-live`, with the data in the binary?

Facts to weigh:
- At the audit, bench-core took 24.9 s to build in release (8.6 s front end, 16.3 s code generation), and its test unit took 20.9 s. Any edit rebuilt all of it.
- [Measure phase 1](027-measure-phase-1.md) has the numbers after phase 1. If the incremental cache is on, a build after an edit is already about 4 to 6 s, and a split buys little time.
- What a split still buys: a policy edit does not rebuild the rules, and each crate's tests can only reach its public interface.
- Cost: two large tickets ([Crate split: rules and policy](070-crate-split-rules-and-policy.md), [Crate split: sim and live](071-crate-split-sim-and-live.md)) and quiet windows against the `spell-testing` map.
- The preparing moves (tickets 063 to 066) land either way, because they remove import cycles.

Recommended: decide on the measured numbers. If [Incremental compile cache](002-incremental-compile-cache.md) said no, the split is the main compile-time lever left and is worth doing. If it said yes, the split is a structure choice, not a speed one.

## Done when

- [ ] Yes or no is recorded, with the numbers from `assets/timings.md` that decided it.
- [ ] On no: tickets 070 and 071 are closed as out of scope, with a line in the map.
- [ ] On yes: the crate list and what each holds are confirmed or corrected.

## Notes

- Skills: `grilling`, `codebase-design`.
- Sources: A8 ("worth exploring; pay-off depends on the compile numbers"), the quality audit's build timings.

## Resolution

