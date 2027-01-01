# The no-action modifier and a condition's `while` modifiers

Ticket 087 of the spell-testing map ([Build the no-action modifier and Stinking Cloud](../../.plan/maps/spell-testing/tickets/087-build-the-no-action-modifier-and-stinking-cloud.md)) builds what ticket 080 chose. The engine is 0.1.87. The policy stays v18 and `RULES_EPOCH` stays 1: no entry or stat block that existed before uses either key, so no existing fight moves.

## Decision

- **The target.** A timed modifier may target `actions` with change `none`. Any other change is refused, and `none` is refused on targets that read a number or a die.
- **What it takes.** Actions, bonus actions and the extra action, including a summon's command and Dodge, Disengage and Escape. Movement, Reactions, concentration and legendary actions are unaffected.
- **`while`.** A condition may list `while: [{target, change}]`. The modifiers land only when the condition does and apply only while the bearer carries that condition from that source. Ending the condition by any route ends them; dead ones are dropped at turn end. The `controlled` target lives only here ([ADR 0038](0038-the-controlled-modifier-and-the-acting-side.md)).
- **Planner.** A condition whose `while` takes actions is worth `max(condition factor, 0.75)` of the target's threat, not the sum. A standalone `actions: none` modifier is worth 0.75 of the bearer's threat per round.
- **Stinking Cloud.** A placed 20-foot Sphere that fires at `start_turn`; a failed CON save gives Poisoned until the end of the current turn with `while: [actions none]`. Heavily Obscured is an agent clause.
- **Forced Dash of a frightened creature** (tickets 162 and 211). Fear puts `while: [actions none]` on its Frightened condition and lasts `until_save` (WIS, tied to concentration). The text allows that save only out of line of sight, which the engine can't test, so it rolls at every turn end: the shortest the text allows, and so a low reading. A text with no save that ends on distance or sight lasts `until_end_of_next_turn`. Leaving melee stays an agent clause.

## Considered options

- Incapacitated: rejected, it also ends concentration and stops Reactions.
- Adding the Poisoned and no-action values: rejected, losing the turn already contains the attack penalty.
