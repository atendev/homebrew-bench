---
id: 119
title: "Redesign the policy-test fixtures so effect helpers pick in Section::Action"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

The policy-test helpers in the `debuffs.rs`, `haste_and_marks.rs` and `concentration_and_saves.rs` tests pick in `Section::Bonus` beside baseline `zap` and `scorch` actions. Moving them to actions failed 13 of 18 debuffs tests. How should the fixtures change so the effect helpers pick in `Section::Action`?

## Notes

- Source: [Policy: rounds_left recurses without a nesting guard](113-rounds-left-recurses-without-a-nesting-guard.md). Report: `assets/113-rounds-left-recurses-without-a-nesting-guard-report.md`.
- Skills: `tdd`, `deslop`.

## Resolution
