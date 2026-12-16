---
id: 050
title: "live.rs: tests, log lines, roster and command types out"
type: task
mode: AFK
status: open
blocked_by: [007, 025]
claimed: false
---

## Question

`live.rs` has 3,796 lines, and 2,406 of them are tests (100 tests, lines 1391 to 3796). Move the tests out, and the three clusters with the fewest ties. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Tests | 1391-3796 | `live/tests.rs` plus topic files in `live/tests/` |
| Log lines | 1081-1150, 1329-1339 | `live/lines.rs` |
| Roster (add and remove combatants) | 1151-1328 | `live/roster.rs` |
| Command and error types | 31-206 | `live/command.rs` |

## Done when

- [ ] `live.rs` has about 900 lines or fewer.
- [ ] The sorted list of bare test function names and the pass count are unchanged. The tests that load committed saves from `bench-core/tests/data` still find them.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [ ] The verification skill's live journey passes with identical log text.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (live table, first steps of its order).
- `Applied` and `Held` have private fields that span clusters. Keep them in the root, or give the fields `pub(super)`.
- `pub use` keeps every outside path (`live::Command` and the rest) working. The CLI must compile unchanged.
- Baseline: none. Live mode only.

## Resolution

