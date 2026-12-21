---
id: 043
title: "Engine: one helper per repeated step"
type: task
mode: AFK
status: open
blocked_by: [042]
claimed: true
---

## Question

The engine repeats several steps by copy and paste. Give each one implementation, without changing a single outcome.

| Repeated step | Copies at 1177f6e |
|---|---|
| Roll, adjust and apply damage | 1123-1144, 855-861, 883-891, 3264-3269 |
| Save roll | 1070-1094, 3137-3154, 3466-3484 |
| Take a reaction | 826-848 against 1495-1527 |
| Twin duration matches | 2869-2889 and 2900-2920 |
| Run on an RNG stream | 16 hand-rolled `Stream::from_state` sites against `on_stream` at `engine/zone.rs:8` |

## Done when

- [ ] Each step in the table has one implementation. The report lists the old copies and the new helper.
- [ ] No `Stream::from_state` site changed whether it commits the RNG on error. The report lists all 16 with their behavior before and after.
- [ ] Equality pass on all three tables.
- [ ] Tests are unchanged and pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (internal duplicates, and its CAUTION).
- The caution: `on_stream` commits the RNG on error and the hand-rolled sites do not. Batch keeps state after a failed plan, so making them uniform can shift fight results. Keep each site's behavior: two helpers, or one with a flag. Making them uniform is out of scope for this map.
- Each helper must draw from the RNG in the same order as the code it replaces.
- Baseline: moves no numbers. No regen.

## Resolution


## Handoff

Branch `t3/engine-one-helper-per-step`, SHA 4707d48 (cut from fad13e5). Audit round 0 (no council run yet). Tag `wfm-engine-overhaul-043-1797830906`.

**Done (commit 4707d48, RNG stream row).** `on_stream` moved from `engine/zone.rs` to `engine.rs`; new `on_stream_ok` (commits the stream only on Ok). All 16 hand-rolled sites converted, each keeping its old commit-only-on-success behavior: concentration.rs x2, duration.rs `fire_ended`, cast.rs x2, action.rs x2 (`resolve_action`, escape roll), movement.rs, delayed.rs `fire`, turn.rs x4 (initiative, recharge, death save + its `vanish_summons`, legendary), repeat_save.rs x2 (`process_repeat_saves`, grouped). Remaining `Stream::from_state` in engine/ non-test: resolve.rs:86 and reaction.rs:37 (the resync pair, belong to the reaction helper). New tests `engine/tests/streams.rs`; lib tests 1127 pass. Equality passed on all three tables.

**Equality tooling** (scratchpad `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-1d524810-3ba0a441ae5bb2e4/c1b89dee-f503-4d0b-928b-b753577b88b1/scratchpad/`): `eq.sh <bin> <outdir>` generates curve, panel, spells at `--fights 1 --threads 4 --full`; `step.sh <label>` builds the fast binary, runs eq.sh and `cmp`s against `base/` (pristine fad13e5 rows). If the scratchpad is gone: build fad13e5 fast, regenerate base the same way. Run `step.sh` after each helper commit. Final pass uses the release binary (`VB_PROFILE=release vb build`).

**Left, one commit each:**
1. Damage. Old copies at 1177f6e 1123-1144 (3 arms of `resolve_save`, now resolve.rs ~408-432), 855-861 (attack die and rider, resolve.rs ~110-125), 3264-3269 (`deal_repeat_damage`, repeat_save.rs ~300). Plan: `adjusted_damage_roll(state, stream, owner, target, dice, modifier, critical, damage_type)` (roll, extra crit roll, adjust) and `deal_damage_list(state, stream, owner, target_id, target, damages, half)` for the three save arms plus repeat damage. `Effect::Damage` (883-891) rolls once for many targets, so it keeps `roll_dice` once and per-target adjust+apply; say so in the report. Keep the `marked` read after the roll and before apply.
2. Save roll. Copies: `save_succeeds` (resolve.rs), `roll_repeat_save` (repeat_save.rs), the concentration save in `apply_damage` (damage.rs). Plan: `roll_save(state, stream, id, ability, modifier) -> SaveRoll{roll,total,notes,marked}` doing `save_d20`, `save_dice`, total, `all_entered_since`; callers compute modifier first (order of `?` matters) and keep their own event kind and message.
3. Reaction. `reaction.rs` ~25-37 vs `resolve.rs` ~80-100. Plan: `take_reaction(state, stream, window, id, reactor_id, source_id, cause, casting: Option<&str>, events) -> Result<String>` (option lookup with its own message, event, `state.rng = stream.state()`, optional casting/countered setup, `resolve_action`, reset, `blame_reaction(...)?`, then `*stream = from_state`) and `push_agent_clauses`. The resync must come after `blame_reaction?`, so an error leaves the stale stream, as before. Hit path must not touch `casting` or `countered`.
4. Twin duration. `decrement_durations` (duration.rs ~112): modifier and condition `match` blocks are identical. Plan: `fn counts_down(duration: &mut Duration, by_source: bool, long: bool) -> bool`.

**Then:** deslop (base `wayfinder/engine-overhaul-master`), council audit rounds, full lib tests plus `cargo test -p bench-core` tier, `scripts/slow-tests.sh` only if needed, release-binary equality pass, write report `.plan/maps/engine-overhaul/assets/043-engine-one-helper-per-repeated-step-report.md` (old copies, new helper, 16-site table before/after: all "commit only on Ok" except zone.rs which stays commit-on-error, plus the 3 outside-engine sites live.rs, live/roster.rs, encounter.rs untouched), timing close, resolution, delete `## Handoff` and the `claimed:` line, `status: closed`.

Files to read first: engine.rs (helpers near `roll_dice`), the four sections above.
