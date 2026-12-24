---
id: 184
title: Keep hand-written monster bands and `plus` when the SRD importer runs
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Stop `scripts/import-srd-monsters.py` from dropping hand-written parts of SRD fixtures: the Solar's and Incubus's bands and the Solar's `plus`.

## Notes

- Source: [178 Build `plus` on damage effects](178-build-plus-on-damage-effects-and-the-slaying-bow.md) (report: ../assets/178-build-plus-on-damage-effects-and-the-slaying-bow-report.md).
- The importer already dropped the bands before 178; the Slaying Bow's `plus` was added by hand.

## Resolution

The Solar's and Incubus's hit point bands and the Slaying Bow's `plus` are now entries in `data/srd/corrections.json`, so the importer reproduces them, and a test fails when any fixture or review file differs from its output. No behaviour change, epoch or regen. Report: ../assets/184-keep-hand-written-monster-bands-and-plus-on-import-report.md

Timing: wall 7m, active 7m, user 0s, wait 0s, blocked 0s | setup 7m | tools 23 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 95k | cost $0.51 sonnet-5-6 + $0.01 haiku-5-5
