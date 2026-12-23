---
id: 079
title: Delete or strengthen the shallow and duplicate tests
type: task
mode: AFK
status: closed
blocked_by: [072]
claimed: true
---

## Question

Some tests assert almost nothing, and some facts are asserted in six places. Make each test earn its place.

## Done when

- [ ] Each shallow test below asserts a real property, or is deleted. The report lists the choice for each.
- [ ] The fixture count and the party count are each asserted in one place.
- [ ] No rule is proved twice by simulation where a unit test already pins it.
- [ ] The test count change is explained. Everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "shallow" and "redundant" lists of the quality audit.
- Lines at 1177f6e (find by name; the tests moved):
  - Shallow, asserting only `is_ok()` or non-empty: `schema.rs:87, 94, 101`, `live.rs:3689`, `batch.rs:2105`, `tactics.rs:3423`.
  - Counts asserted in six places: `fixtures.rs:82`, `embedded.rs:65`, `party.rs:79`, `cli.rs:686`, `batch.rs:1828`, `calibration.rs:40`.
  - Haste proved again by statistics: `batch.rs:1964`, if ticket 006 left it. `engine.rs:7366-7475` already pins it.
- The CLI-side duplicates are ticket 073. The end-to-end lift duplicates went in tickets 006 and 025.
- Baseline: none.

## Resolution

Timing: wall 14m, active 12m, user 0s, wait 1m, blocked 0s | implement 5m, audit 8m (2 rounds) | tools 45 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 116k | cost $1.28 sonnet-5-5 + $0.01 haiku-5-5
