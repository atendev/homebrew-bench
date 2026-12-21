---
id: 151
title: Build Hit Point bands
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `hit_point_bands` effect, the `dies` effect, the refusal of a written `hp_gate`, the planner arm, the ADR 0005 bullet and the intake text, with the Power Word Kill, Solar's Slaying Bow and Nightmare entries. Follow 118's Resolution, ticket item 1.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale spell-baseline rows once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/hit-point-bands-auto-mode-3` (code at `80e82c7`). Master branch: `wayfinder/spell-testing-master`. Rounds used: 2 of 5.

**Done:** build, deslop, engine 0.1.88 and CHANGELOG, `cargo test` 1206 pass, `baseline status` 0 stale, `verify --sample 5` 15/15 (before `80e82c7`, which only tightens a load refusal). Seats: claude and gemini (gpt skipped, Copilot 17 credits).

**Council:**
- Round 1: claude APPROVE 8, gemini APPROVE 8. All fixed or declined.
- Round 2: claude APPROVE 8; gemini DISAPPROVE 7, blocking: `dies` under an area in a damaging save still loaded. Fixed in `80e82c7` (red test first).

**Declined (claude, minor):** refold applies a hand-applied Power Word Kill twice (accepted by 118); surfaced question has no ticket file (the master adds it); no positive test for a band directly as an area's effect (paths read correct).

**Left, in order:**
1. Round 3: both seats on `git show 80e82c7` (gemini re-checks its blocker, claude confirms).
2. Fill `AUDIT_LINE` and `DECLINED` in `assets/151-build-hit-point-bands-report.md`.
3. Timing close, Resolution, delete this section, commit, push, PR against `wayfinder/spell-testing-master`, link it.

**For the report:** Surfaced: "Strike plans prefer a band kill over a higher threat | grilling | none".

**Read first:** the report file; the round brief at `/home/aten/.t3/worktrees/homebrew-bench/t3-152346e6-ad1973ab43cbb96b/target/audit/brief.md`.
