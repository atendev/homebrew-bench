---
id: 121
title: "A corrupt fixture file panics instead of returning an error"
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

`bench-core/src/baseline.rs` (around line 225) calls `expect("embedded fixtures parse")`, so a corrupt fixture file panics. Return an error instead. `current_curve` in the same file has the same `expect`; check it too.

## Notes

Source: ticket 080 report.

## Resolution

Both `expect` calls on the embedded fixtures in `baseline.rs` now return a `BatchError`. `embedded_fixture_set_hash` and `current_curve` cache a `Result` and clone the error out. The error runs up through `fingerprints_for`, `spell_panel::journal_digest`, `batch::run` and `reference_cmd`. `compare` reads the curve from a new `RunReading.now` field. A test (`a_corrupt_fixture_file_is_an_error`) shows a broken fixture file is an error. `embedded_spells` still has its own `expect`; a new ticket covers it. Report: [report](../assets/121-a-corrupt-fixture-file-panics-instead-of-returning-an-error-report.md).

Timing: wall 5m, active 4m, user 0s, wait 35s, blocked 0s | implement 1m, audit 3m (1 round) | tools 25 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 99k | cost $0.81 sonnet-5-5 + $0.01 haiku-5-5
