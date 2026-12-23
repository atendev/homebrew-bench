---
id: 124
title: "Turn off thin-local LTO for dev and test builds"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Set `lto = "off"` in `[profile.dev]`, which `test` inherits. Leave `fast` and `release` alone.

## Done when

- [ ] Full `cargo test` wall time, the two function-body edits (policy and engine) and a clean test build are measured before and after, in `assets/timings.md`.
- [ ] The change is kept only if the full run is not slower by more than the edit build saves.
- [ ] The build times in `AGENTS.md` are corrected.

## Notes

Source: ticket 069 report.

## Resolution
