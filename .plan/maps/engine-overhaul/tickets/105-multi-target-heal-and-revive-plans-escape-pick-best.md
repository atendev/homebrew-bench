---
id: 105
title: "Multi-target heal and revive plans escape pick_best's heal rules"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

The old `pick_best` matched `reason.starts_with("heals")` and `reason.starts_with("revives")`. A multi-target heal plan has a `fill_note` prefix on its reason, so it never matched and skipped the heal and revive rules. Ticket 059 keeps that exactly through `PlanKind::Fill` (`heal.rs`), so no number moved. Decide and fix: should Fill heal and revive plans follow the heal and revive rules?

## Done when

- [ ] The fix lands, and the choice is recorded with the reason.
- [ ] `RULES_EPOCH` is bumped in `bench-core/src/row_fingerprint.rs` (ADR 0033).
- [ ] Only the affected rows are regenerated through `scripts/regen.sh`. This needs the user's say-so before any regen, and never `--full` without it.
- [ ] The new numbers are explained in the report.
- [ ] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Structured engine events and plan kinds](059-structured-engine-events-and-plan-kinds.md). Report: `assets/059-structured-engine-events-and-plan-kinds-report.md`.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution
