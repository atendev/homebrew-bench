---
id: 113
title: "Policy: rounds_left recurses without a nesting guard"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

`rounds_left` (`bench-core/src/tactics/value.rs`, around lines 169 and 183) recurses without a nesting guard when a combatant's own `actions` hold a save with `repeat_damage` or `save_count`. It overflows the `threat_nesting` cell (`threat.rs:18`). The part 2 policy tests avoid it by putting such saves in `bonus_actions`. Reproduce it through `tactics::choose`, then add the guard or fix the recursion.

## Done when

- [x] A test through `tactics::choose` reproduces the overflow with the save in `actions`, and passes after the fix.
- [x] The fix is recorded with the reason.
- [ ] The policy tests that moved saves to `bonus_actions` to dodge it are put back where they belong. NOT DONE, left for the master and user: the test helpers (debuffs.rs `caster_plan`, the buff helpers in haste_and_marks.rs and concentration_and_saves.rs) pick in `Section::Bonus` beside the fixtures' baseline `zap` and `scorch` actions; moving them to `actions` failed 13 of 18 debuffs tests, so a literal restore needs a fixture redesign. The new test covers the saves-in-`actions` case.
- [x] If fight outcomes move, `RULES_EPOCH` is bumped in `bench-core/src/row_fingerprint.rs` (ADR 0033) and only the affected rows are regenerated through `scripts/regen.sh` with the user's say-so, never `--full` without it.
- [x] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Policy tests go through choose, part 2](111-policy-tests-go-through-choose-part-2.md). Report: `assets/111-policy-tests-go-through-choose-part-2-report.md`.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution

`rounds_left` now returns `BUFF_HORIZON` once `threat_nesting` reaches `MAX_THREAT_NESTING`, the limit `nested` and the `target_threat` sites already use. The loop was `rounds_left` -> `damage_threat` -> `threat_parts_fresh` (u8 increment, no cap) -> save value -> `rounds_left`. New test `a_repeat_save_in_the_actions_does_not_recurse_past_the_nesting_limit` (debuffs.rs) failed with an overflow and passes. 435 sampled baseline rows did not move, so no `RULES_EPOCH` bump and no regen; `bench baseline status` shows 0 stale. Not done: moving the test helpers back from `bonus_actions` (second checklist item); see the report. Report: `assets/113-rounds-left-recurses-without-a-nesting-guard-report.md`.

Timing: wall 14m, active 14m, user 0s, wait 1s, blocked 0s | implement 7m, audit 6m (4 rounds) | tools 68 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 120k | cost $1.67 sonnet-5-5 + $0.02 haiku-5-5
