---
id: 005
title: Clean build warnings, dead code and version-literal tests
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Make the build quiet so new warnings show, remove the dead bits the audit found, and stop two tests from pinning the policy version as a literal.

## Done when

- [ ] `nice -n 19 cargo build --release` and `nice -n 19 cargo test --no-run` print no warning except the unused `shape` parameter, which [Run each control once per generator run](008-run-each-control-once-per-generator-run.md) removes.
- [ ] No test pins a policy version literal: `batch.rs:1898` builds its expected text from `POLICY_VERSION`, and `tactics.rs:4377` is deleted.
- [ ] `AGENTS.md` says: never hand-edit stamps or fingerprints in `data/baseline/`; a stale table is fixed by a regen ticket.
- [ ] The test count drops by exactly one. Everything passes except the two known red tests.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench` (test tiers only).
- Sources: Q15, Q16 (interim rule), the fragile-tests lists of both audits.
- Files and changes:
  - `bench-core/Cargo.toml`: `thiserror` is unused. Remove it here, and from `[workspace.dependencies]` if nothing else uses it.
  - `engine.rs:4076-4080`: an orphaned doc comment. Delete it.
  - `tactics.rs:310-312`: the `zone_pass_chance` stub. Its comment wrongly says zones are unmodeled. Correct the comment only. Keep the function: spell-testing ticket 108 wires it.
  - `live.rs:246`: the comment says batch leaves `reaction_windows` off, but `batch.rs:850` sets it. Fix the comment.
  - `batch.rs:1898`: expects the text "tactics v18 (". Format it from `POLICY_VERSION`.
  - `tactics.rs:4377`: named "17", asserts 18. Delete it.
- Baseline: moves no numbers. No regen.
- Verify: the fast test tier. No equality pass needed, since no production logic changes.

## Resolution

Builds are warning-free. Removed `thiserror`, fixed two test-only warnings, built the `fights.rs` policy text from `POLICY_VERSION`, deleted `the_fingerprint_carries_policy_version_17`, corrected the `zone_pass_chance` comment, widened the AGENTS.md baseline rule. The `shape`, `engine.rs` and `live.rs` items were already gone. Lib tests 1148 to 1147. Council approved in round 1. Report: assets/005-clean-warnings-dead-code-and-version-literal-tests-report.md.

Timing: wall 7m, active 7m, user 0s, wait 23s, blocked 0s | implement 6m, audit 1m (1 round) | tools 27 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 82k | cost $0.65 sonnet-5-5 + $0.01 haiku-5-5
