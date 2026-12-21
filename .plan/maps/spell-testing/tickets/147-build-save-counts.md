---
id: 147
title: Build save counts
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build 116's `saving_throw.save_count { successes, failures, conditions }`: loader rules (the one-group rule shared with 141 as one function), engine tally on group instances, the `save_count` event and tally strings in live mode, the planner DP over (s, f) states, an ADR 0005 subsection and a CONTEXT term **Save count**. No entries and no regen. Follow 116's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [116 Flesh to Stone three-save count](116-flesh-to-stone-save-count.md) (report: ../assets/116-flesh-to-stone-save-count-report.md) (Build 1).
- Blocked by 141 because both edit `grouped_repeat_saves` and the one-group loader rule.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/147-build-save-counts-b` (HEAD of this commit). Deslop done. Council round 1 done; next is round 2.

**Round 1:** claude (opus) DISAPPROVE 6, gemini-4-neon DISAPPROVE 6. get_usage: two-seat (gpt skipped, Copilot credits 17). All tests green after fixes (`cargo test --no-fail-fast`, 1083 lib).

**Ledger:**
- C1 (claude, blocking: held discounted twice, group modifiers not discounted): fixed for modifiers. Rebutted rest: value.rs `weighted_rounds` call uses concentration keep, not save chance, so no save discount exists in the base.
- C2 (claude, minor: down bearer tally dropped): rebutted, `grouped_repeat_saves` builds groups from all instances, so `!rolled` implies nothing holds it.
- C3 (claude, minor: walkers skip save_count.conditions): rebutted, holds_triggering_attack and check_repeat_dc cover them; casts/dice/zones/breaks are vacuous for conditions.
- G1 (held not weighed by concentration; converted over-discounted): fixed.
- G2 (DP reads round k after k-th save; mean not sum): rebutted and documented in ADR 0005. BUFF_HORIZON is 2, so reading before the save values Flesh to Stone's conversion at 0; 116 says "converted by k"; a sum would exceed the flat per-save condition value.
- G3 (held included non-group effects): fixed. G4 (converted source_ability): fixed. G5 (passed save below successes dropped repeat damage): fixed.
- G6 (minor: stale tally until next repeat save; missing tests): docs corrected, concentration test added; down-bearer and on_end tests declined as minor.

**Left:** round 2 with both seats (own rows only, diff vs `wayfinder/spell-testing-master` minus `.plan`, Cargo.lock, in a temp file), decision report `assets/147-build-save-counts-report.md`, Timing close, resolution here (delete this section), commit, push, PR against `wayfinder/spell-testing-master`, DONE.

**Report decisions:** policy stays v18 (bump stales 6,820 curve and 531 spell rows; no regen); tally is `EncounterState.save_tallies`, not per instance; `bench show` does not exist; known limit: counted save with successes 1 can price below plain save. Added beyond wip: triggering-attack walk and empty source_ability refusal.

**Read first:** bench-core/src/tactics/value.rs `save_count_value`, engine/repeat_save.rs.
