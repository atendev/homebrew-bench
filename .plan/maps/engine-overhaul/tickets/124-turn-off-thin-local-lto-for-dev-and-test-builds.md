---
id: 124
title: "Turn off thin-local LTO for dev and test builds"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Set `lto = "off"` in `[profile.dev]`, which `test` inherits. Leave `fast` and `release` alone.

## Done when

- [x] Full `cargo test` wall time, the two function-body edits (policy and engine) and a clean test build are measured before and after, in `assets/timings.md`.
- [x] The change is kept only if the full run is not slower by more than the edit build saves.
- [x] The build times in `AGENTS.md` are corrected.

## Notes

Source: ticket 069 report.

## Resolution

`lto = "off"` is kept in `[profile.dev]`, which `test` inherits. `fast` and `release` are unchanged. Wall medians: full `cargo test` 17.5 to 19.4 s (+1.9 s), policy body edit build 32.0 to 14.8 s, engine body edit build 37.2 to 14.2 s, clean test build 109.3 to 81.2 s. All 1,276 tests pass. Ticket 069's reopen trigger (policy body edit over 20 s) does not fire. Numbers: `../assets/timings.md` section 124. Report: `../assets/124-turn-off-thin-local-lto-for-dev-and-test-builds-report.md`. Council APPROVE in round 2.

Timing: wall 25m, active 23m, user 0s, wait 1m, blocked 0s | implement 20m, audit 3m (2 rounds), fix 1m | tools 38 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 125k | cost $0.92 sonnet-5-6 + $0.01 haiku-5-5
