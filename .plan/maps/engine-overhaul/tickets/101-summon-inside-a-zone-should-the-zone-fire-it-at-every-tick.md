---
id: 101
title: "Summon inside a zone: should the zone fire it at every tick?"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Ticket 057 made every effect walker visit a zone's inner effect, so a summon inside a zone is checked, tagged and bound like one inside an area. Does the engine fire the zone's inner summon at each tick as intended, and is that right? Read `assets/057-one-effect-tree-walker-report.md` first (decision 2).

## Done when

- [ ] The behavior is decided and pinned with a test.
- [ ] If the answer is a rules change, `RULES_EPOCH` is bumped (ADR 0033) and the regen is budgeted in the ticket.
- [ ] Tests pass. No committed row moves unless the epoch is bumped.

## Notes

- Source: surfaced by [One effect-tree walker](057-one-effect-tree-walker.md). No committed entry holds a summon inside a zone.
- Skills: `deslop`, `verify-homebrew-bench`.

## Resolution
