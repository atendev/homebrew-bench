---
id: 125
title: "Hold the import direction with a source-scan test"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Remove the five upward imports (`encounter.rs` to `live` and `pre_cast`, `party.rs` to `batch`, `batch.rs` and `batch/fight.rs` to `live`), then add a test that lists the allowed module edges (rules, policy, sim, live) and fails on a new one.

## Done when

- [ ] The five upward imports are gone.
- [ ] The test fails on a new edge. `rules_vintage` belongs to rules, and `pre_cast.rs` using `engine::pre_cast` is allowed.
- [ ] No outcome change and no regen.

## Notes

Source: ticket 069 report.

## Resolution
