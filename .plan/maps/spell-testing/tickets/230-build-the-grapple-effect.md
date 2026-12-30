---
id: 230
title: Build the grapple effect
type: task
mode: AFK
blocked_by: [182]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T10:31:45Z
---

## Question

Build the `grapple` effect as 182 decided: the effect, the loader checks, the instance mark, landing and ending, the Escape step's Disadvantage, the planner, the `Grapples` feature, the ADR 0005 bullets and the skill's intake text. No fixture changes and no regen.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [182 Grapples landed by attacks](182-grapples-landed-by-attacks.md) (Answer; report: ../assets/182-grapples-landed-by-attacks-report.md).

## Handoff

Branch `t3/build-grapple-effect-2`, the commit holding this note. The build is done: the full `cargo test --workspace` passed after the round 1 fixes, `bench baseline verify --sample 40` matched 120 rows (before those fixes), deslop found nothing. The old note's engine half was never committed (a stray `cat` swallowed its script); it was recovered from that session's log.

Council: round 1 used. Seats: claude (claude-opus-5-6[1m]) 7 DISAPPROVE, gemini (gemini-4-neon) 8 APPROVE, gpt skipped (Copilot credits 17).

Ledger:
1. claude, blocking, fixed, not re-checked: batch `finish_turn` and `start_next_turn` never released grapples; both now do, with a test.
2. claude, minor, declined: a spell-cast grapple is marked by spell id but planned by ability id (ADR known limit; no shipped spell grapples).
3. claude, minor, fixed by ADR known limit: a 5 to 34 foot pull can end an Engaged hold.
4. claude, minor, fixed: resist.rs comment.
5. gemini, minor, fixed: second-hit test now checks damage and the free hold.

Left, in order: council round 2 with every seated seat (diff base `f2308914`; leave out literal-only `grapple: None` test edits); decision report `assets/230-build-the-grapple-effect-report.md`; resolve the ticket per `.plan/README.md` (leave map.md); delete this section; push; open no PR unless the repo does; return DONE. `scripts/slow-tests.sh` was not run: the 24 grapple tests take under 1 s together.

Read first: 182's Answer, `bench-core/src/engine/grapple.rs`.
