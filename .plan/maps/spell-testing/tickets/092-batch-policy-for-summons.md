---
id: 092
title: Batch policy for summons
type: task
mode: AFK
status: open
blocked_by: [091]
claimed: true
---

## Question

Build the batch policy for summons from 081: a commanded summon scores its plans by the ADR 0012 rules, the caster's command Bonus Action is scored as the expected damage its summons deal if commanded against the Dodge they take if not, a summon cast is valued as expected damage per round over the buff horizon (soak unvalued, recorded in ADR 0012 as a known bias), and a new concentration spell counts the summons it would dismiss as lost value. Policy version bump.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Baselines move only in version fields. No baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/spell-testing-092-batch-policy-summons`. Audit round 0 (no council yet). Tag `wfm-spell-testing-092-1797223462`. No code written at the time of this note; the design below is settled from reading `bench-core/src/tactics.rs` (5.5k lines: read by range), `batch.rs:945 take_turn`, `engine.rs:289 summon_action`, `engine.rs:1990 resolve_summon`, ADR 0012 and ADR 0026.

Design (all in `bench-core/src/tactics.rs` unless noted):
1. **Command Bonus Action.** In `choose`, `Section::Bonus`: if the actor holds Active summons (`link.summoner == actor.id`, `command == BonusAction`, `!commanded`), push a `Plan { action_id: "command", targets: [], section: Bonus, expected_damage = sum over those summons of commanded_value, score = w.expected_damage * that - 0, reason "commands N summons: X expected damage against Dodge 0.0" }` into the candidates before `pick_best`. The Dodge is a no-op in the engine so its value is 0 (record in ADR). `commanded_value(summon)`: clone the state, set that summon's `commanded = true`, reset its `action_economy` to default, call `choose(&clone, id, Section::Action, constants)` and take `plan.expected_damage` (0 if none). The engine already runs `command` through `StepRequest::Action` (`engine.rs:298`), so `execute` needs no change.
2. **Summon cast value.** New `summon_plan` path in `plan_for` ahead of the target loop, for an ability whose bound effects (through `engine::bound_cast_effects`, like `top_modifiers`) are all `Effect::Summon`. Targets none. Value = sum over summon effects of `min(count,10) x per_round x weighted_rounds(h, k, true)`, with `h = min(BUFF_HORIZON, rounds_left(actor))`, `k = concentration_keep(actor)` when the spell is concentration, else 1. `per_round` = hypothetical summon: parse `summon.stat_block` into `StatBlock`, clone state, `encounter::add_snapshot`, `encounter::new_combatant(id, name, &block, &actor.side_id)`, set `SummonLink {commanded: true}`, ranges Near to all opponents (both directions), insert in `initiative_order` after the actor, then `choose(..Action)` expected_damage. Skip when `has_calc` (unbound). Soak is unvalued. Expected damage only, no control.
3. **Dismissal as lost value.** Wrap `plan_for` (rename the body `plan_for_inner`): when the ability is a concentration cast (see `breaks_own_concentration`, line ~798) and the actor's `concentration` is Some(spell id) and it holds Active summons with `link.spell_id == that id`, subtract `sum(per_round) x weighted_rounds(h, k, true)` from the plan's score and write it as negative `survival`, adding "dismisses N summons (-X)" to the reason.
4. **Dodge in batch.** `batch.rs take_turn`, branch `None if section == Action`: for an uncommanded `bonus_action` summon, run `StepRequest::Action {action_id: "dodge"}` and log a DECISION line instead of the no-op fallback.
5. `POLICY_VERSION` 13 -> 14 (`tactics.rs:23`). Baselines move only in version fields: edit the policy_version fields in the committed baseline JSON files by hand or with the existing version-only path, no regen (079 regenerates the spell baseline in parallel: expect a merge on those files; keep your edit to version fields). Check `grep -rn "policy_version" data/baseline | head` and tests that pin version 13 (`grep -rn "POLICY_VERSION\|\"policy_version\": 13"`).
6. **Docs.** ADR 0012: add a "Summons (policy v14, ticket 092)" paragraph (command score, cast value, dismissal cost, known soak bias, Dodge = 0, assumes commanded every round, control not valued, one summon evaluated and multiplied by count). Edit only that paragraph. CONTEXT.md only if a term is new. CHANGELOG, engine version bump per repo convention (check `git log -3 --stat` of a prior policy bump such as ticket 022 counter pricing).
7. Tests with `tdd` in `tactics.rs` tests module: command picked when a summon would deal damage; not picked with no summons or when a better bonus plan exists; command value equals the summon's commanded plan damage; summon cast has positive value and is cast over nothing; dismissal subtracts; a concentration spell that dismisses summons loses to the summon's own value in a fixture; a batch fight where an uncommanded summon logs a dodge and a commanded one attacks; policy version is 14. Fixture helpers: `block(...)`, `melee(...)`, the `fight_with_a_summon` pattern in `batch.rs:2600`, and `engine/tests/summon.rs`.

Next steps in order: tests red, implement 1 to 4, bump version, move baseline version fields, ADR, run `nice -n 19 cargo test`, then the council audit (`council-audit`) and the decision report at `.plan/maps/spell-testing/assets/092-batch-policy-for-summons-report.md`, commit, push, PR against `wayfinder/spell-testing-master`, resolution in ticket, Timing close.
Read first: `.plan/maps/spell-testing/tickets/081-summon-and-conjure-spells.md` Resolution, `docs/adr/0026-summoned-combatants.md`, `tactics.rs` lines 223-260, 798-840, 1024-1100, 2169, 2573-2600.
