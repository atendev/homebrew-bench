# The `controlled` modifier and the acting side

Ticket 261 of the spell-testing map ([Build the controlled modifier and the Dominates](../../.plan/maps/spell-testing/tickets/261-build-the-controlled-modifier-and-the-dominates.md)) builds what ticket 206 chose for Dominate Beast, Person and Monster.

## Decision

- **The target.** `controlled`, change `none`, written only in a condition's `while` ([ADR 0034](0034-no-action-modifier-and-while.md)), so it ends with the condition. A `timed_modifier` with it is refused. The newest control wins, and an older one resumes if it still stands.
- **Acting side.** On the bearer's own turn it acts for the controller's side. At any other time, and for everyone else, it is its own `side_id`, which never changes. One helper answers it, and only the acting path reads it: targeting, areas, retargeting, close combat, the random behavior draw, the counter window and the planner's valuations. Fight end, casualties, auras, initiative, summons, zones and concentration stay on `side_id`.
- **Its turn in batch.** It attacks its former allies with the policy's usual strikes, saves and areas, limited-use ones included. It uses no heal, buff or summon, moves no zone and starts no concentration. With none in reach it closes on the nearest. With none standing it does nothing. A control that ends mid-turn drops the rest of the turn, though an action already resolving finishes.
- **Off its turn in batch.** No reaction and no legendary action, and neither side makes an Opportunity Attack on it. These are policy rules: live still allows the Reaction the controller pays for, and refuses no Opportunity Attack for sides when either end is controlled.
- **Ending.** The creature's engagements with its own side are cleared, unless an older control still holds it.
- **Planner.** Landing it is worth the hold chance times the target's threat (prevented) plus its best expected damage on a former ally it can reach or shoot. A controlled creature has all its threat removed, and waking it also costs that damage.
- **Live.** The controller states an order and the bearer's turn is run with normal commands. The digest names the controller and the spell under `controlled_by`.

## Considered options

- `while: actions none`: rejected, live would refuse the very actions the caster orders, and it measures near zero.
- Changing `side_id`: rejected, it breaks fight end, casualties and reports.

## Consequences

- No rules vintage step: no old save holds the key. No policy version bump. The `control` feature epoch starts at 0 (ADR 0036).
- Batch results overstate control where former allies would free the creature, and understate it where the caster would pay for its Reaction or order it to harm itself.
