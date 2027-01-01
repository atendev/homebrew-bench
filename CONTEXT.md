# Homebrew Bench

A tool for testing D&D 5e homebrew by playing out combats and measuring the numbers, with an AI agent doing the interpretation and the DM role.

## Language

**Homebrew**:
Custom content written by a user that is not in the published rules. It covers monsters and spells.
_Avoid_: Custom content, mod

**Engine**:
The code that holds the true state of a fight and does the rules math. It is the source of truth for combat, except where the agent overrides it.
_Avoid_: Simulator, game, backend

**Agent**:
The AI that reads homebrew, drives the engine, and reports or narrates results. It is the only party that makes judgment calls.
_Avoid_: Bot, assistant, LLM

**Batch mode**:
The agent converts homebrew, runs many fights through the engine, and writes a report of numbers and wording problems.
_Avoid_: Simulation mode, bench run

**Live mode**:
The agent acts as DM for one combat encounter, passing each action through the engine one step at a time while the user controls the party.
_Avoid_: Play mode, interactive mode

**Encounter**:
One combat the engine holds state for, from rolling initiative until it ends. Live mode plays one encounter turn by turn. Batch mode plays many encounters inside a single engine call.
_Avoid_: Fight, battle, session

**Stat block**:
The definition of a creature, SRD or homebrew, in our own format. Party members use stat blocks too.
_Avoid_: Monster file, creature (a rules term in 5e)

**Combatant**:
One creature taking part in an encounter, created from a stat block and carrying its own state. Four goblins from one stat block are four combatants.
_Avoid_: Creature, unit, token

**Summon**:
An effect of a spell or a stat block ability that makes combatants from an inline stat block template. In a spell, its numbers may name the cast level, spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus (ADR 0026).
_Avoid_: Pet, minion, familiar

**Summoned combatant**:
A combatant a summon made. It joins the summoner's side directly after the summoner in initiative order, is never a casualty, and does not count when a side is checked for standing. Its damage and healing credit the spell that made it.
_Avoid_: Pet, minion, ally

**Vanished**:
The terminal state of a creature that left the fight without dying: a summoned combatant that reached 0 HP, lost its spell or lost its summoner, or a creature sent where it cannot come back from during the fight (the `vanishes` effect). It is neither Dead nor Unconscious and makes no death saves. A creature that can come back is not Vanished.
_Avoid_: Dead, killed, dismissed, banished

**Commanded**:
A summoned combatant with `command: bonus_action` acts only after its summoner spends a Bonus Action to command it, which lasts one turn of the summon. Until then it may only Dodge. A `free` summon is always commanded.
_Avoid_: Controlled, ordered

**Controlled**:
A creature under a `controlled` modifier (Dominate Person): on its own turns it acts for its controller's side, and at every other time it stays on its own. Its controller is the newest source that still holds it.
_Avoid_: Commanded (that is about summons), turned, side-swapped

**Engaged**:
Two combatants are engaged when they are in melee with each other. The engine tracks engagement and a coarse range band instead of positions on a map. A rule that says "within 5 feet" reads as engaged.
_Avoid_: Adjacent, in contact

**Sees**:
One combatant sees another unless the other is Invisible and the first has no Blindsight, Truesight or See Invisible, the first is Blinded and has no Blindsight, or the encounter is in Darkness and the first has no Darkvision, Blindsight or Truesight. Sense ranges don't count, and line of sight is otherwise assumed. Invisible's attack effects, the Frightened condition, Opportunity Attacks and targeting that needs sight (see Must see) all use this.
_Avoid_: Line of sight, visible to

**Must see**:
What a spell or ability asks its user to see when it is used: its target, a point, or nothing. "Its target" means the user sees each creature it targets. "A point" means the user can see at all: it isn't Blinded without Blindsight, or in Darkness without a sense for it. A user targeting itself is judged as for a point, so being Invisible never stops it. Only the moment of use counts, not what the spell does afterwards. A Multiattack asks each step separately, and a reaction's target is the creature that triggered it.
_Avoid_: Needs sight (the aura rule about who sees the aura's bearer, and a teleport's own flag), sight-gated

**See Invisible**:
Seeing Invisible creatures as if they weren't Invisible, from a trait or from the See Invisibility spell. It doesn't help a Blinded creature or one in Darkness. Truesight already includes it.
_Avoid_: See invisibility (for the capability), invisible sight

**Downed**:
A party member at 0 Hit Points that is dying or stable. For attack rolls it has the Unconscious condition, and so the Prone condition, without either being listed on it. From the `DeathSaveTurns` rules vintage on, a dying member rolls its death save at the start of its own turn and, unless it rolled a natural 20, forfeits that turn. From the `DeathSaveModifiers` vintage on, that roll has Advantage or Disadvantage from modifiers and traits that reach every saving throw, such as Foresight.
_Avoid_: Down, knocked out

**Modeled ability**:
An ability the engine can run from its structured effects. Every other ability is an **unmodeled ability**: it keeps only its text, and the agent resolves it as agent judgment.
_Avoid_: Supported, custom ability

**Agent clause**:
A part of an otherwise modeled ability that the engine cannot run, kept as text for the agent to resolve. The rest of the ability still runs through the engine.
_Avoid_: Rider, partial ability

**Folded mechanic**:
A mechanic the engine cannot run that is written into an entry's existing effects instead, such as one growth step added to a spell's base dice. Agent clauses disclose it and a person approves it.
_Avoid_: Default, approximation

**Cast level**:
The level a spell takes on for one casting: the level of the slot spent, or the spell's own level when no slot is named. A monster casts at the spell's own level unless its stat block names a "level N version". Cantrips have no cast level; their damage grows with the caster's character level instead.
_Avoid_: Spell level (that is the spell's fixed level), slot

**Upcast**:
A cast whose cast level is above the spell's own level. Scaling rules in the spell effects file say what grows per level. From the `TypedUpcast` rules vintage on, extra dice that name a damage type grow only damage of that type. What the engine can't apply is kept as an upcast clause, a kind of agent clause. From the `NestedBinding` rules vintage on, the cast's DC, attack bonus, cantrip dice and upcast also reach the effects nested inside its effects.
_Avoid_: Overcast, higher-level casting

**Upcast rule**:
What makes a higher slot change a spell entry: a scaling rule, an upcast clause, or a summon formula that names the cast level. An entry with one gets a lift row per upcast level.
_Avoid_: Scaling spell

**Modifier**:
A timed change a modeled ability puts on a combatant's stats or rolls, such as halved Speed, no Reactions, or Disadvantage on Strength checks. It ends on a duration, a successful save, the end of its source's concentration, or, for some, when its bearer takes damage. When abilities of the same name put modifiers with the same target on one bearer, only the most potent applies, or the most recent if they are equal; the others apply again when it ends. From the `FlatSaveBonuses` rules vintage on, a flat bonus and a die on attack rolls or saving throws are not compared with each other, so a "+1d4+1" written as two modifiers keeps both, and concentration, repeat and death saves read flat save bonuses as spell saves do; a death save takes only a bonus to all saves. A modifier can grant an extra action, and can leave effects on its bearer when it ends, as Haste's lethargy does. A modifier can add or subtract a die on attack rolls or saving throws, as Bless and Bane do; the bearer rolls the die, and it is a bonus, not Advantage or Disadvantage, so Bless and Bane on one creature both apply. Conditions are separate: the ruleset defines them.
_Avoid_: Buff, debuff, status

**Attacks against**:
A modifier target for the rolls other creatures make when they attack the bearer (Blur, Holy Aura). Its change is Advantage or Disadvantage. It reads on every attack on the bearer and never on the bearer's own attacks (ADR 0027).
_Avoid_: Defensive disadvantage

**Round duration**:
A `rounds: N` modifier or condition. From the `RoundDurations` rules vintage on, it ends when the creature that applied it starts its Nth turn after it landed, so Shield lasts until its caster's next turn starts, however many enemies act first. A downed source's slot still counts. With no source in the initiative order it ends on the round clock instead, N rounds after it landed. Older vintages keep the per-turn decrement.
_Avoid_: Round count, duration tick

**Source turn duration**:
An `until_end_of_source_next_turn` or `until_end_of_source_turn` modifier or condition. The first ends when its source's next turn ends, and a source turn under way when it lands does not count; at that next turn's start it becomes the second, which ends when the turn ends. A downed source's skipped slot still counts, converting and ending it in one step. With no source in the initiative order, both end once one round has passed. They use no setting. The bearer units (`until_end_of_next_turn`, `until_end_of_turn`) and the source units match on self effects only while the creature takes its turns: for an effect on the creature itself they are the same until it is downed, and only the source units then keep counting its skipped slots.
_Avoid_: Caster duration

**Delayed effect**:
A part of a spell that happens after the cast, such as Acid Arrow's later acid or Ice Knife's explosion. It has a trigger (always, a hit, or a failed save), met per target, and a clock: at once, at the end of the target's next turn, or when the source starts its Nth turn. From the `DelayedEffects` rules vintage on, the engine queues one per target that met the trigger and fires it on its clock. A countered cast queues nothing, ending the source's concentration drops what that spell queued, and a dead target drops a timed one.
_Avoid_: Lingering damage, damage over time (nothing repeats), rider

**Repeat grant**:
What a repeating spell (`repeat: "bonus_action"` or `"action"`) gives its caster while the spell lasts: from the caster's next turn on, a Bonus Action or an action that replays the entry's attack and saving-throw effects, alone or in an area picked afresh, at the cast level, with the same scaling and target cap, no engagement check and no slot. It ends with concentration. Its damage and control credit the cast (ADR 0030).
_Avoid_: Repeat save (a different thing), recast, follow-up attack

**Repeat save**:
The save a creature rolls to end a condition or modifier that lasts until a save. From the `EndOfTurnRepeatSaves` rules vintage on, it rolls at the end of the creature's own turn, after what expires there; older vintages roll it at the start of the turn. A creature that is down at that moment rolls nothing. From the `DamageRepeatSaves` rules vintage on, a duration with `on_damage` also rolls it each time the creature takes damage, and `turn_end: false` leaves only that roll. From the `RepeatSaves` rules vintage on, it rolls against the DC of the save that landed the effect, or a DC the entry writes, and it ends modifiers as well as conditions. Effects on one creature from one source with the same ability name, save ability and DC roll once, and a success ends them all (a group with a save count needs that many successes); an effect that names no ability rolls alone. Older vintages roll DC 10 for each condition and never for a modifier. With `until_save.concentration`, the effect also ends when its caster loses concentration, whichever comes first.
_Avoid_: Recurring save, escape roll

**Behavior table**:
A die table a timed modifier puts on a creature (Confusion). The creature rolls it at the start of its turn and must follow the row it gets: `nothing`, `move_away`, `attack_random` or `normal`.
_Avoid_: Confusion table, random action table

**Bearer**:
The combatant a modifier is on, whose stats or rolls it changes. A modifier lands on the target of the ability that made it unless the ability marks it as the user's own, as Shield does, or it lasts only for the triggering attack. The **source** is the combatant whose ability made it; when the source's concentration ends, a modifier held by it (a `concentration` duration, or `until_save` with `concentration: true`) ends. Haste cast on an ally has the ally as bearer and the caster as source.
_Avoid_: Owner, holder (a legendary action holder is a different thing), recipient

**Extra action**:
A second action on each of a combatant's turns, granted by a modifier and limited to the uses it lists, such as Haste's one attack or Disengage. It is separate from the combatant's own action and from a bonus action.
_Avoid_: Bonus action (a different thing), additional attack

**Bonus action**:
The one bonus action a combatant may take on its turn, only through an ability that grants one, such as Healing Word or Nimble Escape. It is separate from its action and from an extra action.
_Avoid_: Swift action, minor action

**Roll modifier**:
Advantage or Disadvantage that a trait gives its own creature on one kind of roll while a stated circumstance holds, such as Sunlight Sensitivity in sunlight. It is always on while the circumstance holds, with no duration. Lighting is the only circumstance the engine reads. A spell never carries one; a spell's Advantage or Disadvantage is a Modifier.
_Avoid_: Modifier (that is timed), passive buff

**Lighting**:
The light one encounter takes place in, one value for every combatant: unspecified, Darkness, Dim Light, Bright Light or sunlight. Sunlight is also Bright Light. A trait keyed to Dim Light also applies in Darkness, so it fits the usual "Dim Light or Darkness" wording; a trait that works only in Dim Light is left to the agent. Unspecified is the default and turns on no lighting trait, so a trait keyed to any light applies only when the user names that light. In Darkness, a creature without Darkvision, Blindsight or Truesight sees no one. A party carrying torches fights in Dim Light or Bright Light, not Darkness. Magical Darkness is not a lighting value; the agent handles it.
_Avoid_: Normal light, illumination, ambient light

**Agent judgment**:
A call the engine cannot make, such as an ambiguous or unmodelable ability, made by the agent and clearly labeled as such in reports and in play.
_Avoid_: Fudge, guess

**Override**:
An agent action that sets any part of the engine's state directly, such as health or damage, instead of letting the engine compute it.
_Avoid_: Patch, hack

**Standing assumption**:
An override the agent records at intake in batch mode for an unmodeled ability or an agent clause. It lifts the refusal and labels the report; the engine never reads its value.
_Avoid_: Default

**Standard party**:
The built-in party of four stat blocks, one per role (defender, striker, healer, caster), available at every level from 1 to 20. Batch mode fights homebrew against it by default, and `--party` substitutes a user's own party. It carries no magic items.
_Avoid_: Default party, test party

**Buff horizon**:
The rounds the batch tactics policy values a buff over: at most two, no more than the fight is expected to last, with each round weighted by the chance the caster still holds concentration by then. Haste's lethargy counts against it as a lost turn for the bearer, weighted by the chance concentration breaks inside the horizon.
_Avoid_: Buff duration (the spell's own duration is longer)

**Charmer**:
The combatant recorded as the source of a Charmed condition. The creature that bears the condition can't attack it or target it with harmful effects. The charmer's allies and summons are not charmers.
_Avoid_: Controller (that is about whose orders a creature follows), caster

**Hold chance**:
The chance a condition that damage can end still stands when its bearer's next turn starts, as the batch tactics policy estimates it from the damage the caster's side is expected to put on the bearer before then. A condition no damage can end has a hold chance of 1.
_Avoid_: Wake chance, break chance

**Wake cost**:
What the batch tactics policy takes off a plan for damaging a held opponent: the part of that creature's next turn the damage is expected to give back.
_Avoid_: Wake penalty, friendly-fire cost

**Pre-cast**:
A `long` spell cast just before initiative, so its lasting effects are up at round 1 at the cost of a slot and no turn (ADR 0024). A creature it summons is one of those effects. In batch the buff horizon ranks its targets and never cuts its lift short. In live mode either side declares one with `bench start --pre-cast` and the user names the targets (ADR 0022).
_Avoid_: Pre-buff, prep cast

**Batch tactics policy**:
The deterministic, versioned decision policy that chooses targets, movement, actions, resources, area targets, healing, consumables and reactions for both sides in batch mode. Its decisions and assumptions are logged, and its inputs are part of baseline fingerprints.
_Avoid_: AI strategy, simulator behavior

**Ruleset**:
The rules the engine models: the combat rules of SRD 5.2.1, the 2024 edition. Anything outside it is not modeled unless a house rule or agent judgment covers it.
_Avoid_: Edition, rules version

**House rule**:
A rule the user adds beyond the ruleset, either to fill a gap or to change how a ruleset rule works. It persists across runs, the agent applies it, and the log names it when used.
_Avoid_: Homebrew rule, custom rule

**Rule slug**:
The name of a house rule, taken from its file name. The log tags every outcome a house rule changed with its slug.
_Avoid_: Rule id, rule number

**Fixture**:
An SRD stat block that has cleared import review and ships as trusted reference data. The engine only ever sees fixtures; a stat block with open mismatches stays unavailable until they are fixed. Fixtures graduate one monster at a time.
_Avoid_: Validated monster, gold master

**Baseline curve**:
The committed results of running every fixture against the standard party at each party level under the batch tactics policy. It is the reference distribution for judging a single homebrew monster, not an SRD table.
_Avoid_: CR table, benchmark table

**Difficulty band**:
The calibrated Low, Moderate or High reading assigned to a fight from its party win rate and death rate. The thresholds are homebrew-bench calibration, not SRD numbers.
_Avoid_: Difficulty score, rating

**Band-edge verdict**:
A headline verdict that new dice alone could plausibly turn, because the monster's win rate or death rate sits close to a difficulty band edge. It covers the monster's own fights, not the fixtures'.
_Avoid_: Close verdict, borderline monster

**Effective CR**:
The lowest whole party level run at which the monster's fights read as Low by the difficulty band thresholds; the baseline curve is not read. Low at level 1 reports as around 1 or trivial; never Low reports as over 20, or over N (levels run) when the run stops below 20.
_Avoid_: True CR, recommended CR

**Thin data**:
A baseline cell with too few fixtures even after pooling the neighboring CRs, or a spell lift row with fewer than three measured SRD spells of the level, or a batch result cell run with fewer than the default number of fights. It is named in reports rather than silently smoothed.
_Avoid_: Missing data, interpolated data

**Spell lift**:
The change in the standard party's win rate and casualty rate, against a control run, when the caster role's spells of one level are replaced by one spell, averaged equally over the panel's single-monster and group fights. It is the verdict number for a spell. It measures the spell as played, so attacks the spell draws to its caster, or away from allies, count in it. Expected damage or healing per cast is reported beside it as a diagnostic and is not spell lift.
_Avoid_: Spell value, spell power, DPR

**Control party**:
The standard party with every spell of one level taken off the caster role. Its spell slots and the rest of its spells stay. Spell lift is measured against it.
_Avoid_: Baseline party, empty caster

**Spell panel**:
The fixed set of fights at one party level that spell lift is measured on: fixtures that a control party without its highest spell level wins about 40 to 80% of the time, fought alone and in groups, up to six fixtures in each shape. A fixture keeps its place while it still qualifies. A cantrip row's control keeps those spells and can fall outside that range.
_Avoid_: Test fights, benchmark encounters

**Lift row**:
One spell measured at one party level and cast level: the spell's lift over the row's own panel fights, the single-monster and group shapes weighing the same, with an interval that covers dice only, a single-monster and a group column, the row's control win rate, and the one monster the lift leans on where leaving it out moves it by more than 0.05. A spell gets a headline row, a row per upcast level, or four cantrip rows. A row with no lift reads "never cast" or "not measured" and never zero.
_Avoid_: Spell score, spell result

**Spell baseline**:
The committed spell lift of every modeled SRD spell at each party level and cast level, which a homebrew spell is placed against. It is reference data, like the baseline curve.
_Avoid_: Spell curve, spell table

**Row**:
One unit of committed reference data that goes stale and is regenerated on its own: a curve cell (one fixture at one party level), a panel cell, a control run or a lift row.
_Avoid_: Entry, record

**Row fingerprint**:
A hash of exactly the inputs one row was computed from. A row is stale when its fingerprint differs from the one its inputs give now.
_Avoid_: Stamp, version stamp

**Rules epoch**:
A number in every row fingerprint, raised by hand when a change to the engine can move fight outcomes beyond the fights that use one feature (see Feature epoch). Raising it makes every row stale. Release versions are not part of it.
_Avoid_: Engine version, baseline version, policy epoch

**Feature epoch**:
A rules epoch for one feature (zones, summons, repeat saves, reactions, counterspell, restrained, behavior tables, repeat damage). Only rows whose inputs use the feature read it. The rules epoch is the `core` feature's, read by every row.
_Avoid_: Feature flag, feature version, policy epoch

**Rules vintage**:
The step in the engine's chain of live-rule changes that a live encounter runs under. `bench start` records the newest; batch always runs the newest. A save replays under its own vintage on any later engine. Each step is named after the rule it adds. A few old committed saves still diverge on replay because a rule changed without a step (Haste cast, Sleep expiry, SRD clause text); ADR 0035 accepts them.
_Avoid_: Rules epoch (that is reference data), rules level, rules version, legacy flags

**Spell closure**:
The spell entries a row's fights can cast: those of every fixture in them, of the party at the row's level and of any tested spell, followed through summons and anything a spell grants. Editing a spell stales only the rows whose closure holds it.
_Avoid_: Spell dependencies

**Canary**:
A check that re-simulates a sample of committed rows and demands identical results. It detects a behavior change that skipped its rules epoch or policy version bump. It never decides which rows to regenerate.
_Avoid_: Drift test, smoke test

**Full rebuild**:
Regenerating every row of the reference data, whatever its fingerprint says. It follows a rules epoch or policy version bump.
_Avoid_: Full regen, clean regen

**Row journal**:
The local, uncommitted log of rows a generation run has finished, kept so a killed run resumes. The committed reference data stays the only source of truth.
_Avoid_: Cache, checkpoint file

**Placement**:
A tested spell's standing in one lift row among the SRD spells of its level: its percentile by mean lift and its nearest spells by name, each read above, level with or below it. Two spells are level with each other when their lift intervals overlap. Placement ranks a spell and never passes or fails it.
_Avoid_: Grade, rating, pass mark

**Casualty**:
A PC death during a batch encounter. A PC downed and later saved is not a casualty for difficulty-band calibration, but a PC still down when the monster wins counts as one.
_Avoid_: Down, knockout

**Correction**:
A checked-in patch to an upstream SRD data fault, applied by the import instead of editing upstream data. Each correction names the monster, the field, the corrected value, and a citation. Every applied correction appears on the import review list.
_Avoid_: Fix, patch, override of import data

**Spell entry**:
One spell's record of what the engine runs when it is cast: its level, cast time, effects, scaling and agent clauses. SRD and homebrew spells each have one, and a homebrew spell's entry is reviewed by the user before any run.
_Avoid_: Spell definition, spell data

**Cast card**:
A read-only view of one spell entry that `bench spell` prints before a live cast: the entry resolved at a cast level, the caster's save DC, attack bonus and slots, every agent clause verbatim, and how many target ids the cast takes. For a repeating spell it says which action the later repeat costs. When every effect is a save with a creature-type gate, it also says which types the cast reaches and, with `--caster`, warns which active combatants of the encounter it would skip.
_Avoid_: Spell preview, spell sheet

**Target cap**:
A spell entry's optional `target_count`, the most target ids one cast takes. An upcast may raise it. The engine refuses a cast outside 1 to the cap (ADR 0023).
_Avoid_: Max targets, target limit

**Intake flag**:
A note the agent writes while converting homebrew, on a value it had to infer, a wording with no standard rules reading, or a number off its norm. Intake flags never block. The user sees every one at review.
_Avoid_: Warning, lint

**Import review list**:
The generated list the import writes each run: mismatches between upstream structured fields and the prose or ruleset tables, plus one classification note per ability recording where it landed (modeled, partly modeled, inert, unmodeled, and its default resolution). Only mismatches block a stat block from becoming a fixture.
_Avoid_: Diff report, error log

**Pending prompt**:
A pause in a live encounter where the engine waits for a decision or a die roll before it finishes the current action. Nothing else changes the encounter until it is answered.
_Avoid_: Interrupt, callback

**Reaction window**:
A pending prompt that offers one combatant a chance to use a reaction, such as Shield or an Opportunity Attack. It holds the move or action that triggered it. When the user (for a PC) or the agent (for a monster) takes or declines the reaction, the engine runs that command again with the answer. Legendary actions have no window.
_Avoid_: Interrupt

**Legendary Resistance**:
A monster trait with limited uses that turns a failed saving throw into a success. It costs no Reaction and works while the creature can't act.
_Avoid_: Legendary save

**Resistance window**:
A pending prompt that offers a creature with a Legendary Resistance use the choice to turn the save it just failed into a success, before anything that failure does.
_Avoid_: Reaction window (a resistance window spends no Reaction)

**Reaction trigger**:
The event named on a reaction that lets the engine open a reaction window for it. Three triggers open windows: a creature leaving the reactor's reach, which offers the Opportunity Attack every creature has; being hit by an attack roll, which offers reactions such as Shield and Parry; and an enemy casting a leveled spell, which offers Counterspell and holds the cast (ADR 0019). The spell-cast trigger may carry `within_feet`, the caster-to-reactor distance copied from the reaction's text: 5 or less needs the two engaged, longer reads as anywhere, and no key reaches the whole encounter. A spell-cast reaction with a melee attack is listed only when the reactor is engaged with the caster. A reaction with any other trigger is agent judgment.
_Avoid_: Reaction condition, hook

**Countered cast**:
A leveled spell cast that a Counterspell cancelled after the caster failed a Constitution save. The caster's action stays spent and the spell slot is not expended, but a per-day or innate usage is.
_Avoid_: Fizzle, interrupted spell

**Reaction reserve**:
What a combatant gives up when it spends its reaction on an Opportunity Attack or a counter: the chance to turn a later hit into a miss with Shield or Parry before its next turn. The batch tactics policy makes an Opportunity Attack only when the attack is worth more than the reserve. It counters only when the chance the counter lands, times what the held cast would deliver (damage, healing, control and buffs), is worth more than the reserve plus the counter's resource cost. A combatant with no reaction for hits has no reserve.
_Avoid_: Held reaction, readied reaction (Ready is a different action)

**Legendary window**:
The gap between the end of one creature's turn and the start of the next, when other creatures with legendary actions may take them. The creature whose turn just ended takes none. Each use costs one from the holder's budget for the round, which refills when the holder's own turn starts.
_Avoid_: Legendary phase, off-turn action

**Disengage**:
The step that sets a flag until the actor's turn ends, taken as its action, as a bonus action when an ability such as Nimble Escape grants one, or as an extra action that allows it. Its moves provoke no Opportunity Attack. Flyby and Agile give the same effect permanently, as a trait.
_Avoid_: Withdraw

**Hit Point band**:
One row of an effect that depends on the target's current Hit Points: a highest Hit Point total and what happens to a creature at or below it. A creature gets the first band it fits and no other, or the "otherwise" result above every band. Temporary Hit Points do not count.
_Avoid_: HP gate, threshold, execute range

**Kill band**:
A Hit Point band that takes a creature out of the fight outright, by killing it or dropping it to 0 Hit Points, instead of dealing it damage.

**Death ward**:
A timed modifier that catches the next time its bearer would drop to 0 Hit Points and leaves it at 1 instead, or negates the next effect that would kill it outright. Either one spends the ward.
_Avoid_: Hit Point floor, death save, extra life

**Target requirement**:
A condition a creature must already have for a saving throw to affect it (the Sea Hag's Death Glare works only on a Frightened creature). It can also ask that the creature using the ability caused that condition. A creature without it is skipped with no roll.
_Avoid_: Condition gate, prerequisite, trigger

**Target sight**:
What a saving throw asks its target to see before it can be affected: the creature using the ability (the ghost's Horrific Visage), or the effect itself (Hypnotic Pattern), which only asks that the target can see at all. A creature that can't is skipped with no roll. An Unconscious creature, or one down at 0 Hit Points, never sees here.
_Avoid_: Must see (that is the user's own sight), needs sight (the aura rule)

**Effect choice**:
A set of named options in an ability, of which its user picks exactly one each time it uses the ability, before any roll (Eyebite's Asleep, Panicked or Sickened). Every target of that use gets the same option. A repeat is a new use, so it picks again.
_Avoid_: Mode, variant, random effect

**Saver bar**:
The rule that a creature which succeeds on its save against one casting of a repeating spell can't be a target of that casting again (Eyebite). The save against the cast itself counts, as do the repeats'. A creature that failed may be targeted again. A new casting starts clean.
_Avoid_: Immunity, save immunity (that one outlasts the casting)

**Grapple**:
A hold that one creature's attack or ability puts on another. The held creature is Grappled, may have more conditions that last only as long as the hold, and can end it with an Escape. Some grapples also deal damage once a turn, or carry the held creature wherever the grappler moves. It also ends when the grappler is Incapacitated or the two are too far apart. A creature can hold only as many others as its limbs allow.
_Avoid_: Grab, pin, restraint

**Swallowed**:
Being inside another creature, the swallower. A swallowed creature can affect only its swallower and whatever else is inside with it; nothing outside can affect it, and the swallower harms it only through the damage the swallow deals each turn. It is still in the fight. It gets out when the swallower dies, leaves the fight or regurgitates it, or by a teleport that needs no sight, unless the swallower prevents teleports. It is neither Grappled by its swallower nor sealed off.
_Avoid_: Engulfed (the Shambling Mound's Engulf is a grapple), eaten, removed

**Escape**:
The step where a creature spends its action on the check a condition's `escape` key names (Strength Athletics, Dexterity Acrobatics or the better of the two, against the spell's save DC or a fixed DC) to end that one condition on itself. It uses the stat block's skill entry or else the raw ability modifier. Poisoned, `ability_checks` modifiers and lighting traits give the check Advantage or Disadvantage, as they do Initiative, and `best` then takes the check with the higher chance. A turn-start modifier may carry an `escape` too (also Intelligence (Investigation)); a success ends every condition and modifier that source's ability holds on the creature, and the source's concentration when it then holds nothing else.
_Avoid_: Break free

**Damage event**:
The unit that asks for one concentration save, one death save failure on a downed creature and one roll of each damage-triggered repeat save. One `damage` or `repeat_damage` list on one target from one resolution is one event, however many damage types it holds; an area save makes one per target. Sibling effects in one list, and damage that lands at another moment, are separate events. Encounters saved before the `DamageEvents` rules vintage take each entry as its own event.
_Avoid_: Damage instance, damage packet

**Damage rider**:
A timed modifier that targets `extra_damage` and adds dice of one damage type to a hit with an attack roll. The dice roll with the hit, double on a crit and are taken after resistance. Saves and areas never trigger it, except a mark with `spell_damage`, which also rides its source's spell damage that has no attack roll, once per target per resolution (ADR 0031).
_Avoid_: Bonus damage, extra attack

**Mark**:
A damage rider with `from: source`, sitting on a creature and firing when the modifier's source hits it (Hex, Hunter's Mark), and with `spell_damage` also when the source's spell damages it without an attack roll. It follows its creature, ends with the caster's concentration, and does not move when its creature drops. The batch planner values it as its rider times the caster's expected hits on that creature and casts it before the Action.
_Avoid_: Curse, brand

**Turn-start modifier**:
A timed modifier whose listed effects happen to its bearer at the start of each of the bearer's turns, with the creature that made the modifier as the actor (Bestow Curse's "save or Dodge" curse). A passed save leaves it in place for the next turn. With the target `source_turn_start` the list happens at the start of each of the maker's turns instead, while both are Active (Phantasmal Force).
_Avoid_: Start-of-turn zone, recurring effect

**Dodge**:
The action any creature may take to defend itself. Until its next turn starts, attack rolls against it by attackers it can see have Disadvantage and its Dexterity saves have Advantage, except while it is Incapacitated or its Speed is 0. An uncommanded summon may take no other action on its turn.
_Avoid_: Defensive no-op, Dodge condition

**Forced Dodge**:
A Dodge that an effect makes a creature take at the start of its turn. It spends the creature's Action and nothing else.
_Avoid_: Lost turn, stun

**Save count**:
The `save_count` key on a saving throw: a tally of the repeat saves of the group the save lands. When the failures, the landing failure included, reach `failures`, the group ends and the listed `conditions` land (Flesh to Stone: three failures, Petrified); when the passed repeat saves reach `successes`, the group ends as an ordinary success does. It rides on the same repeat-save group as repeat-save damage, is read from the `RepeatSaves` rules vintage on, and logs a `save_count` event on conversion (ADR 0005).
_Avoid_: Two-stage save, failure track

**Repeat-save damage**:
The `repeat_damage` list on a saving throw: damage the bearer takes once each time its repeat save fails, at the repeat-save moment, in group order. It rides on the save's direct `until_save` elements and is read from the `RepeatSaves` rules vintage on. A `repeat_damage` event is logged per failed group (ADR 0032). A batch tally credits that damage to the spell that left it.
_Avoid_: Ongoing damage, DoT

**No-action modifier**:
A modifier with target `actions` and change `none`. Its bearer takes no action, bonus action or extra action. Movement, Reactions and concentration are unaffected (ADR 0034).
_Avoid_: Incapacitated (that also stops Reactions and concentration)

**While modifier**:
A modifier listed in a condition's `while` key. It lands with the condition on the same creature and applies only while that creature carries the condition from that source, so a creature immune to the condition gets none.
_Avoid_: Rider

**Zone**:
An effect variant: a spell's area that stays for the spell's duration and acts on the creatures in it at listed moments (`appear`, `enter`, `start_turn`, `end_turn`, `moved_into`, and on the caster's turn `source_start_turn`, `source_end_turn`). Its origin sets its kind, an aura or a placed zone. A creature is affected by one spell's zones at most once per initiative turn of any creature.
_Avoid_: Persistent area, field

**Aura**:
A zone with origin `self_`. It moves with its bearer, and its members are read from engagement each time the engine checks: the opponents engaged with the bearer, then a fill from the melee the bearer's side is in, up to the area's size-class count.
_Avoid_: Emanation (that is the area shape)

**Stat block aura**:
An aura a monster has as a trait instead of from a spell (Ghast's Stench, Pit Fiend's Fear Aura). It is up from the moment its bearer joins the fight until the bearer dies, with no cast, duration or concentration. Two bearers of the same trait are two auras, and each acts on a creature on its own.
_Avoid_: Passive aura, trait zone

**Magic Resistance**:
A monster trait that helps its saves against spells and other magical effects: Advantage, or for Greater Magic Resistance an automatic success and spell attack rolls that miss. It does not help a concentration save, and Advantage does not help against an automatic failure.
_Avoid_: Spell resistance

**Magical effect**:
An effect created by a spell or by a monster ability the stat block calls magical, with its zones, delayed effects and repeat saves. A dragon's breath is not one.
_Avoid_: Magical attack (that is damage that counts as magical)

**Save immunity**:
What a creature gains when it succeeds on the save of a monster's ability whose text grants it ("The target is immune to this mummy's Dreadful Glare for 24 hours"). It holds for the rest of the encounter, against that monster's ability only, and that save then skips the creature with no roll. The ability can be a stat block aura (Ghast's Stench) or one the monster uses.
_Avoid_: Aura immunity, saver bar (that one ends with a casting)

**Placed zone**:
A zone with origin `target_point`. It keeps the roster the cast picked and drops a member that moves, is force-moved or teleported, or dies. Nothing joins it in batch.

**Wall zone**:
A placed zone with `wall: true`. In batch a member that can move (walk speed above 0 and able to act) steps out at the start of its own turn. Live mode uses `zone leave`.
_Avoid_: Barrier zone

**Movable zone**:
A placed zone with a `move` key. With `with_caster` the caster drags it along: in batch the cast's area pick runs again at the start of each of the caster's turns after the cast turn, while the caster can move (walk speed above 0 and able to act). A creature the new pick drops leaves the roster and keeps any condition that lasts until the spell ends. A creature it adds joins and fires `enter`, once per turn per spell. A kept member fires nothing. Live mode has no command for it: the DM uses `zone enter|leave`. With `action` or `bonus_action` (a granted move) the caster spends that action on a later turn to re-pick the roster, live as `zone move`. A `moved_into` moment fires on the one creature a move rams: the first opponent added, else the first kept, and in live mode the first creature named. Ties keep current members.

**Held zone**:
A zone with `hold: N`. While at least N living creatures carry a condition the zone applied, wherever they are, its moments do nothing and log `zone_hold`. A creature stops counting when that condition ends, when it dies, or when the zone ends. A repeat save against the zone's condition counts as the spell affecting the creature that turn, so the zone does not save it again. Never on an aura.

**Ally-only zone**:
A zone with `spares: opponents`, which affects only the caster's side. A placed zone's roster drops opponents. An ally-only aura reads the bearer's engaged allies and never the bearer.

**Zone member**:
A creature a zone acts on. An aura member is either engaged with the bearer or a fill member, and a fill member never fires `enter`. A live `bench zone` command adds or removes one by hand.

**Zone valuation**:
The batch planner's value for casting a zone (ADR 0028): the `appear` value plus the net trigger value over the buff horizon (per round for a member's turn moments, per caster turn for the caster's), summed over the cast's zones and weighted by the chance concentration holds. An aura reads its engagement once a melee has formed, projects the area's size-class count one round of closing away while an opponent stands `near`, and is worth nothing with every opponent at `far`. A caster never recasts a zone it holds or stacks a second concentration zone.

**Reactor**:
A creature that may take a reaction against another's action or movement. For an Opportunity Attack, it is a creature whose engagement the mover breaks, and the engine resolves its attack before the band changes. For a hit, it is the creature hit, and its reaction resolves before the damage.
_Avoid_: Responder, defender

**Seed**:
The number that fixes an encounter's dice stream. Every encounter has one. Batch encounters derive theirs from the batch's master seed and fight index. The same seed and the same commands give the same dice.
_Avoid_: Random state, entropy

**Command history**:
The ordered list of mutating commands a live encounter has processed, stored with their arguments and any user-entered dice. Replay re-executes it from the initial snapshot.
_Avoid_: Event log, transcript

**Replay**:
Re-running a live encounter's command history from its seed to rebuild the state, as a tamper check or to find where an old encounter diverges under newer rules.
_Avoid_: Resume, restore

**Log**:
The human-readable record of every action the engine takes, including overrides with their stated reasons. The log cannot be overridden.
_Avoid_: History, trace

**Public view**:
A filtered read of the log and digest for showing players, not the DM. It hides monster hit points, resources and recharge, and replaces hit points with wounded states. The fact of an override or prompt stays, and the hidden detail goes, except a monster's reaction window, which stays out of the public view unless the monster takes the reaction.
_Avoid_: Redacted log, spoiler-free mode

**Wounded state**:
One of four words used in place of a monster's exact hit points in the public view: unhurt at full, wounded below full, bloodied at half or less, at death's door at a quarter or less.
_Avoid_: Health bar, percent health
