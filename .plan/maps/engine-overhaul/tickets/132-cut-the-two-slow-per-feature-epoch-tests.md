---
id: 132
title: "Cut the two slow per-feature epoch tests in row_fingerprint"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Two `row_fingerprint` tests from ticket 058 take 15.3 s and 8.2 s, so the edit-to-green loop misses its 40 s target (37.2 to 41.1 s). Make them cheap or cut them, without losing the coverage ticket 058 asks for.

## Done when

- [x] The `bench-core` lib test binary runs in about 10 s again, and the edit-to-green probe is under 40 s.
- [x] A test still shows that bumping one feature stales exactly the rows that use it.

## Notes

Source: ticket 081, `assets/timings.md` "081 Close out".

## Resolution

Done. The two tests now read each row's feature list from one pass with every feature at epoch 1, and keep one real bump (`zones`) to tie the list to a changed fingerprint. They take 2.5 s and 1.3 s (16.6 s and 8.8 s before). The lib binary runs in 11.0 to 12.0 s at load 4 to 6 (19.1 to 19.7 s before) and the edit-to-green probe in 31.2 to 33.5 s. Test-only change: no epoch, baseline or version moves. No test is over 10 s.

Audit: APPROVE in round 1. Decisions are in the [report](../assets/132-cut-the-two-slow-per-feature-epoch-tests-report.md).

Timing: wall 34m, active 33m, user 0s, wait 52s, blocked 0s | implement 32m, audit 2m (1 round) | tools 48 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 151k | cost $1.08 sonnet-5-6 + $0.01 haiku-5-5
