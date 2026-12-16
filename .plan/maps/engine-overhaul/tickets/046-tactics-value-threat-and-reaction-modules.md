---
id: 046
title: "tactics.rs: value, threat and reaction modules"
type: task
mode: AFK
status: open
blocked_by: [045]
claimed: false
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

