# 111 Policy tests go through choose, part 2: decision report

All 1148 bench-core lib tests pass; the 196 tactics tests run in under 1 s (195 before, plus one new Counterspell test). Tests only: no baseline regen, no RULES_EPOCH bump.

## Decisions
- Work split by file group across four sonnet implementers in separate worktrees; the main thread cherry-picked their commits. Every group applied ticket 077's exact-float rule and per-group mutation checks (zeroing or scaling rounds_left, keep, step-out penalty, reserve, AC point value, resistance, rider cut, delayed value each failed rewritten tests).
- Retargeted: tests.rs helpers `ctx`-based (`penalty`, `pick`, `reserve`, `effects_of`, `denied`, `revive_reason`, `value_on`, `expected_damage`, `rounds_left`, `keep`, `rider_on`, `acts_before`) deleted; `use_term` kept (it already goes through `decide_reaction`). Files buffs, concentration_and_saves, counters, debuffs, escapes_and_advantage, fills, haste_and_marks, step_outs, zones and the band tests in tests.rs now read plans from `choose` or reasons from `decide_reaction`. policy.rs and summons_and_repeats.rs already used `choose`: no change.
- Counterspell coverage: new `a_counter_values_a_casts_delayed_effects_only_with_the_setting_on` (counters.rs): the brute's counter reacts to an acid-arrow cast, and the denied value is higher with DelayedEffects on (mutation: removing delayed_value from cast_value fails only this test).
- Concentration keep and rounds-left are read through two plan scores (`held`, a ratio of a concentration buff to the same buff timed); copied locally in concentration_and_saves.rs and haste_and_marks.rs (shared helper wished for a later ticket).
- Reaction values that only the reason text carries (opportunity, reserve, use term, effects) are parsed from it with a 0.05 tolerance (1-decimal rounding).
- Deleted, not kept beside: rounds_left and acts-first tests (concentration_and_saves), the hand-check `spirit_guardians_batch_value...` (replaced by the member-count test), the helpers `closing_firings` and `GUARDIANS_PER_FOE`.
- Test count 195 -> 196: only the Counterspell test is new; all rewrites are 1:1.

## Exceptions (still private)
- step_outs.rs `the_penalty_and_reserve_stop_at_the_nesting_limit_and_teleports_return`: sets the private `threat_nesting` cell.
- policy.rs `a_plans_kind_and_not_its_reason...`: pure `pick_best` over Plans, no state.
- `horizon` test in forced_moves.rs (from 077).

## Weakened coverage, declared
- Nesting-limit rider test (debuffs.rs) now asserts only a finite score above the plain hit (renamed `..._still_score_finite`).
- Shared-pool counter test finds the smallest free pool by search (3..8) instead of pinning rounds_left.
- Knight/Parry test lost "value above the largest hit" (`incoming_rolls` has no public view).
- debuffs.rs lost the helpful-modifier-on-a-foe half of the side test (helpful modifiers only reach allies; haste test covers it).
- fills.rs gated-save test uses dc 15 instead of 0, so the save carries value through `choose`.

## Surfaced
- Bug-ish: `rounds_left` recurses without a nesting guard (value.rs ~169, ~183) when a combatant's own `actions` hold a save with `repeat_damage` or `save_count`; it overflows `threat_nesting` (threat.rs:18). Tests avoid it with `bonus_actions`. Not fixed here.

## Audit
Round 1: claude 6, gemini 6 (both DISAPPROVE). Fixed: step-out case (steps-out archer now asserted), revival worth tracks the revived ally's threat, test rename. Rebutted: Counterspell test casts acid-arrow because the original dropped path is the denied cast's value; `held` reads two public plan scores; dc 15 needed. Round 2: claude 7 (APPROVE, minors rebutted), gemini 9. Round 3: claude 9. Final: APPROVE, claude 9 and gemini 9 (GPT skipped: Copilot credits 17 <= 20). Declined minors: 0.05 tolerances on reason-parsed values (1e-9 impossible), save-damage proportionality in concentration_and_saves (covered by rounds-left test).
