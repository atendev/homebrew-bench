---
id: 105
title: "Multi-target heal and revive plans escape pick_best's heal rules"
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

The old `pick_best` matched `reason.starts_with("heals")` and `reason.starts_with("revives")`. A multi-target heal plan has a `fill_note` prefix on its reason, so it never matched and skipped the heal and revive rules. Ticket 059 keeps that exactly through `PlanKind::Fill` (`heal.rs`), so no number moved. Decide and fix: should Fill heal and revive plans follow the heal and revive rules?

## Done when

- [x] The fix lands, and the choice is recorded with the reason.
- [x] `RULES_EPOCH` is bumped in `bench-core/src/row_fingerprint.rs` (ADR 0033).
- [ ] Only the affected rows are regenerated through `scripts/regen.sh`. This needs the user's say-so before any regen, and never `--full` without it.
- [ ] The new numbers are explained in the report.
- [ ] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Structured engine events and plan kinds](059-structured-engine-events-and-plan-kinds.md). Report: `assets/059-structured-engine-events-and-plan-kinds-report.md`.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution

Yes, multi-target heal and revive plans follow the heal and revive rules. `PlanKind::Fill` is removed: `heal_plan` marks them `Heal` or `Revive` at any target cap.

Reason: ADR 0012's heal rule and ADR 0023's filling have no cap exception. The exemption was an accident of the old reason-string match. Its live effect was that a multi-target heal counted as an attack plan and barred a single-target heal of the same score, so a Mass Healing Word that reached one ally spent the higher slot over Healing Word.

`RULES_EPOCH` is 3 (2 was taken by ticket 112 and the committed tables carry it). No rules vintage step: only `batch/fight.rs` calls the policy, so live saves replay the same. No baseline was regenerated; the master runs one rebuild after merging this and ticket 103, which also covers the last two Done-when lines. Report: `assets/105-multi-target-heal-and-revive-plans-escape-pick-best-report.md`.

Timing: wall 49m, active 49m, user 0s, wait 0s, blocked 0s | setup 8m, implement 17m, audit 20m (4 rounds), fix 3m | tools 62 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 166k | cost $1.59 sonnet-5-6 + $0.02 haiku-5-5
