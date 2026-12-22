---
id: 111
title: "Policy tests go through choose, part 2"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Ticket 077 retargeted 2 of 13 policy test files. Retarget the helpers in `tests.rs` that build `Ctx` (`ctx`, `penalty`, `pick`, `reserve`, `use_term`, `effects_of`, `denied`, `revive_reason`, `value_on`, `expected_damage`, `rounds_left`, `keep`) and the files buffs, concentration_and_saves, counters, debuffs, escapes_and_advantage, fills, haste_and_marks, policy, step_outs, summons_and_repeats and zones, through `tactics::choose`, applying the exact-float rule in ticket 077's Resolution. Restore the `cast_value` Counterspell coverage that the delayed-effects test dropped.

## Done when

- [ ] Policy tests build states and call `tactics::choose` (or `decide_reaction`), or are listed as exceptions with a reason.
- [ ] The Counterspell coverage is back.
- [ ] A shallow test that a new interface-level test replaces is deleted, not kept beside it.
- [ ] The test count change is explained. Everything passes.

## Notes

Skills: tdd, deslop, verify-homebrew-bench. Source: [077 report](../assets/077-policy-tests-go-through-choose-report.md). Tests only, baseline none.

## Resolution

<Filled in at close: the decision and the reason for it.>
