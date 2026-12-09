---
id: 067
title: Build spell-cast reaction effect pricing
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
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

Built as decided in 052: batch scores each spell-cast reaction `S = p × max(V,0) + E` and takes the option with the best net `S − (reserve + use + cost)` (policy v10, engine 0.1.70).

- **Engine.** One legality predicate, `action_refusal` / `reaction_refusal`, which `resolve_action` and the policy both call. The policy drops a refused option unscored, so it has no rule of its own.
- **Melee reaction on an unengaged caster.** The engine resolves it: `resolve_effect` has no reach or engagement check. The policy values it as resolved, adds no check, and ADR 0019 records the limit. Surfaced: Engagement on a reaction melee attack.
- **E.** `reaction_effects_value` scores the reaction's other effects with the planner's `effect_value`, `delayed_value` and `cast_buff_value`, with no new constant, on the target the engine resolves. A heal on the caster counts against the reactor, a buff on the enemy caster scores 0, and a debuff scores positive.
- **Worthless cast.** V ≤ 0 zeroes only the counter term, so a reaction with E > 0 is still priced.
- **Baselines.** Regenerated with no win change in any cell; only `policy` 9→10 and `engine_version` 0.1.69→0.1.70 moved, and the Lich, Mage and Archmage control cells are unchanged.
- **Records.** ADR 0019 as-built bullet, CHANGELOG, `batch-mode.md`.

Branch `t3/spell-cast-reaction-effect-pricing-2`, PR https://github.com/atendev/homebrew-bench/pull/30 (CI not started). Decision report: [../assets/067-build-spell-cast-reaction-effect-pricing-report.md](../assets/067-build-spell-cast-reaction-effect-pricing-report.md).
Council APPROVE in round 2 (claude 8, gemini 8, gpt 9).

Timing: wall 59m, active 56m, user 0s, wait 2m, blocked 0s | implement 45m, audit 10m (1 round), fix 1m, gate 35s | tools 162 (9 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 133k | cost $4.55 sonnet-5-5 + $0.02 haiku-5-5
