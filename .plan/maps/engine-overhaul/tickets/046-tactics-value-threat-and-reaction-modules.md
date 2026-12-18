---
id: 046
title: "tactics.rs: value, threat and reaction modules"
type: task
mode: AFK
status: closed
blocked_by: [045]
---

## Question

One `impl Ctx` block spans lines 593 to 2599 of `tactics.rs`. Start splitting it into per-file `impl<'a> Ctx<'a>` blocks with `pub(super)` methods. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Valuation (the hub) | 1863-2187 | `tactics/value.rs` |
| Threat | 696-855 | `tactics/threat.rs` |
| Reaction economics | 2188-2599 | `tactics/reaction.rs` |

## Done when

- [ ] The three files exist and the listed methods are gone from `tactics.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, `impl` headers and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] Equality pass on all three tables.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (tactics table).
- `value.rs` holds the hot path the architecture audit measured (`bearer_value`, `rider_value`, `rounds_left`, `action_value`). Tickets 035 and 036 tune it after the split.
- Baseline: moves no numbers. No regen.

## Resolution

`tactics.rs` went from 2,588 to 1,691 lines. Three pure-move files hold the methods: `tactics/value.rs` (`ability_value` to `nested`, plus `rounds_left`), `tactics/threat.rs` (`threat` to `breaks_own_concentration` except `rounds_left`) and `tactics/reaction.rs` (`step_out_penalty` to `cast_buff_value`). Moved methods are `pub(super)`; nothing else changed. 183 tactics tests pass, names unchanged. `bench baseline verify --sample 15` reproduced 15 of 15 rows on each of the three tables. No regen. `rounds_left` sits in value.rs per the ticket's Notes, though the table put it in the threat range. `bearer_value` and `rider_value` remain in `tactics.rs`. Council single-mode, round 1, APPROVE 9/10. Report: `assets/046-tactics-value-threat-and-reaction-modules-report.md`.

Timing: wall 7m, active 7m, user 0s, wait 0s, blocked 0s | implement 6m, audit 1m (1 round) | tools 22 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 91k | cost $0.88 sonnet-5-5
