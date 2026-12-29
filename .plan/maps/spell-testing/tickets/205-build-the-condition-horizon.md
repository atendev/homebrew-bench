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

Branch `t3/build-condition-horizon`, the `wip:` commit holding this note.

**Done.** Commit 1's code (204's rule): `Value.later`, `total_damage()`, `capped()`, `read.rs::drops`, `Approach.drops_now`, every damage reader switched, delayed non-`instant` moved to `later`. Two debuff tests now read `.later`. `cargo test -p bench-core --lib tactics` passes (274); nothing else was run.

**Left, in order.**
1. Commit 1 tests (ticket's list; new `tactics/tests/later.rs`; helpers in `tests/hold.rs`), the reason text check, its probe, commit.
2. Attack share, Blinded, horizon: tests, probe, commit each.
3. `POLICY_VERSION` 22 to 23, amend `docs/adr/0012-*`, name tests that fail on committed rows, full tests, clippy, `scripts/slow-tests.sh`, deslop, council, report, resolve.

Probe: `bench batch --test-spell <id> --fights 500 --threads 4` (`vb build` first).

**Design decisions (worked out, not yet built).**
- Share: target's likely action (`threat_parts(target).likely`), `roll_value` `Attacks(Any)` over that plus `Saves(None)`, summed over its foes, inside `nested`; both 0 gives 1. `carried_factor(target, share)`. Return early only if the base factor is 0 (and no `takes_actions`), or carried covers it both shared and unshared, so a 0 share keeps the Advantage damage. `table_control` uses the shared carried. `choose_escape` keeps the unshared `condition_factor`.
- Rounds: `Ctx.condition_rounds` is 1 under a new `one_turn` Cell, `reading_rolls`, `threat_nesting > 0` or `horizon < 2`; else `min(2, rounds_left).max(1)`. Set `one_turn` around zone `per_target` (also `zone_repick`), `repeat_value` inside `repeat_per_round` (not `slot_free_action`, which is cached) and `turn_start_value`.
- Weights: round 2 is `hold² × keep × repeat-save fail × (rounds-1)`; subtract carried per round, floor 0. Take keep through `self.nested(..)` or `concentration_keep` recurses. Advantage second round: `(min(rounds, rounds_to_drop-1) - 1).clamp(0,1)`.
- `save_count_value`: round r reads the walk after r-1 saves, weighted `[1, frac]`; list values read under `one_turn`; subtract the full (two-round) `held` once; riders scale by the weighted mean alive. A 3-failure count (Flesh to Stone) then never converts inside two rounds: say so in the report.

**Files first.** `tactics/hold.rs`, `tactics/value.rs` (`save_count_value`, `rounds_left`), `tactics/read.rs` (`condition_factor`, `horizon`).

## Handoff

Branch `t3/build-condition-horizon-2`, at the commit holding this note. It contains the old `wip:` commit.

**Done.** Commits 1 to 3 of 4: kill test (with `tactics/tests/later.rs`), attack share, Blinded. `cargo test -p bench-core --lib tactics` passes (286). Nothing else was run.

**Left, in order.**
1. Commit 4, horizon: tests (two rounds, zone, repeat, `save_count`, one-turn), probe, commit. Existing `save_count` tests in `tests/debuffs.rs` will move.
2. `POLICY_VERSION` 22 to 23, amend `docs/adr/0012-*`, name tests that fail on committed rows, full tests, clippy, `scripts/slow-tests.sh`, deslop, council, report, resolve.

**Probes** (500 fights, win lift, party level: before to after).
- 1: Acid Arrow 3: +0.020 to +0.020 (casts 1632 to 1628). Snare 1: -0.013 to -0.015. Ice Knife, Bane, Blindness/Deafness unchanged.
- 2: Web 3: +0.078 to +0.102. Black Tentacles 7: +0.033 to +0.036. Entangle 1: +0.070 to +0.069. Snare 1: -0.016.
- 3: Blindness/Deafness 3: +0.016 to +0.032. **Color Spray 1: -0.001 to -0.024** (casts 63 to 4550). 197 predicted -0.005 ±0.018; its one-turn Blinded won't change with the horizon, so report this.

Scripts are in `../assets/205-probe/`. Binaries `bench-{before,c1,c2,c3}` and outputs are in `/home/aten/.cache/claude-tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-c650e529-0f0128f429d798e2/40c17774-9e38-4dc6-bd08-1627ff469944/scratchpad` (rebuild if gone). Edit `S` paths if rerun elsewhere. Commit 4 compares against `bench-c3` on: blindness-deafness snare entangle web color-spray fear black-tentacles hold-person hypnotic-pattern sleep.

**Design decisions (not yet built).**
- Rounds: a `condition_rounds` helper gives 1 under a new `one_turn` Cell, `reading_rolls`, `threat_nesting > 0` or `horizon < 2`; else `min(2, rounds_left).max(1)`. Set `one_turn` around zone `per_target` (`zone.rs` and `zone_repick` in `area.rs`), `repeat_value` inside `repeat_per_round` (not `slot_free_action`, which is cached) and `turn_start_value`.
- Weights in `condition_value`: `extra = rounds - 1`; round 2 is `hold² × keep × repeat-save fail`; keep only if `held_by_concentration`, read through `self.nested(..)` or it recurses; repeat fail only for `UntilSave` with `turn_end` (`dc.or(save_dc).unwrap_or(10)`). Control is `(factor×hold - carried).max(0) + extra × (factor×round2 - carried).max(0)`, times threat.
- Advantage second round: `(min(rounds, rounds_to_drop - 1) - 1).clamp(0, 1) × round2`, added to `hold`.
- `save_count_value`: round r reads the walk after r-1 saves (so keep^(r-1)), weighted `[1, rounds-1]`, no more `floor` or zero return; list values read under `one_turn`; subtract the full two-round `held` once; riders scale by the weighted mean alive. A 3-failure count (Flesh to Stone) then never converts inside two rounds: say so in the report.

**Files first.** `tactics/hold.rs`, `tactics/value.rs` (`save_count_value`, `rounds_left`).
