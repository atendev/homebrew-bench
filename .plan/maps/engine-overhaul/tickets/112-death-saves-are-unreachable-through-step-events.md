---
id: 112
title: "Engine: death saves are unreachable through step_events"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

`start_next_turn` skips every Unconscious creature before `roll_death_saves` runs, and `roll_death_saves` returns at once unless the creature is Unconscious. So no real turn rolls a death save: a retarget attempt through `start_turn_of` found no `death_save` event. Decide and fix: is the skip right and the death-save path dead code to delete, or should a dying creature roll its death save at the start of its turn? Either way, the four direct `roll_death_saves` tests must then go through `step_events` or leave with the dead code.

## Done when

- [ ] The decision is recorded with the reason, and the path is either reachable through `engine::step_events` or removed.
- [ ] If fight outcomes move, `RULES_EPOCH` is bumped in `bench-core/src/row_fingerprint.rs` (ADR 0033) and a rules vintage step is added (ADR 0035), and only the affected rows are regenerated through `scripts/regen.sh` with the user's say-so, never `--full` without it.
- [ ] The four direct `roll_death_saves` tests go through `step_events`, or are deleted with the dead path.
- [ ] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Engine tests: retarget the remaining private calls](110-engine-tests-retarget-the-remaining-private-calls.md). Report: `assets/110-engine-tests-retarget-the-remaining-private-calls-report.md`.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution

Death saves made reachable (ADR 0010): new `RulesVintage::DeathSaveTurns`, `RULES_EPOCH` 2; a dying creature rolls its save at its own turn and forfeits unless it wakes on a natural 20. Four direct tests and a new nat-20 test go through `step_events`. Baselines not regenerated (master asks the user); 5 tests red until then. Report: `assets/112-death-saves-are-unreachable-through-step-events-report.md`.


Timing: wall 25m, active 24m, user 0s, wait 45s, blocked 0s | implement 19m, audit 5m (2 rounds) | tools 71 (4 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 152k | cost $2.52 sonnet-5-5 + $0.02 haiku-5-5
