---
id: 132
title: "Cut the two slow per-feature epoch tests in row_fingerprint"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Two `row_fingerprint` tests from ticket 058 take 15.3 s and 8.2 s, so the edit-to-green loop misses its 40 s target (37.2 to 41.1 s). Make them cheap or cut them, without losing the coverage ticket 058 asks for.

## Done when

- [ ] The `bench-core` lib test binary runs in about 10 s again, and the edit-to-green probe is under 40 s.
- [ ] A test still shows that bumping one feature stales exactly the rows that use it.

## Notes

Source: ticket 081, `assets/timings.md` "081 Close out".

## Resolution
