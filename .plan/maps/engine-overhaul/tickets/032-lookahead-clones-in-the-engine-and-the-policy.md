---
id: 032
title: Lookahead clones in the engine and the policy
type: task
mode: AFK
status: open
blocked_by: [018]
claimed: false
---

## Question

Several hot paths clone the whole encounter state to answer a small question, and one re-parses a stat block on every evaluation. Replace each with a cheap read.

## Done when

- [ ] Equality pass on all three tables.
- [ ] Each site below no longer clones the state, or the report says why one must stay.
- [ ] Timed before and after and recorded: `bench batch --test-spell <one summon spell> --fights 5 --threads 1`, and a monster batch of a fixture with many opportunity attacks.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q13 (state clones), A9 (lookahead clones), the seam survey in the architecture audit.
- Sites:
  - `engine.rs:2270`: clones the whole state only to test `spend_usage`. Add a pure `can_spend`.
  - `engine.rs:2638` (transactional step) and `:2751` (legendary scratch): the audit says they clone only when legendary uses are passed. Confirm, and avoid the clone where it is not needed.
  - `tactics.rs:338` (`choose_escape`): a clone per escapable condition.
  - `tactics.rs:862-866` (`summon_round_damage`): deserializes the summon's stat block from `serde_json::Value` and clones the state on every evaluation. Cache the parsed block.
  - `tactics.rs:1108` (`commanded_damage_of`): called from `command_plan` (`:1132`) at least twice per turn and from `dismissal_cost` (`:1044`). Nested and uncached.
- Tactics never calls `step`; these are reads. Keep the arithmetic and its order exactly as they are.
- Lands before the giant files are split, so tickets 037 and 045 are blocked by it.
- Baseline: moves no numbers. No regen.

## Resolution

