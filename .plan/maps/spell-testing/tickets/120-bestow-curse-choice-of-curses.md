---
id: 120
title: Bestow Curse choice among four curses
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Is a choice among four curses, as Bestow Curse offers, worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). The piece is missing from the vocabulary; Bestow Curse was left out of the six modelled spells and a test pins its absence.

From 117: the shape is `choose_one`; ask only whether each curse can be expressed. Any build ticket this creates is blocked by [158](158-build-choose-one-effects.md).

## Resolution

**Yes.** Bestow Curse is modelled in full with 117's `choose_one`. Curse 1 needs nothing new. The other three need four small pieces: `attack_rolls_against_source`, `spell_damage` on a mark, a **turn-start modifier**, and the **forced Dodge**. Resolved in auto mode: a grilling subagent answered two rounds. Decision report: [../assets/120-bestow-curse-choice-of-curses-report.md](../assets/120-bestow-curse-choice-of-curses-report.md).

Why add them: "Disadvantage on attacks against you", "extra damage whenever you damage it" and "at the start of each of its turns it must save or..." recur in homebrew. Batch takes the best option, so an entry with some curses missing would read the spell low.

**Entry.** `concentration: true`, `casting_time: action`, `target_count: 1`, one Wisdom save with no damage and no repeat save. Its `on_failure` holds one `choose_one` with nine flat options, in this order because ties go to the first listed. Every instance has duration `concentration` and `source_ability: bestow-curse`.

| Option | Effects |
| --- | --- |
| `str_curse`, `dex_curse`, `con_curse`, `int_curse`, `wis_curse`, `cha_curse` | Disadvantage on `saving_throws {ability}` and on `ability_checks {ability}` (existing) |
| `attack_curse` | `attack_rolls_against_source`, `disadvantage` |
| `dodge_curse` | a turn-start modifier: Wisdom save, `on_failure: [forced_dodge]` |
| `damage_curse` | `extra_damage {dice: 1d8, type: necrotic, from: source, attack: any, spell_damage: true}` |

**`attack_rolls_against_source`.** A new unit modifier target, change `advantage` or `disadvantage` only. It sits on the cursed creature and is read when the bearer attacks the modifier's source. Worth: the bearer's own expected attack damage against the caster x `AC_POINT_VALUE` x `ATTACK_DISADVANTAGE_POINTS` per round, as survival, and only when the caster is the bearer's top `ranked_opponents` entry; otherwise 0. `incoming_rolls` sums every opponent, so the build needs a version for one attacker.

**`spell_damage: true` on `extra_damage`.** Default false, and refused with `from: bearer`. The mark also fires when its source's spell damages the bearer without an attack roll.

- An attack-roll hit carries it once, as now. Other spell damage carries it once per target per resolution: one cast, one repeat, one zone moment, one delayed effect, one repeat-save tick. Magic Missile's darts add one 1d8.
- It needs damage above 0 after halving and `adjust_damage`. Attack hits keep ADR 0031's rule. The rider's own dice are not halved by a passed save, double only on a crit, and never trigger the rider again.
- A save that no spell makes, such as a breath weapon, never triggers it. `state.by_spell` is not set in `engine/repeat_save.rs`, so the stored repeat damage must record that a spell made it.
- Worth: `mark_per_round` adds, per resolution of the caster's best Action, the chance its non-attack spell damage is above 0 (1 for half on success) x the rider average.
- A `from: source` mark that a cast lands with the Action drops the first term of `weighted_rounds`, since the caster's hits start next turn. The fact is passed in; `rider_value` and Bonus Action marks (Hex, Hunter's Mark) score as before, with a test.

**Turn-start modifier.** A new unit target `turn_start` (change `none`) with a sibling list `on_turn_start: [effects]` on `TimedModifier`, next to `on_end`. Either one without the other is refused. (`ModifierTarget` derives `Eq` and `Effect` does not, so the list can't sit in the target.)

- It fires at the start of each of the bearer's turns with the modifier's source as actor, after the economy reset, `start_of_turn`, recharge and death saves, and before `zone::fire_turn(StartTurn)`. It never fires on a bearer that isn't Active. The bearer's turn-start modifiers are collected first and each is rechecked before it fires.
- `on_turn_start` allows only `saving_throw`, `damage`, `condition`, `timed_modifier`, `heal`, `temp_hp` and `forced_dodge`, nested lists included. A nested `turn_start` is refused, as is `turn_start` in `while` or a `roll_modifier`.
- The DC is fixed when the modifier lands. The instance records whether a spell made it, and `by_spell` is set from that.
- A passed save leaves the modifier in place. Live mode takes the roll by the path a zone's `start_turn` save uses, with no new prompt.
- Worth: the listed effects through the existing valuation. Damage, healing, `forced_dodge` and effects that end within the round count per round over the buff horizon; anything that lasts longer counts once. Total damage is capped at the bearer's Hit Points.

**Forced Dodge (`forced_dodge`).** Allowed only inside `on_turn_start`. The bearer's Action is spent. Its Bonus Action, movement, Reactions, legendary actions and a Haste extra action stay. Until its next turn starts, attacks against it have Disadvantage if it sees the attacker (`sees(bearer, attacker)`) and its Dexterity saves have Advantage. The benefit is lost while it is Incapacitated or its Speed is 0. A bearer that can't take actions doesn't Dodge and gets nothing. It is stored as one dodging state. A live Action or Escape after it is refused with a message that names the forced Dodge. Worth per round: P(fail) x (`NO_ACTION_FACTOR` x threat - the benefit), floored at 0, where the benefit is our side's expected attack damage on the bearer x `AC_POINT_VALUE` x `ATTACK_DISADVANTAGE_POINTS` plus its Dexterity save damage x `SAVE_ADVANTAGE_VALUE`.

**Upcast.** `upcast_clause` text only. At level 5+ the engine still ties up the caster's concentration, so upcasts read low. Rejected: a `concentration_until_slot` key for one SRD spell.

**Known limits.** Saves that only impose conditions are worth 0 to an ability curse, and so is breaking a caster's concentration with `con_curse`. The bearer may switch targets after `attack_curse` lands. The Dodge's cost is overcharged when the party attacks someone else. Touch range is not modelled, as for Inflict Wounds.

**Records.** `CONTEXT.md` gains **Turn-start modifier** and **Forced Dodge** now. No new ADR. Build 1 amends ADR 0031 ("saves and areas never do", unless `spell_damage`), ADR 0005 and ADR 0012, plus the Damage rider and Mark entries. Build 2 amends ADR 0005 and ADR 0012. Both add their keys to the intake text.

**Tickets to add** (the master numbers them). All are blocked by [158](158-build-choose-one-effects.md).

1. **Build source-only attack Disadvantage and spell-damage marks**: task, AFK.
2. **Build turn-start modifiers and the forced Dodge**: task, AFK.
3. **Build Bestow Curse entry**: task, AFK, regen, also blocked by 1 and 2. It adds the entry with all nine options, takes `bestow-curse` out of the absence test (`bench-core/src/spell/tests.rs:532`) and regenerates only the Bestow Curse rows.
4. **Dodge as an action any creature can take**: grilling, blocked by 2. Should an uncommanded summon's Dodge gain the benefit, and may any creature choose to Dodge? It moves summon rows and needs a `RULES_EPOCH` bump.

Builds 1 and 2 edit no entry, so they regenerate nothing and leave `POLICY_VERSION` and `RULES_EPOCH` alone (ADR 0034's precedent). Each checks that with `bench baseline status` and `bench baseline verify --sample N`, and stops and asks if either shows a moved row.

## Handoff

- Branch `t3/bestow-curse-choice-auto`; the `wip:` commit that adds this section.
- Done: grilling, two rounds, no questions left. Resolution above, decision report and the two `CONTEXT.md` entries are drafted. No code changes; this ticket builds nothing.
- Audit: no council round run yet. Last round number 0, no seat verdicts, no open problems.
- Left, in order:
  1. Run `deslop` on the diff against `origin/wayfinder/spell-testing-master` (docs only).
  2. Run `council-audit` from round 1 on this Resolution, up to five rounds.
  3. Add the verdict and any declined problems to the report.
  4. Run the Timing close, delete this section, set `status: closed` and `claimed: false`, commit.
  5. Push, open a PR against `wayfinder/spell-testing-master`, link it, return DONE with the four surfaced tickets. Leave `map.md` alone and start no CI.
- Read first: this ticket, the report, 117's Resolution, ADR 0031, `bench-core/src/tactics/value.rs:440-619`, `bench-core/src/engine.rs:1000-1030`.
