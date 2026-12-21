# Map: homebrew-bench spell testing

## Destination

A spell-testing spec. Each homebrew spell is converted into an effects entry, checked, run in batch against same-level SRD spells, and run in live combat from both sides. The way to build it is a set of implementation tickets appended to this map by the final ticket.

## Notes

- Domain: D&D 5e homebrew spell testing. Vocabulary lives in `CONTEXT.md`. Design decisions live in `docs/adr/`, especially 0005 (closed effect vocabulary), 0014 (spell effects file) and 0004 (pending prompts for live mode).
- Skills every session should consult: `grilling` and `domain-modeling` for grilling tickets. Build tickets will call `tdd`, `codebase-design`, `domain-modeling` and `code-review`.
- Planning tickets 001 to 004 wrote no engine code. Build tickets 005 to 018 do, each in one session, with the skills its Notes name.
- Settled while charting (not yet tickets):
  - Intake is included. A pasted homebrew spell is converted into an effects entry, then a human reviews it before any run. Homebrew never gets a default: an entry that can't be modeled is refused.
  - The report compares a homebrew spell with SRD spells of the same level. The monster CR guidance does not apply to spells.
  - The effects file models a curated set of SRD spells per level, growing on demand (ADR 0014). Thin levels are recorded as thin data, not modeled in full up front.
  - Live mode lets both sides cast the spell: the monster side from a stat block, and the user's party through pending prompts.
- Regen tickets run one at a time, because each one regenerates the spell baseline. Never start a regen ticket while another is in progress.
- Spell-related fog from the archived map (`.plan/archive/homebrew-bench-map.md`) carries forward into Not yet specified.

## Decisions so far

<!-- one line per closed ticket: [title](../../closed/NNN-slug.md): gist -->

- [Spell value metric](tickets/001-spell-value-metric.md): spell lift (win-rate and casualty change from swapping the spell onto the caster role) is the verdict; damage per cast is a diagnostic; rows per cast level and cantrip tier (ADR 0020)
- [Homebrew spell intake rules](tickets/002-homebrew-spell-intake-rules.md): the agent writes each homebrew spell entry into its own `--spell` file, flags inferred values, refuses unmodelable or non-combat spells and SRD id clashes, and the user reviews and can edit it; entries gain `casting_time` (ADR 0021)
- [Live spell casting prompts](tickets/003-live-spell-casting-prompts.md): both sides cast through `bench action` on a stat block action, no new prompt; a read-only `bench spell` cast card shows the entry before the user picks target and slot; start-time checks tie cast section to `casting_time`; clauses logged after the counter window (ADR 0022)
- [Create build tickets and append them to the map](tickets/004-create-build-tickets.md): 13 build tickets and 1 grilling ticket (005 to 018) in thin slices; Rounds per round becomes a grilling ticket that blocks the spell baseline; the other five fog items stay open

- [Spell entry fields](tickets/005-spell-entry-fields.md): entries require `casting_time`, declare `agent_clauses` and take `source: "homebrew"` with `pasted_source`; unknown keys fail to parse and `bench schema spell` exports the schema (engine 0.1.36)

- [Spell book](tickets/006-spell-book.md): every lookup goes through a spell book of encounter homebrew then SRD; the `--spell` loader refuses id clashes and duplicates; `bench schema validate` takes `--spell` (engine 0.1.37)

- [Live start with homebrew spells](tickets/007-live-start-with-homebrew-spells.md): `bench start --spell` copies entries into state with a fingerprint line, refuses misplaced, `long` and block-less attack or save casts, and warns on unknown ids; `--slot` is refused for monsters and needs `upcast: true` above a homebrew level (engine 0.1.38)

- [Live cast log for homebrew clauses](tickets/008-live-cast-log-for-homebrew-clauses.md): a homebrew cast logs one `agent_clause` per clause after the window closes and before `upcast_clause`; a countered cast logs none; a monster's clause events are hidden in the public view (engine 0.1.39)

- [Cast card](tickets/009-cast-card.md): `bench spell` prints the entry at its cast level through the engine's own scaling, with caster numbers from a live encounter or homebrew from `--spell`; live `bench action` refuses a wrong cast target count with the card's sentence (engine 0.1.40)

- [Skill: homebrew spell intake and live casting](tickets/010-skill-homebrew-spell-intake-and-live-casting.md): a new `spell-intake.md` reference writes, flags, refuses and reviews entries, with flags stored in `notes`; live mode adds the cast action, `--spell` at start, the cast card before a cast, and the clause source per spell
- [Batch homebrew clause resolution](tickets/011-batch-homebrew-clause-resolution.md): `bench batch --spell` refuses until each clause has a non-blank assumption at `spells.<id>.agent_clauses.<n>` or `spells.<id>.upcast_clause`, and fingerprints each entry in the report, log header and replay command (engine 0.1.41)
- [Model more SRD cantrips](tickets/014-model-more-srd-cantrips.md): eight combat cantrips join Fire Bolt, so cantrip rows are not thin; Eldritch Blast and four others stay out; damaging saves without half-damage wording deal nothing on a success, which surfaced the Disintegrate ticket (engine 0.1.42)
- [Control party and spell panel](tickets/012-control-party-and-spell-panel.md): the control drops the caster's level-L spells and keeps slots; `bench baseline panel` commits a fingerprinted panel per odd party level 1 to 17, up to three single and three group fixtures at 40 to 80% control wins, with paired member seeds (engine 0.1.43)
- [Spell lift runner](tickets/013-spell-lift-runner.md): `bench batch --test-spell` swaps the spell onto the caster and fights the panel against each row's own control on paired seeds; lift is the mean paired win and casualty difference with a 95% interval (100 fights per member), plus single and group columns, the row's control win rate and a per-cast diagnostic (engine 0.1.44)
- [Rounds per round for spell durations](tickets/015-rounds-per-round-for-spell-durations.md): behind `settings.round_durations`, a `rounds: N` duration ends when its source starts its Nth turn after it landed, falling back to the round clock without a source; Haste is unaffected; Sleep's Incapacitated becomes `until_end_of_next_turn`; the build regenerates the curve and panel and blocks the spell baseline
- [Disintegrate damage on a successful save](tickets/019-disintegrate-damage-on-a-successful-save.md): Disintegrate's save deals nothing on a success and a test now refuses any damaging save with neither success flag; the regenerated curve moves at levels 11 to 20 and the panel at 13, 15 and 17 (engine 0.1.45)

- [Build rounds per round](tickets/020-build-rounds-per-round.md): `rounds: N` now ends on its source's Nth turn start behind `settings.round_durations`, with a round-clock fallback and Sleep's Incapacitated moved to `until_end_of_next_turn`; the curve moved 38 of 6,820 fixture cells and the panel re-picked its group fixtures (engine 0.1.46)

- [Spell baseline](tickets/016-spell-baseline.md): `bench baseline generate --spells` writes `data/baseline/spell-lift.json` (94 spells, 355 rows: 206 measured, 81 never_cast, 68 not_measured), embedded with fingerprints; `bench baseline status --spells` (also `check`) names stale inputs; the lift report's stale-table warning is left for the report ticket (engine 0.1.47)

- [Spell lift report](tickets/017-spell-lift-report.md): `bench batch --test-spell` places each measured row among same-level SRD spells (percentile, named neighbours, "level with", thin under three measured, "reads like level N" only outside the level's range) in JSON and `report.txt`, and flags a stale spell baseline (ADR 0020, engine 0.1.48)

- [Skill: batch spell testing](tickets/018-skill-batch-spell-testing.md): a new `spell-batch.md` reference takes a confirmed spell entry through clause assumptions, `bench batch --test-spell` and a report that never grades the spell; `SKILL.md` and `spell-intake.md` route a pasted spell to it (docs only)

- [Target caps on non-attack spells](tickets/021-target-caps-on-non-attack-spells.md): a spell entry gets an optional `target_count` that the engine enforces on every cast path (1 to N ids), scaled by `extra_targets` and backfilled for SRD spells; Magic Missile is capped at 1 and split darts stay by hand
- [Counter pricing](tickets/022-counter-pricing.md): batch counters a held cast only when the chance it lands times the value it denies beats the reaction reserve plus the resource cost; nobody authors a price and the policy version bumps
- [Flat save bonuses on concentration and repeat saves](tickets/023-flat-save-bonuses-on-concentration-and-repeat-saves.md): behind `settings.flat_save_bonuses`, concentration, repeat and death saves read flat timed save bonuses as spell saves do, and a die and a flat bonus from one spell both apply
- [Casts before an encounter](tickets/024-casts-before-an-encounter.md): in batch, a `long` spell is pre-cast by the tested caster before initiative and its lasting effects start at round 1; rows with nothing lasting read not measured; live gets a matching pre-cast in its own build
- [Declared homebrew upcasts](tickets/025-declared-homebrew-upcasts.md): a stat block cast above a homebrew entry's level with `upcast: false` is refused before any fight runs, in every command that checks cast levels; SRD spells keep today's rule
- [SRD agent clauses on cast](tickets/026-srd-agent-clauses-on-cast.md): SRD casts log their agent clauses as homebrew casts do, with no gate, because the log is not part of any replay hash
- [Intake flags on spell entries](tickets/027-intake-flags-on-spell-entries.md): entries get an optional `intake_flags` list (homebrew only, never blocking) shown on the cast card, in reports and as a count in log headers, built in three slices with the skill last
- [Delayed spell effects](tickets/028-delayed-spell-effects.md): behind `settings.delayed_effects`, each `delayed` effect runs on its own clock (instant, bearer's next turn end, or source's Nth turn) and lands only on targets that met its trigger (always, hit or failed save)
- [Caster-anchored end-of-turn durations](tickets/029-caster-anchored-end-of-turn-durations.md): two source-anchored duration units end an effect at the end of its source's next turn (and its stored form at that turn's end), ungated, with a round-clock fallback and no SRD entry switched
- [SRD area spells without an area shape](tickets/033-srd-area-spells-without-an-area-shape.md): fireball, lightning-bolt, shatter and burning-hands get Area effects in their SRD shapes with no `target_count`, guarded by an SRD-text scan test and a shape test; the build regenerates the curve, panel and spell baseline, with no policy or live change and no ADR

- [Build spell target caps](tickets/031-build-spell-target-caps.md): spell entries take an optional `target_count` that the engine enforces on every cast path (ADR 0023, engine 0.1.49)
- [Batch targets up to a spell's cap](tickets/032-batch-targets-up-to-a-spells-cap.md): every batch plan, for every caster, fills a capped spell's targets up to its cap at the cast level, skipping targets that add no value; uncapped spells and homebrew attack mixes keep one id; the build takes the next policy version and regenerates the curve, panel and spell baseline
- [Build counter pricing](tickets/034-build-counter-pricing.md): batch counters only when the chance it lands times the value denied beats reserve plus cost (policy v6, engine 0.1.50); the Mage reads 7, 71, 90 at party levels 2 to 4, still easier than before counters at 3 and 4
- [Refuse declared homebrew upcasts](tickets/042-refuse-declared-homebrew-upcasts.md): a stat block cast above a homebrew entry's level with `upcast: false` is refused before any fight, sharing the `--slot` predicate (engine 0.1.51)
- [Repeat save DC and modifier repeat saves](tickets/038-repeat-save-dc-and-modifier-repeat-saves.md): behind `settings.repeat_saves`, a repeat save uses the DC of the save that applied the effect and an `until_save` modifier gets one; instances sharing source, `source_ability`, ability and DC roll once; a bare `until_save` outside a save's `on_failure` is refused at load
- [Intake flags field on spell entries](tickets/044-intake-flags-field-on-spell-entries.md): spell entries take `intake_flags`, homebrew only with non-blank `path` and `note`, printed on the cast card; entries without flags keep their fingerprints (engine 0.1.52)
- [Countered casts in the lift diagnostic](tickets/035-countered-casts-in-the-lift-diagnostic.md): each lift row and `spell-lift.json` carry `countered`; countered casts stay in `casts` and the per-cast divisor (engine 0.1.53, policy v6)
- [Repeat save timing](tickets/054-repeat-save-timing.md): behind `settings.end_of_turn_repeat_saves`, every `until_save` instance rolls at the end of the bearer's own turn, after that turn's expiries and before landings, which reverses the delayed-effects-before-saves order; no per-instance timing; the build is its own slice
- [Build flat save bonuses](tickets/037-build-flat-save-bonuses.md): with `settings.flat_save_bonuses`, flat bonuses reach concentration, repeat and death saves and stack with dice; only `engine_version` moved in the baselines (engine 0.1.54, policy v6)
- [Intake flags in batch reports and log headers](tickets/045-intake-flags-in-batch-reports-and-log-headers.md): batch and spell lift reports list a homebrew spell's intake flags under its entry, and the fight log and live `SPELL` lines count them, with unchanged text when there are none (engine 0.1.55)
- [Durations that end on concentration loss or a repeat save](tickets/055-durations-that-end-on-concentration-loss-or-a-repeat-save.md): `until_save` gains a `concentration` flag, so an instance ends on a successful repeat save or when its source's concentration ends; no new settings flag
- [Build repeat saves](tickets/053-build-repeat-saves.md): with `settings.repeat_saves`, repeat saves use the landing save's DC or a written one, `until_save` modifiers roll, and shared instances roll once; a bare `until_save` outside a save's `on_failure` no longer loads (engine 0.1.56)
- [Batch pre-cast for long spells](tickets/039-batch-pre-cast-for-long-spells.md): batch pre-casts a tested `long` spell (ADR 0024); roll modifiers and every condition but `invisible` do not carry, a harmful target modifier carries only beside a buff, and only the seven SRD `long` reasons moved in the spell baseline (engine 0.1.57)
- [Skill: intake flags field](tickets/046-skill-intake-flags-field.md): the skill writes spell flags to `intake_flags`, moves old `notes` flags there on rewrite, and reads them from the report
- [Build repeat save timing](tickets/057-build-repeat-save-timing.md): with `settings.end_of_turn_repeat_saves`, an Active bearer rolls `until_save` repeat saves at the end of its own turn, after expiries and before the `on_end` batch; no baseline cell moved (engine 0.1.58)
- [Live pre-cast at start](tickets/040-live-pre-cast-at-start.md): `bench start --pre-cast` casts a `long` spell for either side after initiative; monsters use the same flag, the user names allied targets, a self-only entry takes none and an effectless one needs none (ADR 0022, engine 0.1.59)
- [Build delayed spell effects](tickets/030-build-delayed-spell-effects.md): engine 0.1.60 and policy v7 resolve `delayed` effects on their own clock per triggered target; a `rounds: N` effect whose source left initiative fires at the cast round plus N; baselines regenerated
- [Counters value buffs](tickets/036-counters-value-buffs.md): a counter values a held buff cast as the caster's own planner does (ADR 0012 horizon, rounds left, concentration chance), uses `plan_for`'s modifier rules and does not subtract resource cost; casts the planner scores zero stay uncountered; only the Lich cells moved (engine 0.1.61, policy v8)
- [Skill: pre-cast spells](tickets/041-skill-pre-cast-spells.md): `spell-batch.md` and `live-mode.md` document batch pre-cast (the `Pre-cast:` best-case label, what carries into round 1, when a row is "not measured") and live `--pre-cast` (docs only)
- [Build SRD agent clauses on cast](tickets/043-build-srd-agent-clauses-on-cast.md): SRD casts log their agent clauses as homebrew casts do, with the `is_homebrew()` gate in `commit_cast` removed and no setting or version gate (engine 0.1.62)
- [Roll modifiers in spell entries do nothing when cast](tickets/059-roll-modifiers-in-spell-entries-do-nothing-when-cast.md): the loader refuses a `roll_modifier` anywhere in a spell entry (every position, SRD and homebrew, no flag, no partial load) and points authors to `timed_modifier`; `holds_roll_modifier` also walks `on_end`, closing the same gap in stat blocks; no new ADR
- [Target caps on counted spells with no effects](tickets/049-target-caps-on-counted-spells-with-no-effects.md): fly gets `target_count: 1` plus an index-free `extra_targets` scaling rule, allowed only on entries with no effects and no delayed effects, and loses its `upcast_clause`; teleport and etherealness stay uncapped because a cap's floor of 1 cannot express a cast where only the caster goes; reverses 031's "fly stays uncapped" once the build lands
- [SRD spell entries with repeat saves](tickets/056-srd-spell-entries-with-repeat-saves.md): `hold-person`, `hold-monster` and `slow` get `until_save {wis, concentration: true}` and `sunburst` gets `until_save {con}` in place of `minutes: 1`, with their repeat-save agent clauses and the 1-minute cap dropped; `fear`, the two dominates, `befuddlement` and `power-word-stun` keep agent clauses; Polymorph's unsupported clause is deleted
- [Build roll modifier refusal in spell entries](tickets/061-build-roll-modifier-refusal-in-spell-entries.md): a spell entry holding a `roll_modifier` anywhere fails to load, naming the id and path and pointing to `timed_modifier`; `holds_roll_modifier` walks `on_end`, so stat blocks refuse it too, and `check_homebrew_list` checks it; only `engine_version` moved in the baselines (engine 0.1.63)
- [Build source-anchored end-of-turn durations](tickets/047-build-source-anchored-end-of-turn-durations.md): `until_end_of_source_next_turn` and `until_end_of_source_turn` exist, ungated, with a round-clock fallback when the source is missing or leaves the order and the `passed` loop moved out of the `round_durations` guard; no SRD entry uses them and only `engine_version` moved in the baselines (engine 0.1.65, tactics policy stays v8)
- [Build SRD repeat-save entries](tickets/063-build-srd-repeat-save-entries.md): `hold-person`, `hold-monster` and `slow` end on `until_save {wis, concentration: true}` and `sunburst` on `until_save {con}`, with Polymorph's repeat-save clauses removed; the curve moved in 82 of 620 cells with no band change, Hold Person lift fell 0.0517 to 0.0367, and the panel moved at 4 of 9 levels, shifting unrelated headlines too; party blocks embed spell clauses, so any ticket that edits clauses in `effects.json` needs its own party-block regeneration step (engine 0.1.66)
- [Ignored assumption on a modeled ability does nothing](tickets/065-ignored-assumption-on-a-modeled-ability-does-nothing.md): batch, its replay and spell lift refuse an `abilities.<id>` assumption that has nothing to resolve or names no ability, before any fight; `ignored` never switches a modeled ability off (edit a copy of the stat block); the label becomes "Left out by assumption"; no ADR, no numbers move
- [Distance on spell-cast triggers](tickets/068-distance-on-spell-cast-triggers.md): `spell_cast` gains an optional `within_feet` read through ADR 0017 (5 or less engaged, longer or absent anywhere, 0 refused), read once per option when windows are listed; target-relative shapes are refused at intake; engine version moves, policy and fingerprints stay
- [Mage still reads easier than before counters](tickets/051-mage-still-reads-easier-than-before-counters.md): a counter from a per-day pool shared with a reserve-priced reaction such as Shield also pays `use` = the reaction reserve when the pool's uses left after it are fewer than the rounds left (policy v9), with an unconditional charge as the measured fallback; the build must hold counters-on within 30 of 1000 party wins of counters-off for the Mage and Archmage
- [Spell-cast reactions that counter nothing](tickets/052-spell-cast-reactions-that-counter-nothing.md): batch scores each spell-cast reaction as `p × V + E` (E its other effects through `effect_value`) and takes the option with the best net over reserve, use and cost, dropping any option the engine would refuse through a shared legality predicate; batch only (policy v10, ADR 0019)
- [Build concentration-tied repeat saves](tickets/058-build-concentration-tied-repeat-saves.md): `until_save` gains `concentration: bool`, ending an instance on a successful repeat save or when its source's concentration ends, through one `held_by_concentration` predicate; a spell entry with `concentration: false` that holds the flag is refused at load; only `engine_version` moved in the baselines (engine 0.1.64)
- [Counters on revives the party would redo](tickets/066-counters-on-revives-the-party-would-redo.md): a counter values a held revive the party can redo at 1x the revived ally's threat, not 2x; "can redo" is `engine::ability_ready` for the casting ability, so the cast origin travels on the reaction window; 064 ships it with v9's use charge.
- [Build shared-pool counter pricing](tickets/064-build-shared-pool-counter-pricing.md): counter use charge (policy v9) plus 066's one-round revive value built; the 051 yardstick passes with the gated rule, no fallback; the Lich control is met per 066 (one Lich cell moved, 3 to 4 wins of 100, and the A/B at levels 15 to 17 is inside the 30-win bound). Engine 0.1.69.
- [Build distance on spell-cast triggers](tickets/069-build-distance-on-spell-cast-triggers.md): `spell_cast` takes an optional `within_feet`; the loader refuses 0; `spell_cast_windows` drops out-of-range options before the ready check. Engine 0.1.67.
- [Build refusal of ability assumptions that resolve nothing](tickets/070-build-refusal-of-ability-assumptions-that-resolve-nothing.md): batch, its replay and spell lift refuse an `abilities.<id>` assumption with nothing to resolve; the report label is "Left out by assumption". Engine 0.1.68.
- [Build spell-cast reaction effect pricing](tickets/067-build-spell-cast-reaction-effect-pricing.md): batch scores each spell-cast reaction `S = p × max(V,0) + E` and takes the best net over reserve, use and cost (policy v10); one engine legality predicate is shared with the policy; an unengaged melee reaction attack is valued as resolved because the engine has no engagement check. Baselines moved only in version fields, 0 wins changed. Engine 0.1.70.
- [Engagement on a reaction melee attack](tickets/071-engagement-on-a-reaction-melee-attack.md): `spell_cast_windows` no longer lists a spell-cast reaction whose melee attack (no range, at top level or in a bound cast) can't reach an unengaged caster. It reads engagement once, when the cast is held, as it does `within_feet`; reach counts only through engagement; a mixed option is dropped whole. Policy stays v10.
- [Build engagement on a reaction melee attack](tickets/072-build-engagement-on-a-reaction-melee-attack.md): built as 071 decided. `spell_cast_windows` drops a spell-cast reaction option whose melee attack can't reach an unengaged caster (`reaction_melee_cannot_reach`). Engine 0.1.72, policy v10 unchanged; baselines moved only in `engine_version`, no win changed in any cell. ADRs 0017 and 0019, CONTEXT and live docs updated.
- [Round durations after the source leaves initiative](tickets/060-round-durations-after-the-source-leaves-initiative.md): each source tick in `tick_source_rounds` also moves `started_round` on by one, so `started_round + remaining` stays the original end round and a `rounds: N` effect no longer ends early when its source leaves the order. A test reproduced the early end first. Engine 0.1.73, policy unchanged; baselines moved only in `engine_version`. ADR 0005 and CHANGELOG updated.
- [Build SRD area shapes](tickets/048-build-srd-area-shapes.md): fireball (sphere 20) and shatter (sphere 10) from `target_point`, burning-hands (cone 15) and lightning-bolt (line 100x5) from `self_` now carry Area effects. Engine 0.1.74. Curve moved 91 cells (19 up, 72 down, none crossed 50 wins; cause of the mostly-downward moves not investigated); panel changed at 10 level/shape slots; spell lift: fireball P5 -0.060 to +0.042, lightning-bolt P5 -0.110 to +0.088, burning-hands P1 +0.072 to +0.138, shatter P3 -0.003 to +0.093. Audit was a single seat (Claude 8).
- [Build batch target fill](tickets/050-build-batch-target-fill.md): every batch plan fills a capped spell's targets up to its cap at the cast level (`plan_for`, `modifier_plan`, `heal_plan`), the cap read through the engine's `TargetCount`; reason reads `bless on a, b, c (3 of 3)`. Policy v11, engine 0.1.75. Curve: 184 of 620 cells moved (party wins up in 149, down in 33; 21 band changes, all to an easier band); panel swapped a member in 11 of 18 slots; spell baseline moved 182 of 214 rows, mixed with the new panel so the two causes are not separated. Audit was a single seat (Claude 8, round 3). Hold Person's humanoid-only limit is not read: see 073.
- [Build target caps on spells with no effects](tickets/062-build-target-caps-on-spells-with-no-effects.md): `SpellEffect::raises_cap` is the one definition of a cap-raising rule, so an index-free `extra_targets` rule is allowed only on an entry with no effects and no delayed effects. fly has `target_count: 1` and takes 1 id at level 3 and 2 at level 4; teleport and etherealness stay uncapped. Only fly's upcast rows moved in the spell baseline. Engine 0.1.71.
- [Batch planner pads a target the spell cannot affect](tickets/073-batch-planner-pads-a-target-the-spell-cannot-affect.md): the planner and engine read a saving throw's `creature_type_gate` through `SavingThrow::reaches`, so a plan never lists a target the cast would skip; `hold-person` carries `["humanoid"]` (policy v12, engine 0.1.76; curve 77 of 620 cells moved, up 11, down 57, equal 9, no band change)
- [Hold Monster has no Undead exclusion](tickets/074-hold-monster-has-no-undead-exclusion.md): `hold-monster` carries a new `creature_type_exclude: ["undead"]` deny list (whole-word match, so "swarm of tiny undead" is out but "swarm of tiny beasts" is in); `SavingThrow::reaches` is allowed and not excluded (policy v13, engine 0.1.77; curve and panel moved no cells, spell lift 1 of 355 rows)
- [Cast card warns when a target is gated out](tickets/075-cast-card-warns-when-a-target-is-gated-out.md): `bench spell` prints a `Reaches only <types> creatures` line for a type-gated save and, with `--caster`, a `Warning:` line naming the active combatants the gate skips; one `cast_card::rules_out` predicate serves the card and the planner (card output only, no regen)
- [Gated saves in Area, modifier and heal plans](tickets/076-gated-saves-in-area-modifier-and-heal-plans.md): one shared `type_barred` closure per plan, which looks through an Area's own save, is read by `plan_for`, `area_plan`, `modifier_plan` and `heal_plan`, so a plan never lists a target a gated save would skip (the area plan drops barred allies too); no version bump, no cell moved, no regen
- [Persistent zone and aura spells](tickets/080-persistent-zone-and-aura-spells.md): a zone is a new effect variant whose origin sets its kind (an aura read from engagement and band, or a placed zone with a roster from the cast), plus an `escape` key, `actions: none` behind a condition's `while` key, and planner valuation; 9 of 13 spells fit, Guardian of Faith and Sleet Storm stay out. Builds: 084 to 090.
- [Summon and conjure spells](tickets/081-summon-and-conjure-spells.md): creature summons (Summon Dragon, Giant Insect, Animate Objects) are combatants acting right after the summoner, commanded free or by Bonus Action, vanishing on end, never counted as casualties, and a side left with only summons loses; Spiritual Weapon, Arcane Hand, Arcane Sword and Conjure Fey become a repeat Bonus Action; Conjure spells are zones; form replacement is out of scope (new ADR "Summoned combatants"). Builds: 091 to 096.
- [Barrier, cage and terrain spells](tickets/082-barrier-cage-and-terrain-spells.md): no grid; a `seal` effect with win-by-seal, `wall` zones with batch step-out, caster-turn zone moments with `turns` and `pick`, and `break_concentration`; terrain goes to agent clauses; Reverse Gravity and the terrain-only spells are out. Builds: 098 to 103.
- [Confusion random behavior](tickets/083-confusion-random-behavior.md): Confusion uses a closed-data behavior table modifier (`nothing`/`move_away`/`attack_random`/`normal`) plus a `bonus_actions` block and the existing `reactions` block under one repeat save; the engine rolls the table die at turn start in both modes and refuses commands outside the rolled behavior; batch values it at 0.70. Build: 097.
- [Build plain save-damage spells](tickets/077-build-plain-save-damage-spells.md): Eight plain save-damage spells modelled with the existing vocabulary (Flame Strike, Circle of Death, Fire Storm as one 20-foot cube, Harm, Freezing Sphere, Blight, Inflict Wounds on SRD 5.2.1 rules, Thunderwave); four left out for missing vocabulary; engine 0.1.78, baseline regenerated once.
- [Build escape by action](tickets/085-build-escape-by-action.md): a condition effect's `escape: {check, dc}` lets a creature spend its action on a check to end its own condition; live `escape` command and `bench escape`; the batch takes the escape only when condition factor x next-round plan x check chance x zone pass chance beats the best plan; zone pass chance is a 1.0 stub until Build zones (084) lands; no version bump, no regen.
- [Build zones](tickets/084-build-zones.md): `zone` effect variant built (aura and placed zone, five moments, once-per-turn record, live `bench zone enter|leave`); concentration zones always end with concentration; ADR 0025; engine stays 0.1.78; no schema or baseline moved.
- [Build caster-turn zone moments](tickets/100-build-caster-turn-zone-moments.md): zones gain `source_start_turn` and `source_end_turn` moments, `turns`, `pick` (taken once per pass), a shared `cast` roster, and `break_concentration` (allowed in `on_failure` and as a zone effect); the planner reads none of it yet; no regen; ADR 0025 section.
- [Conjure spells as zones](tickets/096-conjure-spells-as-zones.md): Conjure Animals and Celestial are placed zones the caster moves with a new `move: with_caster` key (re-picked at the caster's turn start); Conjure Elemental is a placed zone with a new `hold: 1` key and its 4d8 repeat damage waits on 106; Celestial runs two zones on one roster using a new `spares: opponents` for the healing light; Minor Elementals is a 079 damage rider with a `within` aura gate and fixed Acid; Woodland Beings stays in 088 as 080 placed it; 090 should reuse `move` for Moonbeam. Builds: 110 to 114.
- [Build summoned combatants](tickets/091-build-summoned-combatants.md): summons are combatants built from an inline stat block template, capped at 10 at load, slotted right after the summoner in initiative, vanishing instead of dying and never counted as casualties (ADR 0026); engine stays 0.1.78; batch never plays `command` (owned by 092)
- [Build save-or-suck condition spells](tickets/078-build-save-or-suck-condition-spells.md): six spells modelled with the existing vocabulary (banishment, hideous-laughter, irresistible-dance, blindness-deafness, color-spray, sunbeam); six left out (phantasmal-killer, flesh-to-stone, eyebite, divine-word, maze, bestow-curse), each pinned by a test and surfaced as 115 to 120; Irresistible Dance's action-costing save and Hideous Laughter's damage-triggered save surfaced as 121 and 122, Sunbeam's later Lines as 123. Engine 0.1.79. One baseline regeneration: curve moved only in `engine_version`, panel in `engine_version` and its effects fingerprint, spell lift now 108 spells with no old row changed. Audit was a two-seat council (Claude 8, Gemini 8).
- [Build movable zones](tickets/110-build-movable-zones.md): `move: with_caster` on placed zones only; from the caster's second turn `tactics::zone_repick` re-runs the area pick at turn start and ties keep current members; each movable zone of one cast is picked on its own; a roster change logs `zone_move`; no live command; no regen; no batch test until 086.
- [Build held and ally-only zones](tickets/111-build-held-and-ally-only-zones.md): held zones tag the conditions they apply and count living holders; a repeat save writes the once-per-turn record only for a held zone; `spares: opponents` filters placed zones to the caster's side and an ally-only aura reads engaged allies; the ally planner is left to a later ticket.
- [Batch policy for summons](tickets/092-batch-policy-for-summons.md): policy v14 values a summon cast as damage per round over the buff horizon, the command Bonus Action as the damage its summons deal if commanded against a Dodge worth 0, and a concentration cast as losing the summons it dismisses; soak and control are unvalued (ADR 0012 known bias).
- [Build self and ally buffs and damage riders](tickets/079-build-self-and-ally-buffs-and-damage-riders.md): Shield of Faith, Blur and Holy Aura are modeled with a new `attacks_against` modifier target (advantage/disadvantage only; ADR 0027, engine 0.1.80); Hex, Hunter's Mark, Divine Smite, Stoneskin, Enlarge/Reduce and Vampiric Touch stay out and are pinned absent by a test, surfaced as 125 to 128.
- [Reject zero-valued zone durations at load](tickets/109-reject-zero-valued-zone-durations-at-load.md): `check_zones` refuses zone duration 0 in all four units (rounds, minutes, hours, days); load-time only, no engine bump, no regen. Report: [109 report](assets/109-reject-zero-valued-zone-durations-at-load-report.md).
- [Build zone planning and Spirit Guardians](tickets/086-build-zone-planning-and-spirit-guardians.md): zone cast = `appear` value + net trigger value per round over the buff horizon (opponents minus allies), weighted by the chance concentration holds; auras project at `near` and are worth 0 at `far`; no recast and no stacked concentration zone; Spirit Guardians halves Speed as an agent clause; policy v15, engine 0.1.81, ADR 0028. Report: [086 report](assets/086-build-zone-planning-and-spirit-guardians-report.md).
- [Build repeat spell attacks](tickets/094-build-repeat-spell-attacks.md): Repeat grant built: a spell entry flag `repeat: true` (concentration spells with only `attack` and `saving_throw` effects) arms a `RepeatGrant` at the end of the cast turn, and the Bonus Action `repeat` replays the effects at the cast level with no slot; batch scores it as an attack plan and credits the cast with `repeat_gain`. Spiritual Weapon and Arcane Hand move to the flag, `arcane-sword` and `conjure-fey` are added; policy v16, engine 0.1.83, ADR 0030; baselines regenerated once, 148 of 430 spell-lift rows moved. Report: [094 report](assets/094-build-repeat-spell-attacks-report.md).
- [Add an end-to-end batch test of the movable-zone re-pick](tickets/124-add-an-end-to-end-batch-test-of-the-movable-zone-re-pick.md): Two `replay_fight` tests in `bench-core/tests/movable_zone_repick.rs` show the re-pick runs at the caster's turn start, never on the cast turn, and logs `zone_move` only on a roster change; the keep-current tie-break is pinned by a unit test. No engine defect found. Report: [124 report](assets/124-add-an-end-to-end-batch-test-of-the-movable-zone-re-pick-report.md).
- [Skill: zone spells at intake](tickets/089-skill-zone-spells-at-intake.md): Zone intake text lives in a new `references/spell-zones.md` of the homebrew-bench skill, covering zone versus area, entry keys, the moments table, `spares`, `pick`, `turns`, `escape` and one flag table for what stays an agent clause; it says nothing about `while` or `actions: none` (087 is not built). Live mode and batch reports are left to 132. Report: [089 report](assets/089-skill-zone-spells-at-intake-report.md).
- [On-hit damage riders: Hex, Hunter's Mark and Divine Smite](tickets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md): A damage rider is a timed modifier, `ExtraDamage { dice, type, from, attack }` (`from: source` is a mark, `from: bearer` rides the attacker's hits), which fires on attack-roll hits and doubles on a crit. Divine Smite is an own-hit window: a spell entry with `trigger: hit_with_attack_roll` opens to the attacker after its hit stands and before damage; batch smites when the value beats the resource cost. Builds 133 to 135, with 136 for the other SRD on-hit spells. Report: [125 report](assets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite-report.md).
- [Eldritch Blast multi-beam targeting](tickets/104-eldritch-blast-multi-beam-targeting.md): Model Eldritch Blast exactly, one attack roll per beam, with two new vocabulary keys: `per_tier` cantrip scaling (steps at caster levels 1, 5, 11, 17) and `split: true` casts, where effect i resolves against its own target id (1 id or exactly N). Scorching Ray and Magic Missile become split casts; batch spreads a split plan greedily. Build: 137. Report: [104 report](assets/104-eldritch-blast-multi-beam-targeting-report.md).
- [Sorcerous Burst exploding dice](tickets/105-sorcerous-burst-exploding-dice.md): Add `Damage.explode` (cap `spellcasting_modifier` or N, max-face trigger, chained, shared per damage roll) and widen `Damage.type` to `{"choose": [types]}` (one choice per cast, set by `--damage-type` live, picked by the planner in batch); schema_version stays 1. Sorcerous Burst is modelled with both. Chromatic Orb's leap goes to 139; build: 138. Report: [105 report](assets/105-sorcerous-burst-exploding-dice-report.md).
- [Weird fear plus repeating damage](tickets/106-weird-fear-plus-repeating-damage.md): Yes: `repeat_damage: [Damage]` on a saving throw, dealt once per failed repeat-save group at the end of the bearer's turn, with `extra_dice` upcast reaching it; the planner adds average repeat damage times the sum of p^k over the horizon. Weird, Phantasmal Killer and Conjure Elemental depend on it. Builds: 141 and 142; ticket 115 is covered. Report: [106 report](assets/106-weird-fear-plus-repeating-damage-report.md).
- [Delayed Blast Fireball growth](tickets/107-delayed-blast-fireball-growth.md): No: growth does not join the vocabulary. Delayed Blast Fireball is a level-7 `concentration: true` sphere with one growth step folded in (13d6), and ADR 0005 gains a "Folded mechanics" rule that homebrew intake may follow only for a spell matching the pattern exactly. Build: 140. Report: [107 report](assets/107-delayed-blast-fireball-growth-report.md).
- [Skill: zones in live mode and batch reports](tickets/132-skill-zones-in-live-mode-and-batch-reports.md): Zone spells are documented for live mode and batch reports: live-mode.md "Zone spells", spell-batch.md "Zone spell" and pointers into spell-zones.md; `while` and `actions: none` stay out. Report: [132 report](assets/132-skill-zones-in-live-mode-and-batch-reports-report.md).
- [Actions a spell grants while it lasts](tickets/090-actions-a-spell-grants-while-it-lasts.md): `repeat: "bonus_action" | "action"` with area repeats (Call Lightning, Sunbeam, Vampiric Touch) and `move: "action" | "bonus_action"` with a `moved_into` ram on the first opponent (Moonbeam, Flaming Sphere); concentration only, armed at finish_turn; no new ADR (builds amend 0030 and 0025). Builds 143 to 145. Report: [090 report](assets/090-actions-a-spell-grants-while-it-lasts-report.md).
- [Chromatic Orb leap on matching dice](tickets/139-chromatic-orb-leap-on-matching-dice.md): Optional `leap {"max": "cast_level" | N}` on attack effects; fires when two or more of the effect's own damage dice match (crit-doubled too); each leap is a new attack and damage on an untargeted opponent, no range field; load refuses leap with explode, split or repeat, a second leap effect, and cast_level on cantrips; the planner uses the exact chain value; schema_version 1, no ADR. Build: 146. Report: [139 report](assets/139-chromatic-orb-leap-on-matching-dice-report.md).
- [Flesh to Stone three-save count](tickets/116-flesh-to-stone-save-count.md): `saving_throw.save_count {successes (default 1), failures, conditions}`: at the failure count the group's instances end and the conditions land; one-group loader rule from 106; no flag, ignored with repeat_saves off; planner DP over (s, f); Flesh to Stone is 3/3 Petrified (concentration), petrifying monsters 1/2; no ADR (ADR 0005 subsection). Builds 147 to 149. Report: [116 report](assets/116-flesh-to-stone-save-count-report.md).
- [Build on-hit damage riders](tickets/133-build-on-hit-damage-riders.md): 125's B1 vocabulary built: the `extra_damage` rider (`from: source` marks and `from: bearer`), crit doubling, `extra_dice` reaching the rider, `weapon` and `melee_weapon` filters (a `by_spell` flag, so repeats, zone moments and delayed effects count as a spell's attack), Hex and Hunter's Mark entries, mark-before-Action and the recast rule. A mark is valued against the top-ranked opponent only (a known bias, build 150). Policy v17, engine 0.1.84, ADR 0031. Report: [133 report](assets/133-build-on-hit-damage-riders-report.md).
- [Fix holy-aura bearer to match the SRD range Self](tickets/130-fix-holy-aura-bearer-to-match-the-srd-range-self.md): Both holy-aura timed modifiers now carry `bearer: "self"` (SRD range Self); only the effects fingerprint moved, no lift row moved; no engine bump, no ADR. Report: [130 report](assets/130-fix-holy-aura-bearer-to-match-the-srd-range-self-report.md).
- [Credit zone damage and healing to the casting spell in batch stats](tickets/131-credit-zone-damage-and-healing-to-the-casting-spell-in-batch-stats.md): `tally_casts` credits a party zone's damage and healing to its casting spell; span opens at the `zone` event (spell parsed from `ZONE <spell> (`) and ends at a non-effect event or a second `save`; engine 0.1.86, no policy bump; the 7 spirit-guardians spell-lift rows moved damage_per_cast from 0.0 to 27.72..112.64. Report: [131 report](assets/131-credit-zone-damage-and-healing-to-the-casting-spell-in-batch-stats-report.md).
- [Build repeat-save damage](tickets/141-build-repeat-save-damage.md): `saving_throw.repeat_damage` resolves once per failed group at the repeat-save moment, with live dice, upcast extra_dice and planner valuation; policy v18, engine 0.1.85, ADR 0032; a record left by a condition that ended another way waits for the next repeat save to drop. Report: [141 report](assets/141-build-repeat-save-damage-report.md).
- [Build the no-action modifier and Stinking Cloud](tickets/087-build-the-no-action-modifier-and-stinking-cloud.md): `actions: none` and the condition `while` key are built and valued at 0.75 (a standalone modifier too); Stinking Cloud is modelled, engine 0.1.87, policy v18, one new spell baseline row (ADR 0034). Report: [087 report](assets/087-build-the-no-action-modifier-and-stinking-cloud-report.md)
- [Build save counts](tickets/147-build-save-counts.md): `saving_throw.save_count` built in loader, engine, live events and planner per 116, no entries or regen, policy stays v18. Report: [147 report](assets/147-build-save-counts-report.md)
- [Divine Word hit point bands](tickets/118-divine-word-hit-point-bands.md): yes, a `hit_point_bands` effect (`bands: [{max, effects}]` plus optional `otherwise`) reads each target's current Hit Points once and applies the first band that fits; a new `dies` effect kills without damage; a written `hp_gate` is refused; Divine Word is modelled with `spares: chosen` on areas; no policy or `RULES_EPOCH` bump; ADR 0005 bullet in the first build. Report: [118 report](assets/118-divine-word-hit-point-bands-report.md)
- [Build Hit Point bands](tickets/151-build-hit-point-bands.md): `hit_point_bands` and `dies` built as 118 decided, and also refused under an area in a damaging save; engine 0.1.88. Report: [151 report](assets/151-build-hit-point-bands-report.md)
- [Eyebite retarget each turn](tickets/117-eyebite-retarget-each-turn.md): yes, modelled in full with 090's `repeat: "action"`, a new `choose_one` effect (`--choose` in live mode, best variant in batch) and `immunity_after_success: true` on repeating spells; a choice is refused where no option can be named; Blindness/Deafness moves onto `choose_one`; no new ADR. Report: [117 report](assets/117-eyebite-retarget-each-turn-report.md)
- [Maze Study-action Intelligence escape](tickets/119-maze-study-action-intelligence-escape.md): the escape is an `intelligence_investigation` check on an optional `seal.escape`; success ends the spell; a seal that can still be escaped does not win before the round cap; Banishment becomes seal plus Incapacitated. Report: [119 report](assets/119-maze-study-action-intelligence-escape-report.md)
- [Build choose-one effects](tickets/158-build-choose-one-effects.md): `choose_one` is in the schema, loader, engine and planner with `bench action --choose`, Blindness/Deafness uses it, and only its 8 lift rows were restamped (`RULES_EPOCH` unchanged).
- [Bestow Curse choice among four curses](tickets/120-bestow-curse-choice-of-curses.md): yes, modelled in full with `choose_one` and nine flat options (six ability curses, then attack, Dodge and damage); four new pieces: `attack_rolls_against_source`, `spell_damage: true` on a mark, a turn-start modifier (`turn_start` with `on_turn_start`) and `forced_dodge`; upcasts without concentration stay clause text.
- [Irresistible Dance repeat save costs an action](tickets/121-irresistible-dance-repeat-save-costs-an-action.md): yes, as an `escape` whose check is a saving throw (`escape: {check: {save: wis}, dc: spell}`) on one Charmed condition, with Speed 0, both Disadvantages and the attackers' Advantage in its `while`; `while` modifiers get tied to the ability; batch almost never tries the escape while the target has a usable plan (recorded as a bias); no new ADR.

## Not yet specified

- Caster-directed control spells (Dominate Beast, Compulsion, Command): the caster picks the target's action, unlike Confusion's random table. Surfaced by [083](tickets/083-confusion-random-behavior.md); state it sharply once [Build behavior tables and Confusion](tickets/097-build-behavior-tables-and-confusion.md) lands.
- Damage that grows while a spell is held; revisit when folding one growth step cannot price a homebrew spell's hold (a live held bead belongs with it). Source: [107](tickets/107-delayed-blast-fireball-growth.md).
- Spells whose cast only readies an attack usable on the cast turn (Produce Flame, Flame Blade). Source: [090](tickets/090-actions-a-spell-grants-while-it-lasts.md).

## Out of scope

- Homebrew items, classes, subclasses, feats, species and backgrounds: separate future maps. The design should not block them ([archived map](../../archive/homebrew-bench-map.md), Out of scope).
- Monster testing: built and closed in the archived map. This map changes it only where a spell touches it.
- Non-combat play and the prose rules reference, as in the archived map.

## Frontier

Open, unblocked, unclaimed tickets. None blocks the destination.

- [Build the remaining zone entries](tickets/088-build-the-remaining-zone-entries.md)
- [SRD summon entries](tickets/093-srd-summon-entries.md)
- [Build behavior tables and Confusion](tickets/097-build-behavior-tables-and-confusion.md)
- [Build sealed-off enclosures](tickets/098-build-sealed-off-enclosures.md)
- [Wire the zone save chance into zone pass chance](tickets/108-wire-the-zone-save-chance-into-zone-pass-chance.md)
- [Build Earthquake and Storm of Vengeance](tickets/101-build-earthquake-and-storm-of-vengeance.md)
- [Build wall zones and Grease](tickets/102-build-wall-zones-and-grease.md)
- [Build Conjure Animals and Conjure Celestial](tickets/112-build-conjure-animals-and-celestial.md)
- [Build Conjure Elemental](tickets/113-build-conjure-elemental.md)
- [Build Weird and Phantasmal Killer entries](tickets/142-build-weird-and-phantasmal-killer-entries.md)
- [Hideous Laughter damage-triggered repeat save](tickets/122-hideous-laughter-damage-triggered-repeat-save.md)
- [Sunbeam later Lines each turn](tickets/123-sunbeam-later-lines-each-turn.md)
- [Build the Stoneskin temporary resistance modifier](tickets/126-build-the-stoneskin-temporary-resistance-modifier.md)
- [Build Enlarge/Reduce: read damage_rolls and model size](tickets/127-build-enlarge-reduce-read-damage-rolls-and-model-size.md)
- [Foresight reuses attacks_against](tickets/129-foresight-reuses-attacks-against.md)
- [Build exploding dice, chosen damage type and Sorcerous Burst](tickets/138-build-exploding-dice-chosen-damage-type-and-sorcerous-burst.md)
- [Build Delayed Blast Fireball as a folded 13d6 sphere](tickets/140-build-delayed-blast-fireball-as-a-folded-13d6-sphere.md)
- [Build action and area repeats](tickets/143-build-action-and-area-repeats.md)
- [Build Conjure Minor Elementals](tickets/114-build-conjure-minor-elementals.md)
- [Build the own-hit window and Divine Smite](tickets/134-build-the-own-hit-window-and-divine-smite.md)
- [Move a Hex or Hunter's Mark mark](tickets/135-move-a-hex-or-hunters-mark-mark.md)
- [Build split casts and cantrip tier scaling](tickets/137-build-split-casts-and-cantrip-tier-scaling.md)
- [Value a mark across every target the Action plan hits](tickets/150-value-a-mark-across-every-target-the-action-plan-hits.md)
- [Build Flesh to Stone entry](tickets/148-build-flesh-to-stone-entry.md)
- [Petrifying monster actions use save counts](tickets/149-petrifying-monster-actions-use-save-counts.md)
- [Effects that need a condition on the target](tickets/155-effects-that-need-a-condition-on-the-target.md)
- [Creatures that leave the fight](tickets/156-creatures-that-leave-the-fight.md)
- [Death Ward](tickets/157-death-ward.md)
- [Build Power Word Stun with bands](tickets/152-build-power-word-stun-with-bands.md)
- [Build Divine Word](tickets/153-build-divine-word.md)
- [Save immunity after a success on monster actions](tickets/161-save-immunity-after-a-success-on-monster-actions.md)
- [Forced Dash of a frightened creature](tickets/162-forced-dash-of-a-frightened-creature.md)
- [Phantasmal Force](tickets/165-phantasmal-force.md)
- [Strike plans prefer a band kill over a higher threat](tickets/166-strike-plans-prefer-a-band-kill-over-a-higher-threat.md)
- [Value of conditions that end on damage or overlap](tickets/160-value-of-conditions-that-end-on-damage-or-overlap.md)
- [Build save escapes and switch Irresistible Dance](tickets/167-build-save-escapes-and-switch-irresistible-dance.md)
- [Build source-only attack Disadvantage and spell-damage marks](tickets/168-build-source-only-attack-disadvantage-and-spell-damage-marks.md)

## Build tickets

Blocking in brackets.

- [Spell entry fields](tickets/005-spell-entry-fields.md) (closed)
- [Spell book](tickets/006-spell-book.md) (closed)
- [Live start with homebrew spells](tickets/007-live-start-with-homebrew-spells.md) (closed)
- [Live cast log for homebrew clauses](tickets/008-live-cast-log-for-homebrew-clauses.md) (closed)
- [Cast card](tickets/009-cast-card.md) (closed)
- [Skill: homebrew spell intake and live casting](tickets/010-skill-homebrew-spell-intake-and-live-casting.md) (closed)
- [Batch homebrew clause resolution](tickets/011-batch-homebrew-clause-resolution.md) (closed)
- [Control party and spell panel](tickets/012-control-party-and-spell-panel.md) (closed)
- [Spell lift runner](tickets/013-spell-lift-runner.md) (closed)
- [Model more SRD cantrips](tickets/014-model-more-srd-cantrips.md) (closed)
- [Rounds per round for spell durations](tickets/015-rounds-per-round-for-spell-durations.md) (closed)
- [Spell baseline](tickets/016-spell-baseline.md) (closed)
- [Spell lift report](tickets/017-spell-lift-report.md) (closed)
- [Skill: batch spell testing](tickets/018-skill-batch-spell-testing.md) (closed)
- [Disintegrate damage on a successful save](tickets/019-disintegrate-damage-on-a-successful-save.md) (closed)
- [Build rounds per round](tickets/020-build-rounds-per-round.md) (closed)
- [Build delayed spell effects](tickets/030-build-delayed-spell-effects.md) (closed)
- [Build spell target caps](tickets/031-build-spell-target-caps.md) (closed)
- [Build counter pricing](tickets/034-build-counter-pricing.md) (closed)
- [Countered casts in the lift diagnostic](tickets/035-countered-casts-in-the-lift-diagnostic.md) (closed)
- [Counters value buffs](tickets/036-counters-value-buffs.md) (closed)
- [Build flat save bonuses](tickets/037-build-flat-save-bonuses.md) (closed)
- [Batch pre-cast for long spells](tickets/039-batch-pre-cast-for-long-spells.md) (closed)
- [Live pre-cast at start](tickets/040-live-pre-cast-at-start.md) (closed)
- [Skill: pre-cast spells](tickets/041-skill-pre-cast-spells.md) (closed)
- [Refuse declared homebrew upcasts](tickets/042-refuse-declared-homebrew-upcasts.md) (closed)
- [Build SRD agent clauses on cast](tickets/043-build-srd-agent-clauses-on-cast.md) (closed)
- [Intake flags field on spell entries](tickets/044-intake-flags-field-on-spell-entries.md) (closed)
- [Intake flags in batch reports and log headers](tickets/045-intake-flags-in-batch-reports-and-log-headers.md) (closed)
- [Skill: intake flags field](tickets/046-skill-intake-flags-field.md) (closed)
- [Build source-anchored end-of-turn durations](tickets/047-build-source-anchored-end-of-turn-durations.md) (closed)
- [Build SRD area shapes](tickets/048-build-srd-area-shapes.md) (closed)
- [Build batch target fill](tickets/050-build-batch-target-fill.md) (closed)
- [Batch planner pads a target the spell cannot affect](tickets/073-batch-planner-pads-a-target-the-spell-cannot-affect.md)
- [Build repeat saves](tickets/053-build-repeat-saves.md) (closed)
- [Build concentration-tied repeat saves](tickets/058-build-concentration-tied-repeat-saves.md) (closed)
- [Build repeat save timing](tickets/057-build-repeat-save-timing.md) (closed)
- [Round durations after the source leaves initiative](tickets/060-round-durations-after-the-source-leaves-initiative.md) (closed)
- [Build roll modifier refusal in spell entries](tickets/061-build-roll-modifier-refusal-in-spell-entries.md) (closed)
- [Build target caps on spells with no effects](tickets/062-build-target-caps-on-spells-with-no-effects.md) (closed)
- [Build SRD repeat-save entries](tickets/063-build-srd-repeat-save-entries.md) (closed)
- [Build distance on spell-cast triggers](tickets/069-build-distance-on-spell-cast-triggers.md) (closed)
- [Build refusal of ability assumptions that resolve nothing](tickets/070-build-refusal-of-ability-assumptions-that-resolve-nothing.md) (closed)
- [Build shared-pool counter pricing](tickets/064-build-shared-pool-counter-pricing.md) (closed)
- [Build spell-cast reaction effect pricing](tickets/067-build-spell-cast-reaction-effect-pricing.md) (closed)
- [Build engagement on a reaction melee attack](tickets/072-build-engagement-on-a-reaction-melee-attack.md) (closed)
- [Batch planner pads a target the spell cannot affect](tickets/073-batch-planner-pads-a-target-the-spell-cannot-affect.md) (closed)
- [Hold Monster has no Undead exclusion](tickets/074-hold-monster-has-no-undead-exclusion.md) (closed)
- [Cast card warns when a target is gated out](tickets/075-cast-card-warns-when-a-target-is-gated-out.md) (closed)
- [Gated saves in Area, modifier and heal plans](tickets/076-gated-saves-in-area-modifier-and-heal-plans.md) (closed)
- [Build plain save-damage spells](tickets/077-build-plain-save-damage-spells.md) (closed)
- [Build save-or-suck condition spells](tickets/078-build-save-or-suck-condition-spells.md) (closed)
- [Build self and ally buffs and damage riders](tickets/079-build-self-and-ally-buffs-and-damage-riders.md) (closed)
- [Build zones](tickets/084-build-zones.md) (closed)
- [Build escape by action](tickets/085-build-escape-by-action.md) (closed)
- [Build zone planning and Spirit Guardians](tickets/086-build-zone-planning-and-spirit-guardians.md) (closed)
- [Build the no-action modifier and Stinking Cloud](tickets/087-build-the-no-action-modifier-and-stinking-cloud.md) (closed)
- [Build the remaining zone entries](tickets/088-build-the-remaining-zone-entries.md) (blocked by 086)
- [Skill: zone spells at intake](tickets/089-skill-zone-spells-at-intake.md) (closed)
- [Build summoned combatants](tickets/091-build-summoned-combatants.md) (closed)
- [Batch policy for summons](tickets/092-batch-policy-for-summons.md) (closed)
- [SRD summon entries](tickets/093-srd-summon-entries.md) (blocked by 091, 092)
- [Build repeat spell attacks](tickets/094-build-repeat-spell-attacks.md) (closed)
- [Skill: summon spells](tickets/095-skill-summon-spells.md) (blocked by 091, 092, 093, 094)
- [Build behavior tables and Confusion](tickets/097-build-behavior-tables-and-confusion.md)
- [Build sealed-off enclosures](tickets/098-build-sealed-off-enclosures.md) (blocked by 084, 091)
- [Build seal planning and the enclosure entries](tickets/099-build-seal-planning-and-the-enclosure-entries.md) (blocked by 098)
- [Build caster-turn zone moments](tickets/100-build-caster-turn-zone-moments.md) (closed)
- [Build Earthquake and Storm of Vengeance](tickets/101-build-earthquake-and-storm-of-vengeance.md) (blocked by 100, 086)
- [Build wall zones and Grease](tickets/102-build-wall-zones-and-grease.md) (blocked by 086)
- [Skill: barrier and terrain spells at intake](tickets/103-skill-barrier-and-terrain-spells-at-intake.md) (blocked by 098, 100, 102)
- [Wire the zone save chance into zone pass chance](tickets/108-wire-the-zone-save-chance-into-zone-pass-chance.md) (blocked by 084)
- [Reject zero-valued zone durations at load](tickets/109-reject-zero-valued-zone-durations-at-load.md) (closed)
- [Build movable zones](tickets/110-build-movable-zones.md) (closed)
- [Build held and ally-only zones](tickets/111-build-held-and-ally-only-zones.md) (closed)
- [Build Conjure Animals and Conjure Celestial](tickets/112-build-conjure-animals-and-celestial.md) (blocked by 110, 111, 086)
- [Build Conjure Elemental](tickets/113-build-conjure-elemental.md) (blocked by 111, 086)
- [Build Conjure Minor Elementals](tickets/114-build-conjure-minor-elementals.md)
- [Phantasmal Killer repeating damage](tickets/115-phantasmal-killer-repeating-damage.md) (closed)
- [Flesh to Stone three-save count](tickets/116-flesh-to-stone-save-count.md) (closed)
- [Eyebite retarget each turn](tickets/117-eyebite-retarget-each-turn.md)
- [Maze Study-action Intelligence escape](tickets/119-maze-study-action-intelligence-escape.md)
- [Bestow Curse choice among four curses](tickets/120-bestow-curse-choice-of-curses.md)
- [Irresistible Dance repeat save costs an action](tickets/121-irresistible-dance-repeat-save-costs-an-action.md)
- [Hideous Laughter damage-triggered repeat save](tickets/122-hideous-laughter-damage-triggered-repeat-save.md)
- [Sunbeam later Lines each turn](tickets/123-sunbeam-later-lines-each-turn.md)
- [Add an end-to-end batch test of the movable-zone re-pick](tickets/124-add-an-end-to-end-batch-test-of-the-movable-zone-re-pick.md) (closed)
- [On-hit damage riders: Hex, Hunter's Mark and Divine Smite](tickets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md) (closed)
- [Build the Stoneskin temporary resistance modifier](tickets/126-build-the-stoneskin-temporary-resistance-modifier.md)
- [Build Enlarge/Reduce: read damage_rolls and model size](tickets/127-build-enlarge-reduce-read-damage-rolls-and-model-size.md)
- [Build Vampiric Touch lifesteal](tickets/128-build-vampiric-touch-lifesteal.md) (blocked by 094, 143)
- [Foresight reuses attacks_against](tickets/129-foresight-reuses-attacks-against.md)
- [Fix holy-aura bearer to match the SRD range Self](tickets/130-fix-holy-aura-bearer-to-match-the-srd-range-self.md) (closed)
- [Credit zone damage and healing to the casting spell in batch stats](tickets/131-credit-zone-damage-and-healing-to-the-casting-spell-in-batch-stats.md) (closed)
- [Skill: zones in live mode and batch reports](tickets/132-skill-zones-in-live-mode-and-batch-reports.md) (closed)
- [Build on-hit damage riders](tickets/133-build-on-hit-damage-riders.md) (closed)
- [Build the own-hit window and Divine Smite](tickets/134-build-the-own-hit-window-and-divine-smite.md)
- [Move a Hex or Hunter's Mark mark](tickets/135-move-a-hex-or-hunters-mark-mark.md)
- [Other SRD on-hit spells: Divine Favor, Searing Smite, Shining Smite, Ensnaring Strike](tickets/136-other-srd-on-hit-spells.md) (blocked by 134)
- [Build split casts and cantrip tier scaling](tickets/137-build-split-casts-and-cantrip-tier-scaling.md)
- [Build exploding dice, chosen damage type and Sorcerous Burst](tickets/138-build-exploding-dice-chosen-damage-type-and-sorcerous-burst.md)
- [Chromatic Orb leap on matching dice](tickets/139-chromatic-orb-leap-on-matching-dice.md) (closed)
- [Build Delayed Blast Fireball as a folded 13d6 sphere](tickets/140-build-delayed-blast-fireball-as-a-folded-13d6-sphere.md)
- [Build repeat-save damage](tickets/141-build-repeat-save-damage.md) (closed)
- [Build Weird and Phantasmal Killer entries](tickets/142-build-weird-and-phantasmal-killer-entries.md)
- [Build action and area repeats](tickets/143-build-action-and-area-repeats.md)
- [Build granted zone moves](tickets/144-build-granted-zone-moves.md) (blocked by 088)
- [Skill: spell-granted actions at intake](tickets/145-skill-spell-granted-actions-at-intake.md) (blocked by 143, 144)
- [Build Chromatic Orb leap](tickets/146-build-chromatic-orb-leap.md) (blocked by 138)
- [Build save counts](tickets/147-build-save-counts.md) (closed)
- [Build Flesh to Stone entry](tickets/148-build-flesh-to-stone-entry.md) (blocked by 147)
- [Petrifying monster actions use save counts](tickets/149-petrifying-monster-actions-use-save-counts.md) (blocked by 147)
- [Value a mark across every target the Action plan hits](tickets/150-value-a-mark-across-every-target-the-action-plan-hits.md)
- [Build Hit Point bands](tickets/151-build-hit-point-bands.md) (closed)
- [Build Power Word Stun with bands](tickets/152-build-power-word-stun-with-bands.md) (blocked by 151)
- [Build Divine Word](tickets/153-build-divine-word.md) (blocked by 151)
- [Areas of chosen creatures spare allies](tickets/154-areas-of-chosen-creatures-spare-allies.md) (blocked by 153)
- [Build choose-one effects](tickets/158-build-choose-one-effects.md) (closed)
- [Build Eyebite entry](tickets/159-build-eyebite-entry.md) (blocked by 158, 143)
- [Build seal escapes](tickets/163-build-seal-escapes.md) (blocked by 098, 099)
- [Build Maze and switch Banishment to a seal](tickets/164-build-maze-and-switch-banishment-to-a-seal.md) (blocked by 163)
- [Build save escapes and switch Irresistible Dance](tickets/167-build-save-escapes-and-switch-irresistible-dance.md)
- [Build source-only attack Disadvantage and spell-damage marks](tickets/168-build-source-only-attack-disadvantage-and-spell-damage-marks.md) (blocked by 158)
- [Build turn-start modifiers and the forced Dodge](tickets/169-build-turn-start-modifiers-and-the-forced-dodge.md) (blocked by 158, 168)
- [Build Bestow Curse entry](tickets/170-build-bestow-curse-entry.md) (blocked by 158, 169)


### Grilling tickets

- Open: [Dodge as an action any creature can take](tickets/171-dodge-as-an-action-any-creature-can-take.md) (blocked by 158, 169), [Value of conditions that end on damage or overlap](tickets/160-value-of-conditions-that-end-on-damage-or-overlap.md), [Strike plans prefer a band kill over a higher threat](tickets/166-strike-plans-prefer-a-band-kill-over-a-higher-threat.md), [Phantasmal Force](tickets/165-phantasmal-force.md), [Forced Dash of a frightened creature](tickets/162-forced-dash-of-a-frightened-creature.md), [Save immunity after a success on monster actions](tickets/161-save-immunity-after-a-success-on-monster-actions.md), [Other SRD on-hit spells: Divine Favor, Searing Smite, Shining Smite, Ensnaring Strike](tickets/136-other-srd-on-hit-spells.md) (blocked by 134), [Effects that need a condition on the target](tickets/155-effects-that-need-a-condition-on-the-target.md), [Creatures that leave the fight](tickets/156-creatures-that-leave-the-fight.md), [Death Ward](tickets/157-death-ward.md)
- Closed: [Bestow Curse choice among four curses](tickets/120-bestow-curse-choice-of-curses.md), [Irresistible Dance repeat save costs an action](tickets/121-irresistible-dance-repeat-save-costs-an-action.md), [Eyebite retarget each turn](tickets/117-eyebite-retarget-each-turn.md), [Maze Study-action Intelligence escape](tickets/119-maze-study-action-intelligence-escape.md), [Divine Word hit point bands](tickets/118-divine-word-hit-point-bands.md), [Actions a spell grants while it lasts](tickets/090-actions-a-spell-grants-while-it-lasts.md), [Chromatic Orb leap on matching dice](tickets/139-chromatic-orb-leap-on-matching-dice.md), [Flesh to Stone three-save count](tickets/116-flesh-to-stone-save-count.md), [Eldritch Blast multi-beam targeting](tickets/104-eldritch-blast-multi-beam-targeting.md), [Sorcerous Burst exploding dice](tickets/105-sorcerous-burst-exploding-dice.md), [Weird fear plus repeating damage](tickets/106-weird-fear-plus-repeating-damage.md), [Delayed Blast Fireball growth](tickets/107-delayed-blast-fireball-growth.md), [On-hit damage riders: Hex, Hunter's Mark and Divine Smite](tickets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md), [Conjure spells as zones](tickets/096-conjure-spells-as-zones.md), [Persistent zone and aura spells](tickets/080-persistent-zone-and-aura-spells.md), [Summon and conjure spells](tickets/081-summon-and-conjure-spells.md), [Barrier, cage and terrain spells](tickets/082-barrier-cage-and-terrain-spells.md), [Confusion random behavior](tickets/083-confusion-random-behavior.md), [Engagement on a reaction melee attack](tickets/071-engagement-on-a-reaction-melee-attack.md), [Counters on revives the party would redo](tickets/066-counters-on-revives-the-party-would-redo.md), [Target caps on non-attack spells](tickets/021-target-caps-on-non-attack-spells.md), [Counter pricing](tickets/022-counter-pricing.md), [Flat save bonuses on concentration and repeat saves](tickets/023-flat-save-bonuses-on-concentration-and-repeat-saves.md), [Casts before an encounter](tickets/024-casts-before-an-encounter.md), [Declared homebrew upcasts](tickets/025-declared-homebrew-upcasts.md), [SRD agent clauses on cast](tickets/026-srd-agent-clauses-on-cast.md), [Intake flags on spell entries](tickets/027-intake-flags-on-spell-entries.md), [Delayed spell effects](tickets/028-delayed-spell-effects.md), [Caster-anchored end-of-turn durations](tickets/029-caster-anchored-end-of-turn-durations.md), [SRD area spells without an area shape](tickets/033-srd-area-spells-without-an-area-shape.md), [Batch targets up to a spell's cap](tickets/032-batch-targets-up-to-a-spells-cap.md), [Repeat save DC and modifier repeat saves](tickets/038-repeat-save-dc-and-modifier-repeat-saves.md), [Repeat save timing](tickets/054-repeat-save-timing.md), [Durations that end on concentration loss or a repeat save](tickets/055-durations-that-end-on-concentration-loss-or-a-repeat-save.md), [Roll modifiers in spell entries do nothing when cast](tickets/059-roll-modifiers-in-spell-entries-do-nothing-when-cast.md), [Target caps on counted spells with no effects](tickets/049-target-caps-on-counted-spells-with-no-effects.md), [SRD spell entries with repeat saves](tickets/056-srd-spell-entries-with-repeat-saves.md), [Mage still reads easier than before counters](tickets/051-mage-still-reads-easier-than-before-counters.md), [Spell-cast reactions that counter nothing](tickets/052-spell-cast-reactions-that-counter-nothing.md), [Ignored assumption on a modeled ability does nothing](tickets/065-ignored-assumption-on-a-modeled-ability-does-nothing.md), [Distance on spell-cast triggers](tickets/068-distance-on-spell-cast-triggers.md)
