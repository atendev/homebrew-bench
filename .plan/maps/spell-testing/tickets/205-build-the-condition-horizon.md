---
id: 205
title: Build the condition horizon
type: task
mode: AFK
blocked_by: [204]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-29T14:38:44Z
---

## Question

Build the rule 197 decided. A condition whose `horizon(duration)` is 2 counts `min(2, rounds_left)` rounds, never less than its first; round 2 is weighed by the hold chance squared, the concentration keep, the repeat save failing and the part of the second round the fight has left. The Advantage damage counts over the same rounds, its second round also cut to `rounds_to_drop(actor, target) - 1`. Restrained, Blinded, Poisoned and Frightened take their factor from the attack-roll share of the target's threat, carried conditions included. Blinded is priced like Restrained (0.5 plus the Advantage damage). A landing already multiplied by rounds (zone firings, a repeat, a turn-start modifier) counts one turn each, `save_count_value` weighs the same rounds instead of discounting twice, and nested `threat` reads and escapes stay at one round. Four commits, each with a quick probe (kill test, attack share, Blinded, horizon). The first is 204's rule: `Value` gains `later` (the Advantage term, `rider_value`, a non-`instant` delayed effect's damage and `repeat_damage`), kept apart from `damage` and added wherever the whole damage is read today; one helper tests `damage >= Hit Points` before the Hit Point cap, for the first target, each extra target and `opportunity_value`; the reason text drops "likely drops it" when the bonus goes. Its tests: a restraining strike whose total passes the target's Hit Points but whose own damage does not (no bonus) and one whose own damage does, then one case each for a rider, a delayed effect, an `instant` delayed effect, `repeat_damage`, `drop_to_zero`, an extra target and an Opportunity Attack with a rider. Its probe runs all four parts together on Blindness/Deafness, Acid Arrow, Ice Knife, Bane and one homebrew single-target Restrained. The other three commits follow, with tests for each point, including a zone, a repeat, a `save_count` and a one-turn duration.

## Notes

- Skills: `tdd`, `verify-homebrew-bench`.
- Bump `POLICY_VERSION`, which every fingerprint reads, so every row goes stale. This ticket does not regenerate: the one shared full regen is [223](223-regenerate-the-baselines-for-the-concentration-estimate.md). Name any test that reads committed rows and fails until then. No rules vintage step. Amend ADR 0012, its Restrained paragraph included.
- Source: [197 Value conditions over the buff horizon](197-value-conditions-over-the-buff-horizon.md) (report: ../assets/197-value-conditions-over-the-buff-horizon-report.md).
- Source: [204 Keep the Restrained Advantage damage out of the kill bonus](204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus.md) (report: ../assets/204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus-report.md); see its Resolution.

## After the engine overhaul

The curve, panel and spell report moved to [223](223-regenerate-the-baselines-for-the-concentration-estimate.md), which runs the one shared full regen. The probes in the four commits stay here.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-condition-horizon-4`, at the commit holding this note.

**Done.** All four commits, `POLICY_VERSION` 23, ADR 0012, deslop (`8b67a1f2`). Clippy adds no warning on new lines. `scripts/slow-tests.sh`: nothing over 10 s. Full `cargo test --no-fail-fast` fails only the five listed below.

**Left, in order.** Fix the four round 1 findings test first, re-probe Blindness/Deafness and Web (the first fix moves them; `assets/205-probe/probe.sh` has dead scratch paths, rewrite them), full tests, council round 2, decision report, resolve (delete this section), push, return `DONE`.

**Council round 1.** Claude opus DISAPPROVE 6, Gemini gemini-4-neon DISAPPROVE 7, GPT skipped (17 Copilot credits). All four blocking, all confirmed by reading the code, none fixed. Raised by:
1. Gemini. `hold.rs` `advantage_damage` cuts the second round to `rounds_to_drop - 2`; ticket says `- 1`. Fix that, the doc comment, and `horizon.rs`'s last test (drop in (1,2) gives `one * drop`, above 2 gives `2 * one`).
2. Claude. `value.rs` `save_count_value` reads `held`/`landed` for one turn and scales them for round 2, so round 2 loses the Advantage cut and the second hold factor. Fix idea: replace `Ctx::one_turn: Cell<bool>` with `All | First | Second`; `Second` returns only round 2's part (hold squared, keep and repeat fail left to the tally walk; still one-turn under nesting and `reading_rolls`); `delta` sums both reads per tally state.
3. Claude. `extra_action_value` is multiplied by rounds but not read for one turn: wrap the `modifier_term` call in `bearer_value` in `one_turn`.
4. Claude. `summon.rs` `repeat_per_round` action arm reads `slot_free_action` outside `one_turn`: wrap the whole arm (that cache has no other user).

**Found in triage, same class as 3.** `summon.rs` `commanded_damage` builds a fresh `Ctx`, so a summon's on-hit Restrained counts two rounds and is then multiplied by rounds. Set one turn there.

**Failing until 223** (committed rows). Also failing on base: `baseline_check_fails_only_on_a_stale_row_...`, `spells_selector_merges_one_spell_...` (both `bench/tests/cli.rs`), `the_committed_curve_is_stamped_from_current_inputs`, `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`. New with this ticket: `a_doctored_panel_member_fails_verify_and_is_named` (fails at version 22 too, so outcomes moved).

**Test changes to name in the report.** Old `tests/hold.rs` cases now read one turn (`first_turn`); a mark `save_count` case went from 2 successes to 1; the countered-cast batch test runs 60 fights, not 20; the hopeless panel cell wins 2, not 1.

**Probes** (500 fights, win lift, before to after).
- 1: Acid Arrow 3: +0.020 to +0.020. Snare 1: -0.013 to -0.015. Ice Knife, Bane, Blindness/Deafness unchanged.
- 2: Web 3: +0.078 to +0.102. Black Tentacles 7: +0.033 to +0.036. Entangle 1: +0.070 to +0.069.
- 3: Blindness/Deafness 3: +0.016 to +0.032. Color Spray 1: -0.001 to -0.024 (197 predicted -0.005 ±0.018).
- 4: Blindness/Deafness 3: +0.032 to +0.040. Web 3: +0.102 to +0.124. Hypnotic Pattern 5: +0.065 to +0.047. Fear 5: +0.055 to +0.046. Sleep 1: +0.141 to +0.150. Hold Person 3: +0.013 to +0.016. Snare, Entangle, Black Tentacles within 0.001. Color Spray unchanged. Some control win rates moved too (levels 3 and 5).

**Decisions.** As built: ADR 0012's "Condition horizon" paragraph. A `save_count` of 3 failures (Flesh to Stone) never converts inside two rounds: say so in the report. The zone's roster pick (`zone_plan`'s `area_plan` call) also reads one turn.

**Read first.** `bench-core/src/tactics/{hold.rs,value.rs,summon.rs,tests/horizon.rs}`.
