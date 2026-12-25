# Batch mode

Batch mode turns pasted homebrew into a stat block, settles every ability the engine cannot run, fights the monster against a party at each level, and reports the numbers beside the CR baseline curve. Work the four steps in order. Each ends on a check; finish it before you move on.

## 1. Intake

Convert the pasted text into one stat block JSON file.

- Read the schema with `bench schema monster`. To copy the shape of an attack, save, or multiattack, open a similar SRD fixture: `bench fixture list`, then `bench fixture show <id>`.
- Leave `default_resolution` off every homebrew ability, and delete it from anything you copy out of a fixture. It holds the SRD import's default. With it set, `bench batch` runs without refusing the ability (it reports a `skipped` finding, or an SRD default for `neutral` and `base_form`), so the user never gets to rule on it in step 2.
- Set `source` to `homebrew` and put the user's text verbatim in `pasted_source`. Give the block a kebab-case `id`, and give each ability a kebab-case `id` unique within the block.
- Classify every trait, action, bonus action, reaction and legendary action by `kind`:
  - `modeled` when the closed effect vocabulary in the schema expresses all of it.
  - `partly_modeled` when effects cover part of it. Put each sentence the effects cannot express in `agent_clauses`, verbatim.
  - `inert` when it has no combat effect, such as a language trait.
  - `unmodeled` when no effect fits. Keep the text in `desc` and leave `effects` empty.
- Encode a "While in sunlight" or "While in Bright Light" trait as `roll_modifier` effects on that trait, one per roll kind it names: `{"roll_modifier": {"lighting": "sunlight", "disposition": "disadvantage", "target": "attack_rolls"}}`, with `{"saving_throws": {"ability": null}}` or `{"ability_checks": {"ability": null}}` as the target for saves and checks. A `roll_modifier` is a trait effect only; in an action, inside an attack or area, or keyed to `unspecified` it fails validation. A "while in Dim Light" trait is keyed to `dim_light`. "While in Dim Light or Darkness" is keyed to `dim_light` too, since `darkness` meets a `dim_light` key. A trait that works only in Dim Light, not Darkness, still needs that limit in `agent_clauses`, because `dim_light` is on under `darkness`. Any other sentence in the trait goes in `agent_clauses`.
- Encode a condition the target must already have (the Sea Hag's "one Frightened creature") as `"target_has": {"any_of": ["frightened"]}` on the saving throw, with `"from_actor": true` when the monster must have caused it, and "drops to 0 Hit Points" as `drop_to_zero` in that save's `on_failure` or a Hit Point band, "is sent to another plane and can't come back" as `vanishes` there (`dies` is for an instant kill). Write the key whenever the text states the requirement, and warn the user when nothing in the block lands the condition: batch then never uses the ability, and live `bench action` refuses it.
- A `timed_modifier` lands on the target the effect resolves against, so a rider under an attack's `on_hit` or a save's `on_failure` ("the target's Speed is halved") changes that target. A modifier on the creature itself, such as "adds 3 to its AC" on a reaction or a self-buff, needs `"bearer": "self"`. A top-level modifier without `"bearer": "self"` needs a target when the ability is used. `bench schema validate` warns about each top-level modifier with no `bearer`, except one with `"duration": "triggering_attack"`; set `"self"` or `"target"` explicitly. Add `"ends_on_damage": true` when the text ends it once the creature takes damage.
- "The creature can use its action to make a Strength (Athletics) or Dexterity (Acrobatics) check against the spell save DC to end the condition on itself" maps to an `escape` key on the condition effect: `{"check": "strength_athletics" | "dexterity_acrobatics" | "best", "dc": "spell"}`. `dc: spell` is valid only under a save's `on_failure`; use `{"fixed": N}` anywhere else. It ends only that creature's own condition. An ability check other than those two, or a check that ends a condition on someone else, stays unmodeled.
- A `teleport` moves the creature using the ability by default ("teleports up to 40 feet"). Add `"subject": "target"` when the text teleports the target ("the target is teleported 30 feet"), under an attack's `on_hit`, a save's `on_failure`, or at the top level of an ability used with targets. Batch scores only a `self` teleport.
- A reaction whose text answers an enemy casting a spell gets `trigger: {spell_cast: {caster: enemy}}`. When the text says "within N feet" of the reaction's owner, copy N into `within_feet`: `{spell_cast: {caster: enemy, within_feet: 5}}`. "A creature you can see within 5 feet" also gets 5, and sight stays unread. "Adjacent" or "touching you" gets 5. Text with no distance leaves the key out, and the agent never writes 0, which the loader refuses. The engine reads 5 or less as engaged with the caster and any longer value as anywhere, so a 5-foot reaction opens a window only against a caster it is engaged with. Refuse as unmodelable any shape measured from somewhere else, such as "casts a spell targeting an ally within 5 feet of you", or an ally's cast, and say so in the summary under the never-a-default rule.
- Durations on a monster's ability that say "until the end of its next turn" about the using creature, or "until the end of your next turn" about an effect on another creature, are `until_end_of_source_next_turn`; "until the end of your turn" said of another creature is `until_end_of_source_turn`. Choose by who the text names: "your" or the using creature's name means a source unit, and "its" or "the target's" said of the bearer means the bearer unit (`until_end_of_next_turn`, `until_end_of_turn`).
- "Disadvantage on attack rolls against you" laid on a target is a `timed_modifier` with target `"attack_rolls_against_source"` and change `disadvantage` (or `advantage`); it reads only the bearer's attacks on whoever laid it.
- "At the start of each of its turns, it must..." (Bestow Curse) is a `timed_modifier` with target `turn_start`, change `none`, and the effects in `on_turn_start` (`saving_throw`, `damage`, `condition`, `timed_modifier`, `heal`, `temp_hp`, `forced_dodge`). `"forced_dodge"`, only inside that list, makes the target take the Dodge action instead of its Action.
- Extra damage whenever the user damages the target, by attack or by spell (Bestow Curse), is a `timed_modifier` with target `{"extra_damage": {"dice": "1d8", "type": "necrotic", "from": "source", "spell_damage": true}}` and change `none`. Without `spell_damage` only attack-roll hits carry it.
- "Gains an additional action" maps to a `timed_modifier` with target `{"extra_action": {"only": [...]}}` and change `none`. List the uses the text allows, `one_attack` (one attack only) and `disengage`; leave `only` empty when the action is unrestricted, and put other allowed uses (Dash, Hide, Utilize) in `agent_clauses`. Effects that happen when the modifier ends ("when the effect ends, the target is Incapacitated until the end of its next turn") go in the modifier's `on_end` list; they land on the bearer, and `until_end_of_next_turn` is the duration for "until the end of its next turn" (`until_end_of_turn` for "until the end of its turn").
- "Can't take an action or a Bonus Action" is a `timed_modifier` with target `"actions"` and change `none` (Reactions and movement stay). When it lasts only while a condition does, list it in the condition's `while` instead: `"while": [{"target": "actions", "change": "none"}]`.
- A trait that acts on creatures near the monster at a moment of a turn (Stench, a fear aura, a fire aura) is a `zone` effect on that `traits` entry: `{zone: {area: {emanation: {radius: 20}}, origin: "self_", on: ["start_turn"], effect: {...}}}`, with no `duration` and no `usage`. Pick the moment from the text:

  | Text | Moment |
  | --- | --- |
  | "starts its turn in/within" | `start_turn` |
  | "ends its turn in/within" | `end_turn` |
  | "enters ... for the first time on a turn" | `enter` |
  | "at the start of each of the monster's turns" | `source_start_turn` |
  | "at the end of each of the monster's turns" | `source_end_turn` |

  "Any enemy" and "of its choice" take `spares: "chosen"`; "any creature" takes none. "While it doesn't have the Incapacitated condition" takes `while_able: true`; "that can see it" takes `needs_sight: true`. A condition that lasts "until the start of its next turn" is `until_start_of_next_turn`. "A creature that succeeds is immune" is `immunity_after_success: true` on the aura's own saving throw. The same key goes on one saving throw of an ability the monster uses (a direct effect, an area's effect or an attack's `on_hit`), for "a creature that succeeds is immune for 24 hours"; put everything the text bars on that save. Immunity for a shorter time, or gained without a success, stays an agent clause. An aura an action switches on stays an agent clause. The trait is `partly_modeled` only when a clause is left over.
- "Sees invisible creatures" and "can see Invisible creatures" trait text maps to the trait effect `"see_invisible"`. Truesight already covers it, so don't add both.
- A "Magic Resistance" trait is the trait effect `{"magic_resistance": {"saves": "advantage"}}`. Greater Magic Resistance (automatic success, spell attack rolls miss) is `{"magic_resistance": {"saves": "succeed", "spell_attacks_miss": true}}`; keep the rest of its text, such as what magic can't observe, as an agent clause. It goes once per stat block, on a `traits` entry with no `usage`.
- A "Legendary Resistance (N/Day)" trait is the trait effect `{"legendary_resistance": {}}` with `"usage": {"per_day": {"uses": N}}`, once per stat block, in `traits`. Take the number outside the lair; a lair's higher count is set in live play. A cost on using it ("takes 20 damage when it does") stays an agent clause.
- Put `magical_effect: true` on an ability or a stat block aura only when its text says it is magical ("a magical breath", "this magical aura"). A spell it casts is magical already, and a dragon's breath is not.
- Add an `intake_flags` entry (`path` plus `note`) for every ambiguous or non-standard phrase, and for every number that disagrees with the rest of the block: a to-hit that does not match the ability modifier plus proficiency bonus, average damage that does not match its dice, a save DC off 8 + modifier + proficiency bonus, a recharge with no die range.
- Save the file where the user wants it. Unless they say otherwise, use `./.bench/monsters/<id>.json`; this is a convention of this skill, and `bench` reads only the path you pass it. Check the file with `bench schema validate <file>` until it passes.

Done when the file validates and you have shown the user the classification table (ability, kind, agent clauses) and every intake flag, and they have confirmed or corrected them.

## 2. Assumptions

`bench batch` refuses a monster while any `unmodeled` ability or any ability with `agent_clauses` lacks a resolution. Walk each one with the user and record one of these:

- **Model it.** If the user's reading fits the effect vocabulary, rewrite the ability as effects, set its `kind` to `modeled`, empty its `agent_clauses`, and revalidate. `bench batch` decides what to refuse from `kind` and `agent_clauses`, so an ability left `unmodeled` stays refused even with effects. Only effects change the numbers.
- **Ignore it.** Record `abilities.<id>` with the value `ignored`.
- **Assume an outcome.** Record `abilities.<id>` with a short value naming the reading, such as `"once per fight, no extra damage"`.

The engine never reads an assumption's value. It only stops the refusal and puts the value in the report. The fights still run whatever `effects` the ability has, so an `unmodeled` ability is left out entirely, and a `partly_modeled` ability runs its effects and leaves out only its `agent_clauses`. Tell the user exactly which text the numbers leave out.

An assumption resolves only what the engine can't play. `bench batch` refuses `abilities.<id>` for a `modeled` or `inert` ability, or a `partly_modeled` one with no `agent_clauses`, and for an id the monster lacks. To fight without a modeled ability, edit a copy of the stat block. `bench batch --test-spell` refuses every `abilities.` path, since spell lift fights the fixed panel.

Write the list to an assumptions file, one object per assumption:

```json
[
  { "path": "abilities.swallow", "value": "ignored", "reason": "User: swallow rarely fires before the fight ends" }
]
```

Pass it with `--assumptions <file>`. A one-off can use `--assume abilities.<id>=ignored --assume-reason "<why>"` instead. `policy.<constant>` paths tune the batch tactics policy; change them only when the user asks.

The batch tactics policy (v20) plays repeating spells (Spiritual Weapon, Arcane Hand, Arcane Sword, Conjure Fey: a cast is worth its cast-turn effects plus the repeat's value per round over the buff horizon, and the repeat Bonus Action is taken on later turns when it beats every other Bonus Action plan, its damage credited to the cast), plays zones (a cast is worth, summed over its zones, its `appear` value plus its net trigger value over the buff horizon, caster-turn moments counted on the turns they fire, so later turns are worth nothing, and `break_concentration` is worth nothing; an aura counts the foes near enough to close with and nothing when all are far, and a caster never recasts a zone it holds or holds two concentration zones) and plays summons: a summon cast is worth the damage its summons deal per round over the buff horizon, the command Bonus Action the damage its summons deal if commanded, and a concentration cast that would dismiss summons or end a held repeat loses their value (soak and control unvalued). It fills a capped spell's targets up to its cap, skips a target a spell's creature-type limit rules out (Hold Person reaches only humanoids, Hold Monster any creature but Undead), and takes reactions. It takes Shield or Parry only when the reaction turns a hit into a miss, and an Opportunity Attack only when the attack is worth more than the hit reaction it would give up. It counters a spell only when the chance the counter lands (the caster fails the Constitution save) times the cast's damage, healing, control and buffs is worth more than the hit reaction it would give up plus the counter's resource cost, so it never counters a cast worth nothing. Any other spell-cast reaction, such as a damage reaction, is priced too: its other effects (damage, conditions, a cast, a heal that counts against it) land on the casting enemy and add an effects term E, so a Counterspell with a rider adds E, a cheaper rider no longer hides a Counterspell, and a reaction with E above zero can be taken even against a cast worth nothing. The reactor takes the option with the best net, and never one the engine would refuse. When the counter spends a use from a per-day pool shared with Shield and the pool would run short before the fight ends, it pays the Shield reserve again as a `use` term. A revive of a downed ally the caster can cast again is valued at one round of the revived ally, not the whole revive. Its reason line shows each term, such as `mage: Counterspell on wizard's shatter (expected 6.2 = 9.5 × 0.65 + effects 0.0 > reserve 2.0 + use 0.0 + cost 0.0)`, which always shows `+ effects`, with `revive 1 round` after the spell name when the redo rule applied. Each decision prints a reason line in the fight log, such as `knight: Parry (19 vs AC 18+2 turns the hit into a miss)` or `standard-caster-05: holds its reaction (24 vs AC 12+5 still hits)`. Riposte's extra attack stays an agent clause, so batch never makes it, and a monster with Riposte may read a little weaker than it plays. Tell the user when the monster has it. The policy spends a bonus Disengage (Nimble Escape, Cunning Action) only to step out of melee before a ranged attack, never alone and never to hit and run, so a melee creature with Nimble Escape plays the same as without it.

House rules do not reach batch fights: `bench batch` runs the ruleset and the tactics policy only. Tell the user which active house rules the numbers leave out.

Done when every unresolved ability id has a model, an `ignored`, or an assumed outcome the user approved.

## 3. Run

```
bench batch <file> --assumptions <file> --seed <n>
```

Defaults are levels `1-20` and 100 fights per level. Narrow with `--levels 5` or `--levels 3-8` when the user cares about a range. Below 100 fights the report warns of thin data. To test against the user's own party instead of the standard party, put one stat block per member per level (each with `level` set) in `./.bench/parties/<name>/` or `~/.bench/parties/<name>/` and pass `--party <name>`. Always pass `--seed`, or quote the seed the output echoes, so the user can rerun the batch exactly.

Every fight runs with lighting `unspecified` unless you pass `--lighting <dim_light|bright_light|sunlight|darkness>`, and `unspecified` turns no lighting trait on. When the monster has a sunlight or Bright Light trait, run a second batch with `--lighting sunlight` or `--lighting bright_light` and the same seed, and report both. A Dim Light trait is off by default; tell the user to run `--lighting dim_light` to see it. When sight is uneven the report warns that darkness would change the result and gives the command; offer `--lighting darkness` to the user rather than running it unasked. The report's Lighting row and each lighting trait's finding ("Applies in sunlight; on in this run.") say which light the numbers assume.

If the batch errors with unresolved ids, return to step 2 for those ids. If it refuses an ability because "a cast's slot level is below the spell's level", the cast could never be used: raise its `slot_level` to at least the spell's level, or drop it so the spell's own level applies, and revalidate. If it refuses one because "a cantrip's cast names a slot level", drop the cantrip's `slot_level` and revalidate.

## 4. Report

Present the result from the JSON on stdout, then point to `report_path` for the full HTML report.

1. Lead with anything the numbers leave out: every `findings` entry of kind `skipped`, `ignored`, `assumed` or `agent_clause`, every cast the sampled logs mark `(not in effects file)`, and every `Spell <id> at level <n>: <clause> is not applied` warning, which names what a higher slot does that the engine leaves out. Also lead with every `<combatant>: <ability> failed <n> times (<error>); ...` warning (`failed once` for a single failure). It counts the plans that ability's error stopped across all fights. With `as a reaction during another creature's <action>`, the ability is the combatant's reaction, and the error stopped someone else's plan. The tail says what was lost: `the action was lost each time`, `the bonus action ...`, `the legendary action ...`, `a recomputed plan ran instead each time`, or a split of the two. A monster that loses actions this way reads weaker than it is; one whose broken reaction stops the party's plans reads stronger. Say plainly that the results may understate or overstate the monster because of them.
2. The headline: `comparison.verdict`, the claimed CR beside `effective_cr`, and `comparison.basis`. The difficulty bands and effective CR are homebrew-bench calibration against the baseline curve, not SRD numbers. Say so.
3. A table per level: band, win rate, PC deaths, rounds (median), monster damage per round (median), stalemates, and any level `flags`.
4. Every warning in `comparison.anomalies`, `comparison.thin_cells` and `comparison.stale`, and the run's `warnings`.
5. The wording and coverage findings: each intake flag, each entry in `findings` (how the run treated every unmodeled ability, agent clause and SRD default), and each standing assumption with its reason.
6. The active house rules the numbers leave out.
7. The sampled logs in `samples`, each with its file, level and fight index.

To replay one fight with its full log, run its `replay` string from `samples` in the same working directory as the batch. It is a POSIX shell command that keeps the monster argument, seed and assumptions as you passed them.

Report what the numbers show. Give no pass or fail grade and no redesign advice unless the user asks for it. When they ask, keep advice tied to a number in the report.
