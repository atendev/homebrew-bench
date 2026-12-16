---
id: 037
title: "engine.rs: move the inline tests into topic files"
type: task
mode: AFK
status: open
blocked_by: [025, 032]
claimed: false
---

## Question

`engine.rs` has 9,978 lines, and 5,780 of them are an inline test module (301 tests, lines 4199 to 9978). Move the tests out, so every later engine ticket works in a file of about 4,200 lines. A pure move: no test is edited.

## Done when

- [ ] `engine.rs` has about 4,300 lines or fewer.
- [ ] The sorted list of bare test function names is identical before and after, and so is the pass count.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` lines and `use` lines.
- [ ] No new file under `engine/tests/` has more than about 800 lines.

## Notes

- Skills: `deslop` (should find nothing), `verify-homebrew-bench` (test tiers).
- Sources: Q11 (step 1 of the split).
- Layout: `engine.rs` keeps `#[cfg(test)] mod tests;`. `engine/tests.rs` holds the shared helpers (those starting near `engine.rs:4278`, which the ten existing files in `engine/tests/` already use) and the `mod` lines. The inline tests go into new topic files beside the existing ten, cut as contiguous ranges and named by their main topic. Do not reorder tests.
- Follow the map's Pure moves rule: cut line ranges with a script, do not retype.
- This needs no visibility changes, and compile time is unchanged: the tests stay in the lib-test unit.
- Needs a quiet window against the `spell-testing` map: its tickets add tests to this module.
- Baseline: moves no numbers. No regen.

## Resolution

