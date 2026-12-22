---
id: 113
title: "Policy: rounds_left recurses without a nesting guard"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`rounds_left` (`bench-core/src/tactics/value.rs`, around lines 169 and 183) recurses without a nesting guard when a combatant's own `actions` hold a save with `repeat_damage` or `save_count`. It overflows the `threat_nesting` cell (`threat.rs:18`). The part 2 policy tests avoid it by putting such saves in `bonus_actions`. Reproduce it through `tactics::choose`, then add the guard or fix the recursion.

## Done when

- [ ] A test through `tactics::choose` reproduces the overflow with the save in `actions`, and passes after the fix.
- [ ] The fix is recorded with the reason, and the policy tests that moved saves to `bonus_actions` to dodge it are put back where they belong.
- [ ] If fight outcomes move, `RULES_EPOCH` is bumped in `bench-core/src/row_fingerprint.rs` (ADR 0033) and only the affected rows are regenerated through `scripts/regen.sh` with the user's say-so, never `--full` without it.
- [ ] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Policy tests go through choose, part 2](111-policy-tests-go-through-choose-part-2.md). Report: `assets/111-policy-tests-go-through-choose-part-2-report.md`.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution
