# 067 Build spell-cast reaction effect pricing: decision report

Branch `t3/spell-cast-reaction-effect-pricing-2` (built on `-1`). Policy v10, engine 0.1.70. Council: APPROVE in round 2 (claude 8, gemini 8, gpt 9).

## What was built

Batch scores each offered spell-cast reaction `S = p × max(V,0) + E` and takes the option with the best net `S − (reserve + use + cost)` when that net is above 0. `E` is `reaction_effects_value`, built on the planner's own `effect_value`, `delayed_value` (for a `cast` reaction) and `cast_buff_value`. The engine gained one legality predicate, `action_refusal` / `reaction_refusal`, which `resolve_action` and the policy both call. The reason line shows `+ effects E`. Baselines regenerated: 0 wins changed in any cell, only `policy` 9→10 and `engine_version` 0.1.69→0.1.70 moved; Lich, Mage and Archmage control cells unchanged. ADR 0019, CHANGELOG and `batch-mode.md` updated.

## Decisions

| # | Question | Options | Choice | Made by | Audit |
|---|---|---|---|---|---|
| 1 | What does the engine do with a melee reaction attack on a caster the reactor is not engaged with (052's Build gate)? | Engine refuses it; engine resolves it | Engine resolves it: `resolve_effect` has no reach or engagement check. Test `a melee reaction attack on an unengaged caster resolves` (event kind `attack`). The policy values it as resolved, adds no policy check, ADR 0019 records the limit, and a grilling ticket is surfaced. | implementer, as 052 prescribed | held in rounds 1 and 2 |
| 2 | Where does the legality rule live? | A policy-side check; one engine predicate both call | One engine predicate (`action_refusal`, wrapped by `reaction_refusal` for readiness). The policy drops a refused option unscored, so it has no rule of its own and cannot disagree with the engine. | implementer, per 052 | held |
| 3 | New constant for E? | New weight; reuse the planner's | No new constant: `effect_value` and the existing weights. | implementer, per 052 | held |
| 4 | How are ties broken? | Cheapest key then offered order; sum; first offered only | Highest net; ties keep the cheapest key (unlimited first, lower slot), then the first offered. One option is taken, never a sum. | implementer | held (claude minor on wording declined, see below) |
| 5 | Which target does each effect score on? | Caster for everything; engine's resolved target | The engine's: damage, conditions, saves, forced moves and attacks land on the caster; a heal lands on the caster and counts against the reactor; a modifier lands on the bearer it names. A `cast` scores the bound spell's effects via `bound_cast_effects`. | implementer | gemini raised a blocking claim in round 1 (see below), rebutted and cleared |
| 6 | A worthless cast (V ≤ 0)? | Hold the window; zero only the counter term | Zero the counter term only, so a reaction with E > 0 is still priced and can be taken; a pure counter still holds. | implementer, per 052 | held |

## Audit

**Round 1** (claude 8 APPROVE, gpt 9 APPROVE, gemini 7 DISAPPROVE).

- Gemini blocking: `reaction_effects_value` credits a buff on the enemy caster as positive `E`. **Rebutted** with evidence: `cast_buff_value` calls `bearer_value`, which computes `opposed = bearer.side_id != actor.side_id`; `modifier_term` returns `None` for a helpful change on an opposed bearer and counts only harmful ones. A new test, `a_reactions_timed_modifier_scores_for_the_reactor_and_never_helps_the_caster`, asserts self AC +3 > 0, target AC −2 > 0, target AC +2 == 0.0.
- Gemini minor, fixed: `action_refusal` checked only the first `MoveThenAttack`, but `resolve_effect` spends movement cumulatively. It now sums every move.
- Gemini minor, fixed: the reserve test branched on one state. It now asserts `held > 0.0`; the Take and Pass sides on the cost term were already unconditional.
- Claude minor, fixed: the limited non-counter test used an OR assertion. It now asserts the answer and the comparison symbol, and that the cost term moves with the constant.
- Gemini minor, fixed: no modifier-bearer test. Added (see the blocking rebuttal).

**Round 2** (claude 8 APPROVE, gpt 9 APPROVE, gemini 8 APPROVE).

## Minor problems declined

- claude (r1): tie-break wording "stat-block order" vs "first offered". The offered window lists options in stat-block order; the doc comment at `tactics.rs:295` says so.
- claude (r1): `action_refusal`'s `can_act` check duplicates `resolve_action`'s. `reaction_refusal`, the policy's path, calls `action_refusal` directly, so the check is reachable and is what makes the predicate shared.
- claude (r1, r2) and the 052 Acceptance clause "no batch fight errors on it": no fight-level test of a refused option. `a_reaction_the_engine_refuses_is_never_taken` covers the policy, `a_reaction_that_errors_is_blamed_on_its_reactor` covers the error path, and no shipped fixture offers such a reaction, so every baseline cell ran with no reaction errors.
- gemini (r2): `a_damage_only_reaction...` still branches `if effects > held` for the ward case. Take and Pass on the cost term are asserted unconditionally in the same test; the ward case checks the comparison it reports and now asserts a nonzero reserve.

## Known limits and surfaced

- A melee reaction attack on an unengaged caster resolves with no reach or engagement check. Surfaced: **Engagement on a reaction melee attack** (grilling, blocked by this ticket).
- The spell-cast trigger has no distance filter (ADR 0019); a homebrew "within 5 feet" reaction is valued against any enemy caster until Distance on spell-cast triggers is decided.

## Verification

`nice -n 19 cargo test -- --test-threads 4`: 767 lib, 39 + 10 + 10 + 5 integration pass (1 ignored). Baselines regenerated with `nice -n 19 ... --threads 4` in handoff 1; no regen after the round 1 fixes (test-only changes plus a predicate that matches the old result for single-move abilities).
