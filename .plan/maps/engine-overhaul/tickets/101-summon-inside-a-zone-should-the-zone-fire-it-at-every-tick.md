---
id: 101
title: "Summon inside a zone: should the zone fire it at every tick?"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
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

A zone resolves its inner effect once per member, per moment, per turn, so a summon inside a zone fires once for each member's own firing and the count follows the roster, not the cast. That is an accident of ticket 057, not a rule: ADR 0026 does not list a zone as a place a summon may sit. Pinned in `engine/tests/zone_summon.rs`. Found and fixed a defect: `cast.rs` sent a zone to `zone::register` before `tag_summon`, so the zone's summon never carried its spell id and survived concentration loss; `register` now tags it (no committed row holds a zone summon, so no row moves, `RULES_EPOCH` unchanged). Recommended rules change, not made: the loader refuses a summon inside a zone (ADR 0026 amendment); no fight outcome of any committed row changes, so no epoch bump and a zero regen budget, to be confirmed by `bench baseline status`. Surfaced as a ticket. Report: `assets/101-summon-inside-a-zone-should-the-zone-fire-it-at-every-tick-report.md`.

Timing: wall 13m, active 13m, user 0s, wait 1s, blocked 0s | implement 10m, audit 2m (1 round) | tools 66 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 133k | cost $1.94 sonnet-5-5 + $0.00 haiku-5-5
