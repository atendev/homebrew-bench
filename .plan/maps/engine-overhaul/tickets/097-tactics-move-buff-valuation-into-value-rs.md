---
id: 097
title: "tactics.rs: move buff valuation into value.rs"
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

Ticket 046 moved valuation into `tactics/value.rs` but left the buff valuation methods in `tactics.rs`: `bearer_value`, `rider_value`, `modifier_term`, `buff_score`, `extra_action_value` and `mark_per_round`. Move them into `value.rs` as `pub(super)` methods. A pure move.

## Done when

- [ ] The six methods are in `tactics/value.rs` and gone from `tactics.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, `impl` headers and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] `bench baseline verify --sample N` passes on all three tables.

## Notes

- Source: surfaced by [tactics.rs: value, threat and reaction modules](046-tactics-value-threat-and-reaction-modules.md); its report names the six methods and why it left them (the ticket's table did not list them).
- Check [tactics.rs: area, heal and buff modules](047-tactics-area-heal-and-buff-modules.md) first: if its buff module is where these belong, fold this ticket into 047 and close this one as covered.
- Skills: `deslop`, `verify-homebrew-bench`. Moves no numbers. No regen.

## Resolution

Folded into [tactics.rs: area, heal and buff modules](047-tactics-area-heal-and-buff-modules.md). The six valuation methods (`bearer_value`, `rider_value`, `modifier_term`, `buff_score`, `extra_action_value`, `mark_per_round`) moved into `tactics/value.rs` there. Report: `assets/047-tactics-area-heal-and-buff-modules-report.md`.
