---
id: 037
title: "engine.rs: move the inline tests into topic files"
type: task
mode: AFK
status: closed
blocked_by: [025, 032]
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

Done. `engine.rs` went from 10,004 to 4,215 lines. `#[cfg(test)] mod tests;` stays in it. `engine/tests.rs` (1,209 lines) holds the `mod` lines, the shared `use` lines and every non-test helper, fn and const, in original order. The 302 inline tests moved, unedited and in original order, into 13 new topic files under `engine/tests/` (largest `combat_basics.rs`, 644 lines): combat_basics, damage_and_casts, dying_and_movement, opportunity_and_legendary, lighting, shield_parry_and_windows, modifiers_and_haste, attack_dispositions, save_rolls_and_teleport, cast_windows, attack_and_save_dice, repeat_saves_and_holds, durations_and_turn_end_saves.

Proof: sorted bare test names identical before and after (1,056 each), 1,056 pass both times, no warnings. `git diff --cached --color-moved=zebra --color-moved-ws=allow-indentation-change` leaves only `mod`, `use super::*;` and the module braces unmoved. The only edit is a 4-space dedent; the moved range holds no multi-line string literal. No visibility changed. Council single-mode (claude seat): APPROVE 8, round 1. Report: `assets/037-engine-move-the-inline-tests-into-topic-files-report.md`.

Timing: wall 8m, active 8m, user 0s, wait 0s, blocked 0s | implement 7m, audit 55s (1 round) | tools 22 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 91k | cost $0.71 sonnet-5-5 + $0.01 haiku-5-5
