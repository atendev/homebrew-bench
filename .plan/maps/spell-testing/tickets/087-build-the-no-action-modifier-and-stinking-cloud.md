---
id: 087
title: Build the no-action modifier and Stinking Cloud
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: true
---

## Question

Build the timed-modifier target `actions` with change `none` (no action, bonus action or extra action; movement, Reactions and concentration unaffected), the Condition `while` key (modifiers that apply only when the condition lands and end with it), the planner constant 0.75 (a condition and its `while` modifiers take the largest factor, not the sum), and the Stinking Cloud entry (`start_turn`, Poisoned until the end of the current turn with `while: [actions none]`). The loader refuses `none` on any other target.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/no-action-modifier-stinking-cloud`. Audit round: 0 (no council run yet). Compiles (`cargo check --tests` clean) but no tests run yet.

**Done (wip commit):**
- `effect.rs`: `ModifierTarget::Actions`; `ConditionEffect.while_` (serde `while`, `Vec<WhileModifier{target,change}>`); `check_die_target` refuses `actions` with any change but `none`, and `none` on targets where `takes_none()` is false (speed, armor_class, attack_rolls, saving_throws, ability_checks, damage_rolls); `check_dice` walks `while`.
- `encounter.rs`: `ActiveModifier.while_condition: Option<Condition>`; `is_held` (bearer still carries that condition from `source`); `modifiers_on` filters unheld ones.
- `engine/resolve.rs`: a landed condition pushes its `while` modifiers (Duration::Permanent, `while_condition` set). Test literals fixed. `started_round: state.round, while_condition: None,` in resolve.rs TimedModifier push is on one line: reformat.

**Left, in order:**
1. `pre_cast.rs` `harmful()`: add `ModifierTarget::Actions` beside Reactions.
2. Engine gating: helper `no_actions(state, id)` (any `modifiers_on` target `Actions`). Refuse in `engine.rs` use_action for Action/Bonus sections and extra (make `extra_action_grant` return None), `disengage`, `escape`, and `summoned.rs` command/dodge. Reactions untouched. Prune orphan while-modifiers at turn ticks (engine/duration.rs) so they don't pile up.
3. Tactics: `choose` (tactics.rs:145) returns None for Action/Bonus/Extra when no_actions; `choose_escape` too. `value.rs` `Effect::Condition`: factor = max(condition_factor, 0.75 for a `while` `actions none`) via a new constant (`NO_ACTION_FACTOR = 0.75` in constants.rs). Decided: no POLICY_VERSION bump (no existing row's outcome moves; a bump stales every row, a 46 min full regen needing user's say-so). Note in report.
4. Stinking Cloud entry in `data/spells/effects.json`: level 3, concentration, `zone` {area sphere radius 20, origin target_point, on [start_turn], effect saving_throw con dc 0, on_failure condition poisoned duration until_end_of_turn, `while: [{target: actions, change: none}]`}, agent_clause: Heavily Obscured. Check `scripts/check-spell-effects.py` and `bench-core/src/spell.rs` tests list.
5. Tests (tdd): loader refusals, gating, while ends with condition (escape/expiry/damage), immune creature loses nothing, planner 0.75 vs Poisoned 0.25, planner max-not-sum.
6. Engine 0.1.87 (workspace Cargo.toml), CHANGELOG, CONTEXT.md terms (no-action modifier, `while`), ADR note, `.agents/skills` spell docs if they list targets.
7. `nice -n 19 cargo test`, `scripts/slow-tests.sh`, then `bench baseline status`, regen stale rows via `scripts/regen.sh generate` (threads 4), deslop, council audit (5 rounds max), report to `.plan/maps/spell-testing/assets/087-...-report.md`, Timing close, resolution.

Read first: effect.rs (ModifierTarget, ConditionEffect, check_die_target), encounter.rs modifiers_on, engine.rs ~330-430 and ~490-590, tactics.rs 140-262, tactics/value.rs 74, tactics/read.rs:259.
