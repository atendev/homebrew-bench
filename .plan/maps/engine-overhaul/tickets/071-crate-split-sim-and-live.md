---
id: 071
title: "Crate split: sim and live"
type: task
mode: AFK
status: closed
blocked_by: [070]
claimed: false
---

## Question

Only if [Split bench-core into crates?](069-split-bench-core-into-crates.md) said yes. Otherwise close this ticket as out of scope with a line in the map.

Cut the remaining two crates: `bench-sim` and `bench-live`. Then `bench-core` is a thin re-export, or gone.

## Done when

- [ ] `bench-sim` holds the batch fight loop, the baseline curve, the spell panel, spell lift and the reports. `bench-live` holds live mode, the store, the digest and the cast card. Neither depends on the other.
- [ ] `bench-core` is a re-export crate or is removed, and the choice is in the report with its reason.
- [ ] Build times after an edit in each crate are recorded in `assets/timings.md`, beside the single-crate numbers.
- [ ] Equality pass on all three tables. All tests pass. Every journey in the verification skill passes.

## Notes

- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A8.
- `pre_cast.rs`'s tests (233-456 at 1177f6e) use both batch and live. They belong in the binary crate's tests or a small integration test.
- Update `AGENTS.md`, `CONTEXT.md` (if it names crates) and the verification skill's doctor, which lists the source folders it checks the binary against.
- The install tests (`bench/tests/install.rs`) and the release packaging must still pass.
- Baseline: moves no numbers. No regen.

## Resolution

Closed as out of scope: [Split bench-core into crates?](069-split-bench-core-into-crates.md) decided no.
