---
id: 067
title: Build spell-cast reaction effect pricing
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the decision from [Spell-cast reactions that counter nothing](052-spell-cast-reactions-that-counter-nothing.md): batch scores each spell-cast reaction as `p × V + E` and takes the option with the best net over reserve, use and cost (policy v10).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 052 first ("The rule", "Build", "Acceptance", "Records"), then its decision report: [../assets/052-spell-cast-reactions-that-counter-nothing-report.md](../assets/052-spell-cast-reactions-that-counter-nothing-report.md).
- Blocked by [Build shared-pool counter pricing](064-build-shared-pool-counter-pricing.md): both edit `decide_counter` and the policy version, and 052's net uses 051's `use` term.
- The build first confirms what the engine does with a melee reaction attack on a caster the reactor is not engaged with, as the Build paragraph of 052 says.
- Acceptance: baselines regenerated with no win change in any cell. This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063, 064).
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/spell-cast-reaction-effect-pricing`, work committed as `wip:` on top of base 142addc (see `git log -1`). Council round count so far: 0 (no audit run). Tag `wfm-spell-testing-067-1796825492`. Context at handoff: 125k.

**Done (compiles; core lib tests pass except baseline-stale ones):**
- Engine finding: melee `Effect::Attack` in `resolve_effect` (engine.rs ~555) has no engagement or reach check, so a reaction melee attack on a far caster resolves. Per 052 Build: value it as resolved, no policy check, record the limit in ADR 0019, surface an engine grilling ticket ("Engagement on a reaction melee attack", grilling, blocked by this build).
- `engine.rs`: new `action_refusal` (can_act + `check_action_caps` + move-then-attack affordability) now called by `resolve_action`; `pub(crate) reaction_refusal` (ability_ready + action_refusal) used by the policy. `movement_affordable` and `MOVEMENT_UNAFFORDABLE` are shared with `resolve_effect`.
- `tactics.rs`: `POLICY_VERSION` 10. `decide_counter` now filters offered options through `engine::reaction_refusal`, prices each as `S = chance × max(V,0) + E`, takes the best net over reserve + use + cost (ties: cheapest key `(is_limited, slot_level, i)`), holds on a worthless cast only when no option has E > 0. New `reaction_effects_value` scores non-counter effects on the caster via `effect_value`, a heal on the caster counts against the reactor, `cast` effects bind through `bound_cast_effects`, buffs via `cast_buff_value`. Reason line always shows `+ effects E`. Existing test strings updated; `Cargo.toml` is 0.1.70.

**Left, in order:**
1. Unit tests in tactics.rs (helpers `countering()`, `counter_window`, `snapshot`, `entry(json)`): damage-only reaction taken when E beats reserve and held when not; a cheaper rider no longer hides a Counterspell; Counterspell plus rider adds E; E > 0 priced against a cast worth 0 while a pure counter holds; equal-net counters keep the cheapest key; limited non-counter pays `cost` and `use`; `cast` reaction effects score against the caster; a Heal reaction scores on the caster (negative) and is not taken; an option `reaction_refusal` refuses (e.g. a cast reaction whose spell target cap rejects 1 target, or unaffordable move-then-attack) is never taken and no batch fight errors. Add an engine test that a melee reaction attack on an unengaged caster resolves.
2. Fix 3 stale `spell_baseline` tests by regenerating baselines: `nice -n 19 cargo run -p bench -- baseline generate --threads 4` (check `.agents/skills/homebrew-bench/references/batch-mode.md` for exact command). Diff every cell: only version fields may move, no win change in Lich, Mage, Archmage. If a win moves, trace it and report, no constant tuning. Keep Cargo.lock at 0.1.70 (already updated).
3. Docs: ADR 0019 as-built bullet replacing "A reaction with no `counter_spell` effect has p = 0 and is not taken", listing the two limits (cast commits even if the reaction downs the caster; no distance filter on the trigger, plus the unengaged melee attack resolving). CHANGELOG entry (engine 0.1.70, policy v10), `batch-mode.md` line 51 (v9 to v10, mention riders and effects term, reason line `+ effects`), drop any "unmeasured" report warning if one exists (grep "unmeasured").
4. Full `nice -n 19 cargo test -- --test-threads 4`, council-audit (round 1 of 5), decision report to `.plan/maps/spell-testing/assets/067-build-spell-cast-reaction-effect-pricing-report.md` (no unslop), commit, push without force, PR against `wayfinder/spell-testing-master`, link it, Timing close, resolution in the ticket (delete this Handoff section), commit, DONE. Skip CI.

**Surfaced so far:** Engagement on a reaction melee attack (grilling, blocked by this build). Distance on spell-cast triggers already exists from 052.

**Read first:** this file, 052 Resolution, `bench-core/src/tactics.rs` `decide_counter` and `reaction_effects_value`, `engine.rs` `action_refusal`.
