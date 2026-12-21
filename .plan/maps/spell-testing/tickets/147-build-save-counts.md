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

Branch `t3/147-build-save-counts`. Council round 0 used (no audit yet). Context limit hit before the audit.

**Done (committed as wip, all tests green: 1077 lib tests, `nice -n 19 cargo test --no-fail-fast`):**
- `effect.rs`: `SaveCount {successes (default 1), failures, conditions: Vec<ConditionEffect>}` on `SavingThrow.save_count`; `group_for(key)` is the shared one-group rule (`repeat_group` calls it); `check_save_count` and a `two_stage` refusal in `check_repeat_damage`.
- `encounter.rs`: `SaveTally` record in `EncounterState.save_tallies` (a state record keyed by group like `RepeatDamage`, not a field on each instance; 141's pattern).
- `engine/repeat_save.rs`: `landed_group`, `record_save_count`, tally update and `[save count: ...]` note in `grouped_repeat_saves`, `convert_counted_groups` (event `save_count`). `resolve.rs` calls `record_save_count`.
- `tactics/value.rs`: `save_count_value` DP, added in the saving-throw arm.
- Tests: `engine/tests/save_count.rs`, one in `tactics/tests/debuffs.rs`.
- Docs: ADR 0005 bullet, CONTEXT "Save count", CHANGELOG. Engine 0.1.87.

**Decisions to put in the report:** policy version stays v18, because a bump stales all 6,820 curve and 531 spell rows and this ticket has no regen (116 said bump; `status --spells` is current without it). `bench show` does not exist; the tally lives in state JSON and the `repeat_save` event text.

**Left, in order:**
1. Run `deslop` on the diff against `wayfinder/spell-testing-master` (the branch is cut from it).
2. Council audit (`get_usage` says two-seat: claude + gemini; gpt skipped, Copilot credits 17). Start at round 1.
3. Decision report to `.plan/maps/spell-testing/assets/147-build-save-counts-report.md`, commit.
4. Run the Timing close, record the resolution in this ticket (delete this Handoff section), commit, push without force, open a PR against `wayfinder/spell-testing-master` and link it, return DONE.

Read first: `bench-core/src/engine/repeat_save.rs`, `bench-core/src/tactics/value.rs` (`save_count_value`), `bench-core/src/engine/tests/save_count.rs`.
