# Unmodeled SRD spells by modeling priority

245 SRD spells have no effects entry. 2 agent pass(es) scored each from its SRD text, averaged, on three scales, 0 to 100: `importance` (changes who wins, cast often), `test_value` (improves the same-level comparison for homebrew spells) and `engine_cost` (how hard to model). Final score = 0.5 x importance + 0.3 x test value + 0.2 x (100 - engine cost). Tiers cut the ranking at the top 15%, 40%, 75%.

A flag marks a row to check: low agent confidence (under 50), two passes that differ by 25 or more on a scale, or the keyword heuristic from `scripts/rank-spells.py` putting it two or more tiers away.

## Tier A (37)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Spirit Guardians | 3 | 82.6 | 96 | 82 | 50 | 94 | Premier level 3 concentration aura; damage plus slow each turn. |  |
| Eldritch Blast | 0 | 78.8 | 85 | 65 | 16 | 85 | Signature warlock cantrip with multiple beams; stays relevant at all levels. | heuristic tier C |
| Banishment | 4 | 78.4 | 84 | 78 | 35 | 85 | Cha save removes a creature from the fight; premier level 4 save-or-suck. |  |
| Confusion | 4 | 77.9 | 91 | 84 | 64 | 85 | Staple level 4 area control; random behavior table needs new engine logic. |  |
| Holy Aura | 8 | 72.4 | 76 | 78 | 45 | 78 | Level 8 party-wide save advantage and attack disadvantage aura. |  |
| Divine Smite | 1 | 71.6 | 80 | 60 | 32 | 82 | Paladin core burst damage on hit; scales with slot level. | heuristic tier C |
| Black Tentacles | 4 | 69.3 | 76 | 71 | 50 | 78 | Area restrain plus damage with concentration; classic level 4 control. |  |
| Weird | 9 | 68.2 | 76 | 64 | 45 | 72 | Level 9 area save-or-damage with fear and repeating damage; strong finisher. |  |
| Maze | 8 | 68.1 | 73 | 66 | 41 | 72 | No-save single-target removal for a fight; escape check is easy to model. | heuristic tier C |
| Irresistible Dance | 6 | 67.4 | 70 | 64 | 34 | 80 | Level 6 save-or-suck with advantage for attackers and repeat save action. |  |
| Cloudkill | 5 | 65.1 | 75 | 66 | 61 | 75 | Concentration moving poison zone with repeat damage; strong level 5 area control. |  |
| Delayed Blast Fireball | 7 | 65.1 | 72 | 65 | 52 | 72 | Huge growing damage nuke; delayed effect with accumulation. |  |
| Conjure Woodland Beings | 4 | 63.8 | 72 | 58 | 48 | 72 | Spirit Guardians-like emanation, 5d8 force, strong level 4 area control. |  |
| Divine Word | 7 | 63.2 | 62 | 66 | 38 | 70 | Save-or-die and stun by HP threshold on many foes. |  |
| Sunbeam | 6 | 63.1 | 70 | 55 | 42 | 72 | Line damage plus blind, repeatable each turn; strong level 6 option. |  |
| Conjure Animals | 3 | 62.9 | 75 | 62 | 66 | 65 | Strong 2024 pack aura, but movable zone needs new engine behavior. |  |
| Fire Storm | 7 | 62.0 | 65 | 45 | 20 | 78 | Large instant fire area, similar to Fireball scaled up. |  |
| Flame Strike | 5 | 61.9 | 65 | 42 | 16 | 82 | Reliable level 5 dual-type area damage; plain Dex save area spell. |  |
| Forcecage | 7 | 61.6 | 76 | 64 | 78 | 70 | No-save lockdown of foes; strong but needs terrain and barrier modeling. | heuristic tier C |
| Flesh to Stone | 6 | 61.2 | 62 | 66 | 48 | 65 | Save-or-suck restrain with three-save tracking toward petrification. |  |
| Hideous Laughter | 1 | 60.8 | 64 | 52 | 34 | 80 | Level 1 save-or-suck: prone and incapacitated with repeat saves. |  |
| Incendiary Cloud | 8 | 60.0 | 70 | 58 | 62 | 70 | Big fire damage zone that moves and re-triggers each turn. |  |
| Circle of Death | 6 | 59.8 | 66 | 32 | 14 | 82 | Big instant Con-save nova in a huge radius; Fireball-like. |  |
| Animate Objects | 5 | 59.7 | 76 | 65 | 89 | 75 | Summons several attackers for a concentration minute; strong but needs summon support. |  |
| Eyebite | 6 | 59.6 | 64 | 60 | 52 | 65 | Level 6 save-or-suck with repeat targeting each turn. |  |
| Hex | 1 | 59.3 | 62 | 45 | 26 | 78 | Extra d6 per hit on bonus action; scales with attack count. |  |
| Stoneskin | 4 | 59.3 | 56 | 51 | 20 | 70 | Weapon damage resistance for an hour; strong durable-ally buff. | heuristic tier C |
| Phantasmal Killer | 4 | 58.8 | 58 | 56 | 35 | 78 | Single-target repeat-save damage with disadvantage; fits vocabulary well. |  |
| Blindness/Deafness | 2 | 58.3 | 55 | 48 | 18 | 80 | Con save for Blinded with repeat saves; solid level 2 debuff. |  |
| Entangle | 1 | 58.1 | 63 | 52 | 45 | 75 | Strong level 1 area restrain control with escape check. |  |
| Hunter's Mark | 1 | 57.5 | 58 | 45 | 25 | 80 | Staple ranger damage rider on every hit; bonus action concentration. |  |
| Blur | 2 | 56.6 | 52 | 48 | 19 | 78 | Disadvantage on attacks against caster; simple self modifier with concentration. | heuristic tier C |
| Bestow Curse | 3 | 56.5 | 55 | 58 | 42 | 65 | Level 3 single-target debuff or damage rider; choice modes add complexity. |  |
| Wall of Force | 5 | 56.4 | 72 | 62 | 91 | 68 | Superb battlefield control, but needs terrain and positioning logic. | passes differ; heuristic tier C |
| Harm | 6 | 56.4 | 54 | 48 | 25 | 80 | 14d6 necrotic Con save with max HP reduction; plain damage, close to existing. | heuristic tier C |
| Conjure Elemental | 5 | 56.3 | 69 | 58 | 78 | 68 | Strong level 5 summon-like zone with repeat save restraint; needs spirit entity. |  |
| Insect Plague | 5 | 56.1 | 63 | 50 | 52 | 72 | Persistent damage zone with difficult terrain; strong level 5 control. |  |

## Tier B (61)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Blight | 4 | 55.8 | 54 | 36 | 10 | 82 | Plain single-target necrotic save damage; near copy of other damage spells. | passes differ |
| Stinking Cloud | 3 | 55.4 | 60 | 52 | 51 | 70 | Lingering zone that wastes enemy turns on failed saves. |  |
| Freezing Sphere | 6 | 55.4 | 54 | 40 | 18 | 72 | Big cold nuke, plain Con save damage; resembles Fireball at level 6. |  |
| Sleet Storm | 3 | 55.2 | 58 | 60 | 59 | 68 | Area prone and concentration break; heavy obscurement is awkward to model. |  |
| Conjure Celestial | 7 | 54.8 | 62 | 58 | 68 | 68 | Strong heal/damage zone, but moving cylinder and per-creature choice are costly. |  |
| Moonbeam | 2 | 54.6 | 58 | 52 | 50 | 72 | Repeat damage zone, level 2 concentration area staple. |  |
| Conjure Minor Elementals | 4 | 54.1 | 55 | 50 | 42 | 65 | Extra 2d8 per hit aura plus difficult terrain; modest level 4 buff. |  |
| Shield of Faith | 1 | 54.0 | 48 | 40 | 10 | 78 | Simple +2 AC concentration buff, cheap to model. |  |
| Call Lightning | 3 | 53.6 | 56 | 44 | 38 | 70 | Repeatable concentration area damage; moderate damage, needs repeat-cast action. |  |
| Thunderwave | 1 | 53.5 | 55 | 40 | 30 | 80 | Common level 1 cube damage with push; push is minor. |  |
| Storm of Vengeance | 9 | 53.3 | 64 | 55 | 76 | 60 | Powerful but phased per-turn effects and terrain make it costly. |  |
| Reverse Gravity | 7 | 52.7 | 65 | 60 | 89 | 58 | Powerful control but needs terrain and fall mechanics. |  |
| Inflict Wounds | 1 | 52.6 | 52 | 28 | 9 | 82 | Big level 1 single-target save damage; plain and simple. |  |
| Earthquake | 8 | 52.0 | 64 | 52 | 78 | 60 | Huge area prone and repeat saves, but terrain and fissures add cost. |  |
| Vampiric Touch | 3 | 51.1 | 48 | 45 | 32 | 72 | Repeatable melee attack with self-heal; concentration limits value. |  |
| Enlarge/Reduce | 2 | 50.8 | 48 | 48 | 38 | 70 | Situational buff or debuff with Con save; roll modifiers and extra damage. |  |
| Resilient Sphere | 4 | 50.8 | 55 | 51 | 60 | 65 | Dex save removes a target from combat, though it can roll away. |  |
| Arcane Sword | 7 | 50.8 | 52 | 48 | 48 | 70 | Strong level 7 repeating force attack; needs summoned weapon entity. |  |
| Color Spray | 1 | 50.7 | 44 | 45 | 24 | 72 | Cone blind until end of next turn; cheap but weak after early levels. |  |
| Guardian of Faith | 4 | 50.7 | 55 | 54 | 65 | 62 | Stationary damage zone with 60 damage pool; no concentration, strong. |  |
| Sorcerous Burst | 0 | 50.6 | 48 | 34 | 18 | 72 | Staple sorcerer cantrip; plain attack roll damage with exploding dice. |  |
| Blade Barrier | 6 | 50.3 | 59 | 52 | 74 | 65 | Wall zone damage on entry or end turn; needs terrain. |  |
| Shapechange | 9 | 50.0 | 74 | 42 | 98 | 60 | Top-tier shape change for druid; needs full stat block replacement. |  |
| Summon Dragon | 5 | 49.9 | 67 | 48 | 90 | 68 | Strong summon with breath and multiattack, but needs summon engine support. | passes differ |
| Wall of Thorns | 6 | 49.4 | 58 | 56 | 82 | 62 | Level 6 area control wall with damage; needs terrain and movement cost. |  |
| Divine Favor | 1 | 49.0 | 42 | 36 | 14 | 78 | Cheap bonus-action weapon damage buff; modest but common for paladins. |  |
| Time Stop | 9 | 48.4 | 62 | 48 | 85 | 58 | Extra turns in a row; ends if affecting others, needs new turn mechanics. |  |
| Heat Metal | 2 | 48.2 | 48 | 44 | 45 | 68 | Repeated bonus action damage with disadvantage, needs armor interaction. |  |
| Contagion | 5 | 48.1 | 47 | 50 | 52 | 70 | Big damage plus poison, but three-save tracking and touch range limit use. | passes differ |
| Chromatic Orb | 1 | 48.0 | 48 | 30 | 25 | 75 | Solid level 1 attack spell with leap, near other damage spells. |  |
| Flaming Sphere | 2 | 48.0 | 52 | 50 | 65 | 72 | Repeatable movable damage zone; needs moving terrain object. |  |
| Fire Shield | 4 | 47.7 | 42 | 49 | 40 | 68 | Resistance plus retaliation damage; solid niche at level 4. |  |
| Shining Smite | 2 | 47.4 | 44 | 42 | 36 | 72 | Smite with advantage on the target; needs hit-triggered cast. | passes differ |
| True Polymorph | 9 | 46.8 | 65 | 45 | 96 | 60 | Powerful level 9 transformation but needs shape change engine. |  |
| Dissonant Whispers | 1 | 45.7 | 42 | 39 | 35 | 72 | Good single-target save damage plus forced reaction movement. |  |
| Spike Growth | 2 | 45.7 | 52 | 51 | 78 | 62 | Area control damaging movement; needs terrain and per-movement damage. | passes differ |
| Conjure Fey | 6 | 45.7 | 55 | 42 | 72 | 60 | Summoned teleporting spirit attacker; needs summon support. | passes differ |
| Mage Armor | 1 | 45.5 | 39 | 28 | 12 | 72 | Simple AC set for unarmored casters; cheap to model. |  |
| Giant Insect | 4 | 44.5 | 55 | 50 | 90 | 65 | Concentration summon with multiattack stat block; useful but needs summon support. |  |
| Ensnaring Strike | 1 | 44.2 | 39 | 41 | 38 | 70 | Level 1 restrain on hit with damage over time and escape check. |  |
| Compulsion | 4 | 43.9 | 43 | 48 | 60 | 58 | Charm forced movement with repeat save; fiddly and situational in fights. |  |
| Searing Smite | 1 | 43.8 | 40 | 38 | 38 | 70 | Smite with ongoing burn and repeat save; paladin-only. |  |
| Phantasmal Force | 2 | 43.5 | 44 | 45 | 60 | 55 | Int save then repeating 2d8 psychic each turn, but ends on Investigation check. |  |
| Ray of Enfeeblement | 2 | 43.4 | 36 | 42 | 36 | 70 | Concentration debuff on a melee enemy; modest impact, repeat save. |  |
| Dragon's Breath | 2 | 43.1 | 39 | 44 | 48 | 68 | Buffs an ally with a repeatable cone; action economy cost limits value. |  |
| Suggestion | 2 | 43.1 | 38 | 39 | 38 | 58 | Charm save-or-suck, but behavior is hard to apply in combat. |  |
| Heroism | 1 | 43.0 | 35 | 35 | 25 | 75 | Per-turn temp HP and fear immunity; solid sustained buff. |  |
| Silence | 2 | 42.8 | 40 | 48 | 58 | 62 | Shuts down enemy casters in zone; needs verbal component blocking. |  |
| Dispel Magic | 3 | 42.1 | 45 | 40 | 62 | 62 | Ends enemy or ally spells; needs effect-removal engine behavior. |  |
| Produce Flame | 0 | 42.0 | 35 | 25 | 15 | 72 | Plain d8 fire cantrip, near copy of existing cantrips. |  |
| Barkskin | 2 | 41.2 | 32 | 28 | 16 | 70 | AC floor of 17 for a bonus action; useful for casters. |  |
| Blink | 3 | 41.1 | 40 | 45 | 62 | 60 | Random untargetability self buff; ethereal plane handling is awkward. | passes differ |
| Wall of Stone | 5 | 40.2 | 48 | 50 | 94 | 60 | Strong battlefield control but terrain and positioning engine heavy. |  |
| Warding Bond | 2 | 39.1 | 35 | 44 | 58 | 65 | Resistance and AC bonus for ally, but caster shares damage; linked-damage logic. |  |
| Flame Blade | 2 | 38.9 | 31 | 30 | 28 | 75 | Concentration melee spell attack using action each turn; weak damage. |  |
| Ray of Sickness | 1 | 38.8 | 30 | 22 | 14 | 80 | Weak attack roll damage with brief poisoned; near copy of other rays. |  |
| False Life | 1 | 38.7 | 23 | 28 | 6 | 78 | Small temp hit points; trivial to model but weak. |  |
| Imprisonment | 9 | 38.3 | 30 | 41 | 45 | 58 | Level 9 save-or-remove; one minute cast limits combat use. | heuristic tier D |
| Grease | 1 | 37.8 | 36 | 38 | 58 | 70 | Prone area control with difficult terrain; terrain effect needed. |  |
| Antimagic Field | 8 | 37.8 | 48 | 38 | 88 | 55 | Shuts down casters in aura; needs suppression engine behavior. |  |
| Magic Weapon | 2 | 37.5 | 28 | 25 | 20 | 75 | Plain plus one weapon bonus, no concentration; minor combat impact. |  |

## Tier C (86)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Hellish Rebuke | 1 | 37.4 | 32 | 30 | 38 | 78 | Reaction damage save; needs reaction trigger, modest value. |  |
| Protection from Energy | 3 | 37.2 | 28 | 24 | 20 | 68 | Situational single-type resistance; rarely decides fights. |  |
| Shillelagh | 0 | 36.1 | 31 | 22 | 30 | 72 | Druid melee cantrip boost; modest damage gain. |  |
| Faithful Hound | 4 | 35.4 | 34 | 34 | 59 | 62 | Invulnerable pet dealing small damage; needs a summon-like entity. |  |
| Wind Wall | 3 | 34.9 | 35 | 38 | 70 | 62 | Area damage with projectile blocking wall; wall effect needs terrain. |  |
| Prismatic Wall | 9 | 34.7 | 46 | 35 | 94 | 52 | Level 9 layered terrain wall; rarely decisive and very hard to model. | heuristic tier A |
| True Strike | 0 | 34.6 | 24 | 22 | 20 | 70 | Weak cantrip weapon attack with spell ability; rarely beats other options. |  |
| Freedom of Movement | 4 | 34.6 | 28 | 28 | 39 | 65 | Counters restrain and paralysis only; situational, needs condition immunity. |  |
| Dispel Evil and Good | 5 | 34.6 | 34 | 32 | 60 | 62 | Disadvantage only against certain creature types; dismissal is situational. |  |
| Wish | 9 | 34.2 | 58 | 14 | 95 | 48 | Duplicates other spells or open-ended effects; impractical to model faithfully. | low confidence |
| Animate Dead | 3 | 33.0 | 42 | 32 | 88 | 58 | Strong army builder but one minute cast and summons are costly. |  |
| Dominate Beast | 4 | 31.8 | 34 | 32 | 74 | 68 | Beast-only control; needs charm commands and rarely has targets. |  |
| Levitate | 2 | 30.5 | 29 | 28 | 62 | 60 | Situational single-target removal from melee; needs positioning. |  |
| Tsunami | 8 | 29.6 | 32 | 36 | 86 | 58 | Casts in one minute, moving wall terrain; hard to model, rarely used. |  |
| Animal Shapes | 8 | 29.0 | 38 | 30 | 95 | 55 | Powerful mass buff but shape change is costly. |  |
| Gust of Wind | 2 | 27.4 | 25 | 29 | 69 | 68 | Push and line control, needs forced movement; modest combat effect. |  |
| Antilife Shell | 5 | 27.4 | 26 | 32 | 76 | 55 | Emanation barrier keeps melee foes out; needs movement blocking rules. |  |
| Calm Emotions | 2 | 27.1 | 20 | 25 | 52 | 68 | Mostly noncombat; suppresses charm/fear, rarely decides a fight. | heuristic tier A |
| Dimension Door | 4 | 26.0 | 26 | 20 | 65 | 65 | Escape teleport, rarely decides fights. |  |
| Fog Cloud | 1 | 25.5 | 24 | 25 | 70 | 68 | Heavy obscurement area; needs vision rules, rarely decisive. |  |
| Expeditious Retreat | 1 | 23.6 | 16 | 12 | 40 | 70 | Extra Dash; positional value only, rarely shapes fights. |  |
| Protection from Poison | 2 | 23.6 | 10 | 10 | 22 | 78 | Narrow poison defense; rarely decides a fight. |  |
| Plant Growth | 3 | 23.2 | 22 | 22 | 72 | 62 | Huge slow-terrain area but action version rarely used; terrain cost. | passes differ |
| Enhance Ability | 2 | 22.5 | 9 | 10 | 25 | 80 | Only ability check advantage; no combat impact. |  |
| Guidance | 0 | 22.3 | 7 | 8 | 18 | 88 | Ability check bonus only; rarely matters in combat. |  |
| Modify Memory | 5 | 22.2 | 10 | 12 | 32 | 82 | Charm and incapacitate breaks on damage; memory edit is roleplay. |  |
| Simulacrum | 7 | 22.1 | 32 | 15 | 92 | 58 | Twelve-hour cast makes it a pre-fight clone, needing summon modeling. |  |
| Find Steed | 2 | 21.8 | 26 | 22 | 89 | 68 | Summoned mount; mostly mobility, costly summon stat block. | heuristic tier A |
| True Seeing | 6 | 21.6 | 12 | 12 | 40 | 75 | Grants truesight; matters only against invisible or illusion foes. |  |
| Animal Friendship | 1 | 21.0 | 6 | 8 | 22 | 82 | Beast-only charm, rarely relevant to fights. |  |
| Pass without Trace | 2 | 21.0 | 10 | 6 | 29 | 78 | Stealth bonus only; does not decide combat in a simulator. |  |
| Major Image | 3 | 21.0 | 28 | 18 | 92 | 52 | Illusion cannot damage or impose conditions; mostly utility in a simulated fight. |  |
| Longstrider | 1 | 20.8 | 6 | 6 | 20 | 88 | Extra speed rarely decides a fight. |  |
| Symbol | 7 | 20.6 | 14 | 24 | 68 | 70 | Needs a prepared trap and trigger; rarely used mid-fight. |  |
| Continual Flame | 2 | 19.8 | 1 | 1 | 5 | 97 | Permanent light source; no combat effect. |  |
| Locate Object | 2 | 19.3 | 2 | 1 | 10 | 98 | Pure exploration divination, no combat use. |  |
| Thaumaturgy | 0 | 19.2 | 2 | 2 | 12 | 97 | Cosmetic roleplay cantrip. |  |
| Identify | 1 | 19.2 | 1 | 1 | 8 | 98 | Item divination ritual; pure utility. |  |
| Telepathic Bond | 5 | 19.2 | 4 | 4 | 20 | 92 | Communication utility; only minor tactical coordination. | passes differ |
| Water Breathing | 3 | 19.1 | 3 | 2 | 15 | 90 | Exploration utility, only matters in underwater fights. |  |
| Druidcraft | 0 | 19.0 | 1 | 1 | 9 | 96 | Cosmetic cantrip with no combat value. |  |
| Magic Circle | 3 | 18.9 | 15 | 18 | 70 | 75 | 1-minute cast; type-restricted protection and a terrain-like cylinder. |  |
| Speak with Animals | 1 | 18.8 | 1 | 1 | 10 | 97 | Communication utility ritual. |  |
| Enthrall | 2 | 18.8 | 4 | 4 | 22 | 90 | Only a Perception penalty; foes in combat auto-succeed. |  |
| Glyph of Warding | 3 | 18.7 | 15 | 14 | 65 | 72 | One hour casting and trap trigger; rarely used mid-fight. |  |
| Darkvision | 2 | 18.6 | 7 | 5 | 32 | 85 | Vision utility; only matters in darkness scenarios. |  |
| Find Familiar | 1 | 18.5 | 22 | 15 | 85 | 62 | Hour-long ritual; familiar cannot attack, minor combat help. |  |
| Legend Lore | 5 | 18.4 | 1 | 1 | 12 | 99 | Ten minute lore divination. |  |
| Create Undead | 6 | 18.2 | 22 | 20 | 94 | 68 | One-minute night ritual creating ghoul minions; rarely cast mid-fight. |  |
| Glibness | 8 | 17.6 | 2 | 2 | 20 | 95 | Social check buff with no combat effect. |  |
| Mage Hand | 0 | 17.4 | 2 | 2 | 21 | 95 | Utility cantrip that cannot attack. |  |
| Jump | 1 | 17.3 | 4 | 3 | 28 | 88 | Pure movement utility. |  |
| Feather Fall | 1 | 17.2 | 6 | 4 | 35 | 85 | Reaction negating fall damage; rarely matters in fights. |  |
| Geas | 5 | 16.8 | 6 | 6 | 40 | 88 | One minute cast, long duration charm; not a combat spell. |  |
| Mislead | 5 | 16.5 | 17 | 12 | 78 | 68 | Invisibility plus illusory double; mostly utility and hard to model. |  |
| Floating Disk | 1 | 16.4 | 1 | 1 | 22 | 98 | Carrying utility, no combat impact. |  |
| Illusory Script | 1 | 16.4 | 1 | 1 | 22 | 96 | Secret writing; no combat relevance. |  |
| Alter Self | 2 | 16.4 | 9 | 7 | 51 | 85 | Mostly utility and disguise; shape change needs new behavior. |  |
| Light | 0 | 16.0 | 2 | 2 | 28 | 92 | Cantrip light on an object; pure utility. | passes differ |
| Zone of Truth | 2 | 15.9 | 4 | 3 | 35 | 92 | No combat effect; only prevents lying. |  |
| Gentle Repose | 2 | 15.8 | 1 | 1 | 25 | 98 | Corpse preservation ritual; no combat relevance. | passes differ |
| Water Walk | 3 | 15.6 | 4 | 4 | 38 | 91 | Travel utility on liquids; rarely combat relevant. |  |
| Daylight | 3 | 15.4 | 8 | 6 | 52 | 80 | Light only; matters just against darkness effects. |  |
| Elementalism | 0 | 14.9 | 3 | 2 | 36 | 92 | Cosmetic cantrip effects with no combat value. | passes differ |
| Message | 0 | 14.8 | 2 | 2 | 34 | 95 | Whispered communication cantrip; no combat effect. | passes differ |
| Forbiddance | 6 | 14.7 | 9 | 14 | 70 | 82 | Ten minute ward, rarely relevant in a fight. |  |
| Alarm | 1 | 14.6 | 2 | 2 | 35 | 94 | Ritual intrusion ward; no effect on a fight. | passes differ |
| Sending | 3 | 14.5 | 2 | 1 | 34 | 96 | Long-range message; no combat effect. | passes differ |
| Spider Climb | 2 | 14.2 | 8 | 6 | 58 | 82 | Movement utility with little combat impact. | passes differ |
| Comprehend Languages | 1 | 14.0 | 0 | 0 | 30 | 98 | Language utility with no combat value. | passes differ |
| Tongues | 3 | 14.0 | 2 | 2 | 38 | 96 | Language utility with no combat effect. | passes differ |
| Divination | 4 | 14.0 | 2 | 2 | 38 | 96 | Information spell with GM-adjudicated answer, no combat effect. | passes differ |
| Contingency | 6 | 13.9 | 15 | 14 | 89 | 60 | Ten minute cast; meta spell wrapping another spell, hard to model. |  |
| Commune | 5 | 13.8 | 1 | 1 | 35 | 96 | Yes/no divination, no combat effect. | passes differ |
| Detect Poison and Disease | 1 | 13.5 | 1 | 2 | 38 | 96 | Divination utility only. | passes differ |
| Word of Recall | 6 | 13.5 | 6 | 5 | 55 | 85 | Escape teleport, but needs a sanctuary and rarely used mid-fight. | passes differ |
| Knock | 2 | 13.3 | 2 | 1 | 40 | 96 | Opens locks; utility only. | passes differ |
| Animal Messenger | 2 | 13.2 | 1 | 1 | 38 | 98 | Message delivery utility; no combat relevance. | passes differ |
| Augury | 2 | 13.2 | 1 | 1 | 38 | 96 | Omen divination with no combat effect. | passes differ |
| Instant Summons | 6 | 13.2 | 2 | 2 | 42 | 94 | Object retrieval utility, one minute cast, no combat effect. | passes differ |
| Gaseous Form | 3 | 13.0 | 12 | 10 | 80 | 78 | Utility shape change; caster cannot attack, so no fight impact. | heuristic tier A |
| Create or Destroy Water | 1 | 12.6 | 2 | 2 | 45 | 95 | Pure utility with no combat effect. | passes differ |
| Plane Shift | 7 | 12.4 | 10 | 10 | 78 | 75 | Travel spell; offensive banishing use needs touch attack not modeled. |  |
| Prestidigitation | 0 | 12.3 | 2 | 1 | 45 | 96 | Pure flavor cantrip with no combat effect. |  |
| Find Traps | 2 | 12.3 | 2 | 1 | 45 | 95 | Exploration detection only. | passes differ |
| Clone | 8 | 12.3 | 2 | 1 | 45 | 97 | One hour resurrection insurance with 120 day delay. |  |

## Tier D (61)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Detect Evil and Good | 1 | 12.0 | 2 | 2 | 48 | 94 | Pure detection utility. | passes differ |
| Magic Mouth | 2 | 12.0 | 0 | 0 | 40 | 96 | Message trigger utility with no combat use. |  |
| Clairvoyance | 3 | 12.0 | 2 | 2 | 48 | 97 | Ten minute scrying divination, irrelevant to combat. | passes differ |
| Purify Food and Drink | 1 | 11.8 | 1 | 1 | 45 | 97 | Utility spell with no combat relevance. | passes differ |
| Speak with Dead | 3 | 11.8 | 1 | 1 | 45 | 96 | Divination roleplay utility. | passes differ |
| Sequester | 7 | 11.6 | 2 | 2 | 50 | 96 | Storage and hiding spell with no combat use. |  |
| Tiny Hut | 3 | 11.4 | 8 | 6 | 72 | 80 | 1-minute cast, 8-hour shelter; barrier rarely used mid-fight. |  |
| Dancing Lights | 0 | 11.2 | 2 | 2 | 52 | 92 | Light cantrip; no direct combat effect. |  |
| Arcane Lock | 2 | 11.2 | 2 | 2 | 52 | 97 | Door locking utility with no combat effect. | passes differ |
| Detect Thoughts | 2 | 11.2 | 4 | 4 | 60 | 90 | Information-gathering utility. |  |
| Speak with Plants | 3 | 11.2 | 4 | 4 | 60 | 90 | Utility communication and terrain tweak; never decides fights. |  |
| Secret Chest | 4 | 11.2 | 1 | 1 | 48 | 98 | Item storage utility, never in combat. | passes differ |
| Arcane Eye | 4 | 10.6 | 4 | 2 | 60 | 90 | Scouting only; no combat effect. | passes differ |
| Silent Image | 1 | 10.4 | 12 | 8 | 90 | 75 | Visual illusion with no mechanical effect in a combat sim. | heuristic tier B |
| Contact Other Plane | 5 | 10.3 | 2 | 1 | 55 | 96 | Divination with a self-harm risk; not a combat spell. | passes differ |
| Detect Magic | 1 | 10.1 | 3 | 2 | 60 | 95 | Pure divination utility; sensing magic never changes combat. | passes differ |
| Nondetection | 3 | 10.1 | 1 | 2 | 55 | 96 | Anti-divination utility. |  |
| Gate | 9 | 10.1 | 11 | 12 | 95 | 70 | Planar portal; combat use needs summoning named creature, unpredictable. |  |
| Commune with Nature | 5 | 9.8 | 1 | 1 | 55 | 98 | Information-gathering ritual with no combat effect. |  |
| Unseen Servant | 1 | 9.6 | 2 | 2 | 60 | 94 | Cannot attack; pure utility servant. |  |
| Awaken | 5 | 9.6 | 2 | 2 | 60 | 96 | Eight-hour roleplay ritual; no combat relevance. |  |
| Control Water | 4 | 9.5 | 10 | 9 | 91 | 80 | Situational water manipulation; needs water terrain and mostly utility. | heuristic tier B |
| Antipathy/Sympathy | 8 | 9.0 | 5 | 7 | 78 | 85 | One hour cast area-denial effect; not usable in combat. |  |
| Meld into Stone | 3 | 8.8 | 4 | 4 | 72 | 90 | Hiding and travel utility, no combat effect. | passes differ |
| Tree Stride | 5 | 8.5 | 6 | 5 | 80 | 85 | Teleport between trees needs terrain features; little fight impact. |  |
| Rope Trick | 2 | 8.4 | 6 | 6 | 82 | 88 | Extradimensional hideout; escape or rest utility, needs terrain support. |  |
| Hallow | 5 | 8.2 | 8 | 8 | 91 | 88 | 24-hour casting area enchantment; terrain and base-defense utility. |  |
| Disguise Self | 1 | 8.1 | 3 | 2 | 70 | 94 | Social illusion with no combat effect. |  |
| Arcanist's Magic Aura | 2 | 8.0 | 2 | 2 | 68 | 95 | Illusion for disguising auras; no combat use. |  |
| Creation | 5 | 8.0 | 2 | 2 | 68 | 94 | Crafting utility creating objects. | passes differ |
| Planar Ally | 6 | 7.9 | 9 | 6 | 92 | 82 | Ten minute cast negotiated ally with payment; not combat usable. |  |
| Mending | 0 | 7.8 | 1 | 1 | 65 | 97 | Object repair, no combat use. | passes differ |
| Locate Animals or Plants | 2 | 7.6 | 2 | 2 | 70 | 96 | Pure divination utility. |  |
| Find the Path | 6 | 7.3 | 2 | 1 | 70 | 96 | Navigation divination with long casting time. |  |
| Create Food and Water | 3 | 7.2 | 1 | 1 | 68 | 97 | Survival utility with no combat effect. | passes differ |
| Teleportation Circle | 5 | 7.2 | 4 | 4 | 80 | 88 | 1-minute cast to preset destination; travel utility, not combat. |  |
| Locate Creature | 4 | 6.9 | 2 | 1 | 72 | 94 | Divination for tracking; never used in combat. | passes differ |
| Magic Jar | 6 | 6.8 | 8 | 6 | 95 | 78 | Possession needs body swap; long cast and risky in combat. |  |
| Wind Walk | 6 | 6.8 | 4 | 4 | 82 | 85 | Travel spell with one-minute casting and shape change. |  |
| Minor Illusion | 0 | 6.7 | 5 | 4 | 85 | 85 | Utility cantrip illusion; no direct combat effect. |  |
| Fabricate | 4 | 6.6 | 2 | 2 | 75 | 96 | Ten-minute crafting spell. |  |
| Project Image | 7 | 6.5 | 4 | 3 | 82 | 90 | Remote illusion for scouting and talk; never decides a fight. | passes differ |
| Passwall | 5 | 6.2 | 4 | 4 | 85 | 91 | Terrain utility for passage through walls; no combat role. |  |
| Planar Binding | 5 | 5.9 | 4 | 3 | 85 | 85 | One-hour ritual binding creatures; never happens in a fight. |  |
| Seeming | 5 | 5.7 | 3 | 2 | 82 | 92 | Disguise illusion; no direct combat effect. |  |
| Phantom Steed | 3 | 5.6 | 4 | 2 | 85 | 92 | Ritual-length mount for travel; needs a creature. |  |
| Private Sanctum | 4 | 5.6 | 2 | 2 | 80 | 92 | Ten-minute security ward; no direct combat effect. |  |
| Stone Shape | 4 | 5.6 | 4 | 2 | 85 | 88 | Terrain and object utility with no combat effect. |  |
| Reincarnate | 5 | 5.6 | 2 | 2 | 80 | 95 | One-hour ritual resurrection; never in combat. |  |
| Demiplane | 8 | 5.6 | 4 | 4 | 88 | 88 | Hideout door utility; rarely used mid-fight. |  |
| Dream | 5 | 5.2 | 2 | 2 | 82 | 92 | Out-of-combat messaging spell. |  |
| Scrying | 5 | 5.2 | 2 | 2 | 82 | 92 | Divination ritual, never decides a fight. |  |
| Transport via Plants | 6 | 4.6 | 2 | 2 | 85 | 94 | Travel spell; no combat role. |  |
| Magnificent Mansion | 7 | 4.5 | 2 | 1 | 84 | 94 | Extradimensional dwelling; pure utility. |  |
| Move Earth | 6 | 4.2 | 3 | 3 | 91 | 92 | Slow terrain reshaping utility; never decides a fight. | heuristic tier B |
| Guards and Wards | 6 | 3.9 | 4 | 3 | 95 | 88 | Hour-long casting, area defense; not a combat spell. |  |
| Programmed Illusion | 6 | 3.9 | 3 | 2 | 91 | 92 | Triggered illusion for trickery; no combat effect and costly illusions. |  |
| Hallucinatory Terrain | 4 | 3.6 | 2 | 2 | 90 | 95 | Ten minute cast terrain illusion; not a combat spell. |  |
| Mirage Arcane | 7 | 3.2 | 2 | 2 | 92 | 92 | Ten minute cast mile-wide terrain illusion; no combat role. |  |
| Control Weather | 8 | 3.2 | 2 | 2 | 92 | 95 | Ten minute cast weather change; no combat use. |  |
| Astral Projection | 9 | 2.5 | 2 | 1 | 94 | 96 | Planar travel ritual; never decides a fight. |  |
