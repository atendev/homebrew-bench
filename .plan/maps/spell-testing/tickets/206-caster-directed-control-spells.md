---
id: 206
title: Caster-directed control spells
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T18:51:38Z
---

## Question

How should the engine run control spells where the caster picks the target's action (Dominate Beast, Compulsion, Command), unlike Confusion's random table?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [083 Confusion random behavior](083-confusion-random-behavior.md), and [097 Build behavior tables and Confusion](097-build-behavior-tables-and-confusion.md) for the behavior table that now exists.
- From [162](162-forced-dash-of-a-frightened-creature.md): Command's Flee and Halt stay here; `while` or a plain `actions: none` for one turn is available to them.

## Answer

**Each spell is built from what its text does to the target's turn. There is no shared order menu.** Command is one lost turn, built from parts the engine has. Dominate gets a new modifier target, `controlled`: batch plays the target's turn for the caster's side. Compulsion's forced move stays an agent clause. Resolved in auto mode: an opus grilling subagent decided 23 questions in two rounds. Report: [206 report](../assets/206-caster-directed-control-spells-report.md), probe: [script](../assets/206-probe.py).

**Facts the decisions rest on.**

- Only the batch planner reads Charmed (worth 0.5 of threat). In batch, a dominated creature attacks the party as usual.
- `command` gives only Prone today. The headline rows of Command and both Dominates read "never cast". The Dominates also lack their creature type limits.
- In live, a creature can already move to and attack its own side (tested: one ogre hit another). Same-side Opportunity Attacks are refused.
- 162 rejected a behavior table with one behavior, and 083 keeps the table for random effects.

### Command

One WIS save. Its `on_failure` holds a `choose_one` with five options, in this order:

| Option | Lands | Live adds |
|---|---|---|
| `halt` | `actions: none` and Speed 0, both `until_end_of_next_turn` | nothing |
| `grovel` | the same two, plus a `turn_start` modifier (`until_end_of_next_turn`) that lands Prone `until_start_of_next_turn` | nothing |
| `drop` | the same as `halt` | the target drops what it holds |
| `approach` | `actions: none` only | move the target toward the caster |
| `flee` | `actions: none` only | move the target away; Opportunity Attacks apply |

- **Order.** The planner takes the first option on a tie. The text's own order would make batch pick Approach, which leaves the target free to move. So `halt` comes first, and the entry's `notes` say why. Batch picks only `halt` or `grovel`.
- **Prone** lands as the target's turn starts and ends as its following turn starts, which stands for getting up. A fight log shows this. Standing up costs no movement here, a small understatement.
- **Upcast** stays one more target per slot level.
- **Known limits,** for `notes`: `approach` takes the action even when the target stops short of 5 feet; batch never flees, so it misses the Opportunity Attacks.
- **Legendary casts.** `choose_one` is refused on legendary actions. Mummy Lord's Dread Command and the Vampire's Beguile cast Command that way, but both are unmodeled today. Whoever imports one settles it then.

Measured, win lift in points, 300 fights per panel member, engine 0.1.135:

| Party level (cast level) | Today | Halt only | Five options |
|---|---|---|---|
| 1 (1) | never cast | +5.1 [+3.6, +6.7] | +6.1 [+4.6, +7.7] |
| 3 (2) | +0.7 [+0.2, +1.2] | +3.6 [+2.3, +4.9] | +3.6 [+2.1, +5.0] |
| 5 (3) | -0.1 [-0.3, +0.2] | +2.4 [+1.2, +3.5] | +5.4 [+3.7, +7.0] |
| 7 (4) | +0.1 [-0.3, +0.4] | +1.3 [+0.5, +2.1] | +1.1 [+0.1, +2.1] |

From party level 9 every shape in this table is within a point of zero.

### Dominate: the `controlled` target

A unit `ModifierTarget`, change `none`, written in the Charmed condition's `while`, so it ends with the condition. If control ends in the middle of the bearer's turn (it takes damage and saves), the acting side flips at once, and batch drops the rest of its plan and ends its turn.

1. **Acting side.** On the bearer's own turn, its acting side is the source's side. At any other time, and for everyone else, it is its own `side_id`, which never changes. One helper answers this. Every side comparison on the acting path reads it: `opponents` and `allies` in `tactics.rs`, `retarget_if_down`, `in_close_combat`, the random draw in `behavior.rs`, the spell-cast reaction window in `engine/reaction.rs` (so its former allies may counter a spell it casts, and the caster's side does not), and the comparisons in the planner's `value`, `zone`, `threat`, `hold` and `turn_start` files. The build greps `side_id` and sorts every hit into one group or the other. Fight end, casualties, auras, initiative, and the bearer's own summons, zones and concentration stay on `side_id`.
2. **Its turn in batch.** It attacks its former allies with the policy's usual choice of strikes, saves and areas, limited-use ones included. It uses no heal, buff or summon, and starts no concentration. If none is in reach, it moves toward the nearest one. With none standing, it takes no action and does not move.
3. **Off its turn in batch.** It takes no reaction and no legendary action. This is a policy rule, not a `reactions: none` modifier, because live must still allow the Reaction the caster can pay for. The caster's side makes no Opportunity Attack on it, because damage gives it a new save.
4. **Others.** Its former allies ignore it. The caster's side still sees an opponent, ranks it last, and attacks it when nothing else is able, as 176 says. A fight against one dominated creature therefore goes on, and must be tested to end.
5. **Planner.** Landing it is worth the hold chance times the sum of its threat (prevented) and its best expected damage on its next turn against a former ally it can reach or shoot (0 if there is none). Both terms use the horizon other held conditions use. A creature already controlled has 1.0 of its threat removed, and 176's wake cost adds the damage it would deal its own side while a former ally stands.
6. **Two controllers.** The newest wins, and the older resumes if it still stands.
7. **Engagements.** When control ends by any route, the engine clears the bearer's same-side engagements on both sides, from the one place where conditions end. It does not while an older control still holds the bearer.
8. **Live.** The engine refuses nothing. The digest names the controller and the source spell. On its turn the caster's controller states an order: the user for a PC caster, the agent for a monster. The bearer's turn is then run with normal commands that follow it. A dominated PC's user picks the details and rolls. With no order, the bearer's usual controller runs it, protecting itself. A Reaction the caster pays for is an agent clause.
9. **Entries.** `dominate-person` gets the Humanoid limit and `dominate-beast` is added with the Beast limit; `dominate-monster` has none. All three use 173's damage-triggered save and `advantage: "fighting"` on the first save.
10. **Known bias,** for `notes`. Overstated: former allies neither attack it nor try to free it. Understated: no Reaction the caster pays for, and no orders to harm itself. Direction unclear: it takes none of its own reactions or legendary actions, and the caster's side declines Opportunity Attacks on it.

**Advantage on the save.** The Dominates and both Charm spells give Advantage "if you or your allies are fighting it". That is a clause the engine ignores, and it would inflate every Dominate result. A saving throw gets `advantage: "fighting"`: the target rolls with Advantage when its `side_id` differs from the source's. It covers the first save only, not the repeat save on damage. It combines with other Advantage and Disadvantage as usual, shows on the cast card, and is left out of the file when absent. The planner's fail chance reads it. Live uses an override for a creature that has not joined the fight.

**Why not something cheaper.** `while: actions none` would make the engine refuse the very actions the caster orders in live. It also measures near zero (level 4, no type limit, 100 fights per member: +0.3 [-0.5, +1.2], 97 casts in 1200 fights). Changing `side_id` would break fight end, casualties and reports.

### Compulsion

Charmed with `until_save {wis, concentration: true}` on each chosen creature within 30 feet. The Bonus Action and the forced move are agent clauses. The `notes` say:

- the turn-end save assumes the caster spends the Bonus Action every turn;
- in batch the target acts freely, so the spell reads low. Bounds at level 4, 100 fights per member: Charmed only -0.5 [-1.3, +0.3], Speed 0 as well -0.3 [-1.1, +0.4], no actions either +1.1 [0.0, +2.2];
- the planner still prices Charmed at 0.5, so batch may cast it for nothing.

Speed 0 was rejected because the live forced move needs that Speed, and every shape measures near zero.

### Homebrew intake

The agent flags each of these readings as inferred, and the user confirms it.

- The caster orders the target's whole turn: `controlled`.
- A fixed order that costs the turn: `actions: none` for one turn.
- A menu picked once, at the cast: `choose_one`. A menu picked again each turn is refused, or its orders become a clause.
- Forced movement in a direction: an agent clause.
- A fixed order to attack ("attacks its nearest ally"): not `controlled`; a clause, or refused.
- Free-form requests such as Suggestion: as today.

### Records

The Dominate build writes a new short ADR for `controlled`, cross-linked from ADR 0034, and the CONTEXT.md term **Controlled** (kept apart from **Commanded**, which is about summons). No vintage step, because no old save holds the new keys, and the committed replay tests must stay green. The policy version stays as it is: raising it would stale every row, and only fights that use these keys can move. Each key the planner reads gets a feature epoch at 0 instead (ADR 0036). An unfinished save that cast one of these spells can diverge on replay, as in 162.

### Tickets to add

The master numbers them; this session leaves `map.md` alone.

1. **Build the Command and Compulsion entries**: task, AFK, regen, not blocked. Data only, with the notes, live text and intake lines above. Tests: each option lands what the table says; batch picks only `halt` or `grovel`; Prone starts and ends as stated; an upcast hits one more target; a Compulsion target saves at its turn end.
2. **Build save Advantage while fighting**: task, AFK, regen, not blocked. `advantage: "fighting"` on `saving_throw`, read by the roll and the planner, on `charm-person`, `charm-monster`, `dominate-person` and `dominate-monster`, whose clause goes. `dominate-beast` gets it in ticket 3.
3. **Build the `controlled` modifier and the Dominates**: task, AFK, regen, blocked by 2. Points 1 to 10. Tests both ways round (a PC controls a monster, a monster controls a PC), a downed target mid-Multiattack, no legendary action or reaction, a lone controlled creature (the fight ends before the round cap), a former ally out of reach, control ending mid-round, and two controllers. The standard caster knows the Dominates from party level 13, so curve rows there go stale as well as spell rows. Regenerate only what `bench baseline status` names, then run `bench baseline verify --sample 40 --threads 4`. If a row that uses none of the new keys moves, stop: the change is not confined, and a full regen needs the user's say-so. If a Dominate's whole lift interval lies above that of the best measured SRD spell of its level, investigate before accepting the row. Count casts only over fights that hold a legal target. If the Dominates are cast in under 5% of those, record it and leave the planner alone. Dominate Person's headline (party level 9) has no Humanoid on its panel, so "never cast" is the honest reading there.
4. **Should Charmed stop its bearer from attacking the charmer?**: grilling, not blocked. The rule says it does; neither live nor batch follows it.
