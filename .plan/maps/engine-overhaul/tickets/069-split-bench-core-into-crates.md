---
id: 069
title: Split bench-core into crates?
type: grilling
mode: HITL
status: closed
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

- [x] Yes or no is recorded, with the numbers from `assets/timings.md` that decided it.
- [x] On no: tickets 070 and 071 are closed as out of scope, with a line in the map.
- [ ] On yes: the crate list and what each holds are confirmed or corrected. (Does not apply: the answer is no.)

## Notes

- Skills: `grilling`, `codebase-design`.
- Sources: A8 ("worth exploring; pay-off depends on the compile numbers"), the quality audit's build timings.

## Resolution

**No.** `bench-core` stays one crate. Numbers: `assets/timings.md`, section "069 Edit builds by kind of edit, and thin-local LTO".

Why:
- **Speed: a cheaper lever exists.** Phase 1's 3.9 s (fast) and 9 s (test) came from a probe that generates no code. Edits to a function body take 8.1 s (policy) and 4.5 s (engine) on `fast`, and 22 s and 36 to 39 s on the test build. So the cost is real, but much of it is rustc's LTO between the crate's own codegen units. `lto = "off"` cuts the test build to 11 to 12 s (policy) and 13 to 14 s (engine), with the lib test run unchanged at 9.6 s. That is one profile line against two large tickets. The full `cargo test` run was not timed with it, so the first surfaced ticket has to confirm it.
- **A split helps only some edits.** Since December 1, 168 non-merge commits touched the rules modules and 127 touched the policy (command in the report). A rules edit rebuilds every crate above it. A policy edit would skip the rules (12.2k of 28.1k lines outside test files) and still rebuild policy, sim and the binary. No split was built, so this is reasoning, not a measurement.
- **Structure: the pre-moves hold most of it.** The policy reads the engine through `engine::query`, apart from `pre_cast.rs`, which also uses `engine::pre_cast`. Five upward imports are left (`encounter.rs` to `live` and `pre_cast`, `party.rs` to `batch`, `batch.rs` and `batch/fight.rs` to `live`). A source-scan test can hold the direction at a small cost. A split would also turn crossing `pub(crate)` items public and move the engine tests that use the policy.
- **Runtime risk, unmeasured.** Small cross-crate calls can lose inlining. The `fast` binary with `lto = "off"` runs 17 to 28% slower, which shows the engine is sensitive to it.

For the master:
- Close [Crate split: rules and policy](070-crate-split-rules-and-policy.md) and [Crate split: sim and live](071-crate-split-sim-and-live.md) as out of scope. Out of scope line: "Splitting `bench-core` into crates. `lto = "off"` on the test build looks like the cheaper compile lever (its ticket confirms it on the full test run), and the import direction can be held by a test. Decided no in ticket 069."
- [Per-feature rules epochs](058-per-feature-rules-epochs.md) does not change.
- [Close out](081-close-out-measure-again-and-reconcile-the-docs.md) counts 071 as closed by its own notes. Add the two surfaced tickets to its `blocked_by`, and have it time a function-body edit beside 027's probe.
- No other ticket names 070 or 071 as a blocker.

Reopen when either holds:
- A second consumer needs the rules without the policy or the simulator.
- After the LTO ticket closes, the `tactics/value.rs` body edit still takes over 20 s on the test build, same machine, lock held.

Surfaced:
1. **Turn off thin-local LTO for dev and test builds** (task, AFK, unblocked). Set `lto = "off"` in `[profile.dev]`, which `test` inherits. Leave `fast` and `release` alone. Measure the full `cargo test` wall time before and after, the two body edits, and a clean test build. Keep it only if the full run is not slower by more than the edit build saves. Correct the build times in `AGENTS.md`.
2. **Hold the import direction with a source-scan test** (task, AFK, unblocked). Remove the five upward imports, then add a test that lists the allowed module edges (rules, policy, sim, live) and fails on a new one. `rules_vintage` belongs to rules. `pre_cast.rs` using `engine::pre_cast` is an allowed edge. No outcome change, no regen.

Timing: wall 40m, active 40m, user 0s, wait 47s, blocked 0s | grill 34m, implement 35s, audit 5m (2 rounds) | tools 47 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 184k | cost $2.56 opus-5-6 + $0.01 haiku-5-5 + $0.10 sonnet-5-5
