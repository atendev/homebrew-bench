# A repeating spell gives its caster a Bonus Action that repeats the spell's effects

Ticket 094 of the spell-testing map ([Build repeat spell attacks](../../.plan/maps/spell-testing/tickets/094-build-repeat-spell-attacks.md)) builds the repeat grant that ticket 081 chose. Spiritual Weapon, Arcane Hand, Arcane Sword and Conjure Fey let their caster attack again with a Bonus Action on later turns. Before it, Spiritual Weapon and Arcane Hand carried that as an agent clause, so batch counted only the cast turn. The policy is v16 and the engine 0.1.83.

- **The flag.** A spell entry may carry `repeat: true` (ADR 0014). The spell must be a concentration spell with effects, and its effects must all be `attack` or `saving_throw`, with no delayed effects. The loader refuses any other entry, because the engine ends the grant only when concentration ends and replays only those effects.
- **The grant.** Casting a repeating spell sets a `RepeatGrant {spell_id, level, armed}` on the caster. It is not armed on the cast turn: `finish_turn` arms it, so the first repeat is the caster's next turn. Concentration ending clears it (a new concentration spell, damage, the caster going down). A pre-cast spell (`pre_cast_spell`), or a cast off the caster's own turn, arms it at once.
- **The action.** An armed grant gives the caster a Bonus Action `repeat` (`repeat_ability`) that replays the entry's listed effects bound at the cast level. It scales as the cast did and obeys the entry's target cap, takes no engagement check and no move, and uses no spell slot. It emits a `repeat` event.
- **One target in policy.** The engine takes whatever targets the caller names, up to the cap. The batch policy plays a repeat against one target. Grasping Hand's grapple repeat stays unmodeled, as before.
- **Damage modifier.** Spiritual Weapon's damage modifier is not bound to the repeat, as it was not when the repeat was an agent clause.
- **Credit.** `tally_casts` credits a `repeat` event's damage and control to the cast of the spell, so the spell's per-cast diagnostic and its lift include every repeat. The digest prints `repeat`.
- **Planning.** `repeat_plan` scores the repeat as any attack plan is (expected damage, control and survival at the policy weights, with no engagement or move) and the policy takes it when it beats every other Bonus Action plan. A cast of a repeating spell is valued as its cast-turn effects plus `repeat_gain`: the repeat's score times `repeat_rounds`, the buff horizon cut to the rounds the fight has left and weighted by the chance concentration holds. `dismissal_cost` counts the repeat, so a caster does not drop a repeating spell for a worse one.
- **New entries.** `arcane-sword` (level 7, 4d12 force) and `conjure-fey` (level 6, 3d12 psychic, +1d12 per level above 6) join the set. Conjure Fey's Frightened rider repeats too. The engine has no "until the start of your next turn" duration, so the condition lasts `until_end_of_next_turn`, a slightly longer approximation. Spiritual Weapon and Arcane Hand move to `repeat: true` and lose their repeat agent clause.
- **Policy version.** The batch policy is v16, so the three committed baselines and the standard caster blocks are regenerated.

## Considered options

- **Keep the repeat an agent clause.** Rejected. Batch never played it, so the four spells scored as one cast turn.
- **Make the repeat a summon.** Rejected. These weapons are objects that attack where the caster points. They have no turn, no hit points that matter to the score and no initiative slot (ADR 0026).
- **Repeat on the cast turn.** Rejected. The rule gives the Bonus Action only on later turns, and the cast already used the Bonus Action slot for Spiritual Weapon.

## Amendment: action and area repeats (ticket 143)

Ticket 090 widened the grant and ticket 143 built it. The engine is 0.1.91.

- **`repeat` names its action.** `repeat: "bonus_action" | "action"` replaces `true`, which the loader now refuses with a message naming both values. The four Bonus Action spells migrate to `"bonus_action"`.
- **Area repeats.** A repeated effect may be an `area` whose inner effect is an `attack` or a `saving_throw`. It may not be a zone or a delayed effect. Each repeat picks its targets afresh. Live takes the targets named, as a live cast of that area does.
- **Planning an action repeat.** The repeat is an action plan that competes with the other action plans, and it is not planned as an extra action. An extra action limited to one attack refuses it live, because it is a Magic action. For a cast's value and for `dismissal_cost`, each round is worth the repeat's score less the caster's best plan that spends no slot or limited use and keeps concentration, floored at 0. A Bonus Action repeat keeps the gross score.
- **Entries.** Call Lightning is new (`"action"`, a 5-foot Sphere, Dex save). Sunbeam moves to `repeat: "action"` and drops its repeat clause.
- **Policy version.** Unchanged. No entry that existed before plays differently under the new code, and every entry whose value changed is a fingerprinted input.

Known limit: the netting counts slot-free plans only, so a second leveled spell that keeps concentration is not netted.
