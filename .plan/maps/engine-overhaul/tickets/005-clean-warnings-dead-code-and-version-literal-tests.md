---
id: 005
title: Clean build warnings, dead code and version-literal tests
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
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

