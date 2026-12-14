# Unmodeled SRD spells by modeling priority

245 SRD spells have no effects entry. Agents scored each from its SRD text on three scales, 0 to 100: `importance` (changes who wins, cast often), `test_value` (improves the same-level comparison for homebrew spells) and `engine_cost` (how hard to model). Final score = 0.5 x importance + 0.3 x test value + 0.2 x (100 - engine cost). Tiers cut the ranking at the top 15%, 40%, 75%.

A flag marks a row to check: low agent confidence (under 50), or the keyword heuristic from `scripts/rank-spells.py` put it two or more tiers away.

## Tier A (37)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Spirit Guardians | 3 | 82.5 | 96 | 85 | 55 | 92 | Premier level 3 concentration aura; damage plus slow each turn. |  |
| Eldritch Blast | 0 | 79.9 | 85 | 70 | 18 | 85 | Signature warlock cantrip with multiple beams; stays relevant at all levels. | heuristic tier C |
| Confusion | 4 | 78.0 | 92 | 88 | 72 | 85 | Staple level 4 area control; random behavior table needs new engine logic. |  |
| Banishment | 4 | 74.6 | 80 | 72 | 35 | 85 | Cha save removes a creature from the fight; premier level 4 save-or-suck. |  |
| Divine Smite | 1 | 73.5 | 80 | 65 | 30 | 80 | Paladin core burst damage on hit; scales with slot level. | heuristic tier C |
| Holy Aura | 8 | 73.5 | 78 | 85 | 55 | 80 | Level 8 party-wide save advantage and attack disadvantage aura. |  |
| Delayed Blast Fireball | 7 | 70.5 | 78 | 75 | 55 | 75 | Huge growing damage nuke; delayed effect with accumulation. |  |
| Black Tentacles | 4 | 68.6 | 76 | 72 | 55 | 75 | Area restrain plus damage with concentration; classic level 4 control. |  |
| Cloudkill | 5 | 68.2 | 78 | 72 | 62 | 75 | Concentration moving poison zone with repeat damage; strong level 5 area control. |  |
| Flame Strike | 5 | 65.1 | 72 | 45 | 22 | 85 | Reliable level 5 dual-type area damage; plain Dex save area spell. |  |
| Irresistible Dance | 6 | 64.0 | 66 | 62 | 38 | 80 | Level 6 save-or-suck with advantage for attackers and repeat save action. |  |
| Maze | 8 | 63.2 | 66 | 62 | 42 | 70 | No-save single-target removal for a fight; escape check is easy to model. | heuristic tier C |
| Stoneskin | 4 | 63.1 | 63 | 52 | 20 | 70 | Weapon damage resistance for an hour; strong durable-ally buff. | heuristic tier C |
| Forcecage | 7 | 63.0 | 78 | 68 | 82 | 70 | No-save lockdown of foes; strong but needs terrain and barrier modeling. | heuristic tier C |
| Conjure Animals | 3 | 62.6 | 78 | 60 | 72 | 70 | Strong 2024 pack aura, but movable zone needs new engine behavior. |  |
| Weird | 9 | 62.6 | 72 | 52 | 45 | 70 | Level 9 area save-or-damage with fear and repeating damage; strong finisher. |  |
| Phantasmal Killer | 4 | 61.4 | 62 | 58 | 35 | 80 | Single-target repeat-save damage with disadvantage; fits vocabulary well. |  |
| Entangle | 1 | 60.5 | 66 | 55 | 45 | 75 | Strong level 1 area restrain control with escape check. |  |
| Conjure Woodland Beings | 4 | 60.5 | 68 | 55 | 50 | 70 | Spirit Guardians-like emanation, 5d8 force, strong level 4 area control. |  |
| Hex | 1 | 60.4 | 68 | 40 | 28 | 80 | Extra d6 per hit on bonus action; scales with attack count. |  |
| Sunbeam | 6 | 59.0 | 64 | 50 | 40 | 70 | Line damage plus blind, repeatable each turn; strong level 6 option. |  |
| Incendiary Cloud | 8 | 58.5 | 70 | 55 | 65 | 70 | Big fire damage zone that moves and re-triggers each turn. |  |
| Hunter's Mark | 1 | 58.0 | 62 | 40 | 25 | 85 | Staple ranger damage rider on every hit; bonus action concentration. |  |
| Flesh to Stone | 6 | 57.2 | 58 | 62 | 52 | 60 | Save-or-suck restrain with three-save tracking toward petrification. |  |
| Insect Plague | 5 | 57.0 | 66 | 50 | 55 | 75 | Persistent damage zone with difficult terrain; strong level 5 control. |  |
| Divine Word | 7 | 56.9 | 55 | 58 | 40 | 70 | Save-or-die and stun by HP threshold on many foes. |  |
| Bestow Curse | 3 | 56.5 | 55 | 60 | 45 | 65 | Level 3 single-target debuff or damage rider; choice modes add complexity. |  |
| Fire Storm | 7 | 56.5 | 62 | 35 | 25 | 75 | Large instant fire area, similar to Fireball scaled up. |  |
| Earthquake | 8 | 56.5 | 72 | 55 | 80 | 65 | Huge area prone and repeat saves, but terrain and fissures add cost. |  |
| Hideous Laughter | 1 | 56.4 | 58 | 50 | 38 | 75 | Level 1 save-or-suck: prone and incapacitated with repeat saves. |  |
| Animate Objects | 5 | 56.4 | 72 | 60 | 88 | 75 | Summons several attackers for a concentration minute; strong but needs summon support. |  |
| Circle of Death | 6 | 56.1 | 62 | 25 | 12 | 85 | Big instant Con-save nova in a huge radius; Fireball-like. |  |
| Eyebite | 6 | 56.0 | 58 | 60 | 55 | 60 | Level 6 save-or-suck with repeat targeting each turn. |  |
| Call Lightning | 3 | 55.2 | 62 | 42 | 42 | 70 | Repeatable concentration area damage; moderate damage, needs repeat-cast action. |  |
| Sorcerous Burst | 0 | 54.6 | 50 | 42 | 15 | 75 | Staple sorcerer cantrip; plain attack roll damage with exploding dice. | heuristic tier C |
| Time Stop | 9 | 54.5 | 70 | 55 | 85 | 60 | Extra turns in a row; ends if affecting others, needs new turn mechanics. | heuristic tier C |
| Storm of Vengeance | 9 | 54.1 | 68 | 55 | 82 | 60 | Powerful but phased per-turn effects and terrain make it costly. |  |

## Tier B (61)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Blur | 2 | 53.9 | 48 | 45 | 18 | 80 | Disadvantage on attacks against caster; simple self modifier with concentration. |  |
| Thunderwave | 1 | 53.5 | 55 | 40 | 30 | 80 | Common level 1 cube damage with push; push is minor. |  |
| Conjure Elemental | 5 | 53.5 | 68 | 55 | 85 | 65 | Strong level 5 summon-like zone with repeat save restraint; needs spirit entity. |  |
| Inflict Wounds | 1 | 53.4 | 55 | 25 | 8 | 85 | Big level 1 single-target save damage; plain and simple. |  |
| Freezing Sphere | 6 | 53.0 | 48 | 40 | 15 | 70 | Big cold nuke, plain Con save damage; resembles Fireball at level 6. |  |
| Harm | 6 | 53.0 | 52 | 40 | 25 | 80 | 14d6 necrotic Con save with max HP reduction; plain damage, close to existing. |  |
| Sleet Storm | 3 | 52.9 | 52 | 55 | 48 | 65 | Area prone and concentration break; heavy obscurement is awkward to model. |  |
| Moonbeam | 2 | 52.5 | 55 | 50 | 50 | 70 | Repeat damage zone, level 2 concentration area staple. |  |
| Wall of Thorns | 6 | 52.4 | 62 | 58 | 80 | 65 | Level 6 area control wall with damage; needs terrain and movement cost. |  |
| Guardian of Faith | 4 | 52.1 | 55 | 52 | 55 | 60 | Stationary damage zone with 60 damage pool; no concentration, strong. |  |
| Arcane Sword | 7 | 51.5 | 58 | 45 | 55 | 70 | Strong level 7 repeating force attack; needs summoned weapon entity. |  |
| Stinking Cloud | 3 | 51.1 | 56 | 45 | 52 | 70 | Lingering zone that wastes enemy turns on failed saves. |  |
| Resilient Sphere | 4 | 51.1 | 55 | 52 | 60 | 70 | Dex save removes a target from combat, though it can roll away. |  |
| Vampiric Touch | 3 | 51.0 | 50 | 40 | 30 | 75 | Repeatable melee attack with self-heal; concentration limits value. |  |
| Blight | 4 | 50.6 | 52 | 22 | 10 | 85 | Plain single-target necrotic save damage; near copy of other damage spells. |  |
| Blindness/Deafness | 2 | 50.1 | 45 | 40 | 22 | 80 | Con save for Blinded with repeat saves; solid level 2 debuff. |  |
| Fire Shield | 4 | 49.9 | 45 | 48 | 35 | 70 | Resistance plus retaliation damage; solid niche at level 4. |  |
| Shapechange | 9 | 49.9 | 72 | 45 | 98 | 60 | Top-tier shape change for druid; needs full stat block replacement. |  |
| Chromatic Orb | 1 | 49.0 | 50 | 30 | 25 | 75 | Solid level 1 attack spell with leap, near other damage spells. |  |
| Reverse Gravity | 7 | 48.9 | 60 | 55 | 88 | 55 | Powerful control but needs terrain and fall mechanics. |  |
| Conjure Celestial | 7 | 47.5 | 55 | 50 | 75 | 60 | Strong heal/damage zone, but moving cylinder and per-creature choice are costly. |  |
| Shield of Faith | 1 | 47.0 | 40 | 30 | 10 | 75 | Simple +2 AC concentration buff, cheap to model. |  |
| Flaming Sphere | 2 | 47.0 | 52 | 50 | 70 | 75 | Repeatable movable damage zone; needs moving terrain object. |  |
| Phantasmal Force | 2 | 46.5 | 48 | 45 | 55 | 60 | Int save then repeating 2d8 psychic each turn, but ends on Investigation check. |  |
| Silence | 2 | 46.5 | 45 | 50 | 55 | 70 | Shuts down enemy casters in zone; needs verbal component blocking. |  |
| Wall of Force | 5 | 46.4 | 60 | 48 | 90 | 60 | Superb battlefield control, but needs terrain and positioning logic. |  |
| Heroism | 1 | 46.0 | 40 | 40 | 30 | 75 | Per-turn temp HP and fear immunity; solid sustained buff. |  |
| Divine Favor | 1 | 45.6 | 38 | 32 | 15 | 75 | Cheap bonus-action weapon damage buff; modest but common for paladins. |  |
| Conjure Minor Elementals | 4 | 45.5 | 45 | 40 | 45 | 70 | Extra 2d8 per hit aura plus difficult terrain; modest level 4 buff. |  |
| Barkskin | 2 | 45.2 | 40 | 32 | 22 | 65 | AC floor of 17 for a bonus action; useful for casters. |  |
| Color Spray | 1 | 45.1 | 38 | 35 | 22 | 75 | Cone blind until end of next turn; cheap but weak after early levels. |  |
| Mage Armor | 1 | 45.0 | 38 | 30 | 15 | 75 | Simple AC set for unarmored casters; cheap to model. |  |
| Enlarge/Reduce | 2 | 45.0 | 42 | 40 | 40 | 70 | Situational buff or debuff with Con save; roll modifiers and extra damage. |  |
| Antimagic Field | 8 | 45.0 | 55 | 45 | 80 | 60 | Shuts down casters in aura; needs suppression engine behavior. |  |
| Heat Metal | 2 | 44.9 | 45 | 38 | 45 | 70 | Repeated bonus action damage with disadvantage, needs armor interaction. |  |
| Giant Insect | 4 | 44.5 | 55 | 50 | 90 | 65 | Concentration summon with multiattack stat block; useful but needs summon support. |  |
| Ensnaring Strike | 1 | 44.2 | 40 | 42 | 42 | 70 | Level 1 restrain on hit with damage over time and escape check. |  |
| Blade Barrier | 6 | 44.1 | 50 | 45 | 72 | 65 | Wall zone damage on entry or end turn; needs terrain. |  |
| Summon Dragon | 5 | 43.5 | 62 | 35 | 90 | 65 | Strong summon with breath and multiattack, but needs summon engine support. |  |
| Dissonant Whispers | 1 | 43.4 | 40 | 38 | 40 | 75 | Good single-target save damage plus forced reaction movement. |  |
| Imprisonment | 9 | 43.1 | 35 | 52 | 50 | 55 | Level 9 save-or-remove; one minute cast limits combat use. | heuristic tier D |
| Searing Smite | 1 | 40.6 | 40 | 30 | 42 | 70 | Smite with ongoing burn and repeat save; paladin-only. |  |
| Dispel Magic | 3 | 40.5 | 45 | 40 | 70 | 70 | Ends enemy or ally spells; needs effect-removal engine behavior. |  |
| Conjure Fey | 6 | 40.4 | 55 | 33 | 85 | 60 | Summoned teleporting spirit attacker; needs summon support. |  |
| True Polymorph | 9 | 40.1 | 55 | 40 | 97 | 60 | Powerful level 9 transformation but needs shape change engine. |  |
| Grease | 1 | 40.0 | 38 | 40 | 55 | 70 | Prone area control with difficult terrain; terrain effect needed. |  |
| Compulsion | 4 | 40.0 | 38 | 40 | 55 | 60 | Charm forced movement with repeat save; fiddly and situational in fights. |  |
| Produce Flame | 0 | 39.5 | 30 | 25 | 15 | 75 | Plain d8 fire cantrip, near copy of existing cantrips. |  |
| Ray of Enfeeblement | 2 | 39.5 | 33 | 38 | 42 | 70 | Concentration debuff on a melee enemy; modest impact, repeat save. |  |
| False Life | 1 | 39.4 | 24 | 30 | 8 | 75 | Small temp hit points; trivial to model but weak. |  |
| Wall of Stone | 5 | 39.1 | 42 | 55 | 92 | 65 | Strong battlefield control but terrain and positioning engine heavy. |  |
| Flame Blade | 2 | 39.0 | 32 | 30 | 30 | 75 | Concentration melee spell attack using action each turn; weak damage. |  |
| Shining Smite | 2 | 38.3 | 33 | 30 | 36 | 70 | Smite with advantage on the target; needs hit-triggered cast. |  |
| Spike Growth | 2 | 38.2 | 40 | 42 | 72 | 60 | Area control damaging movement; needs terrain and per-movement damage. |  |
| Animate Dead | 3 | 38.0 | 48 | 40 | 90 | 60 | Strong army builder but one minute cast and summons are costly. | heuristic tier D |
| Dragon's Breath | 2 | 37.9 | 33 | 38 | 50 | 70 | Buffs an ally with a repeatable cone; action economy cost limits value. |  |
| Suggestion | 2 | 37.4 | 30 | 28 | 30 | 60 | Charm save-or-suck, but behavior is hard to apply in combat. |  |
| Blink | 3 | 37.0 | 40 | 40 | 75 | 60 | Random untargetability self buff; ethereal plane handling is awkward. |  |
| Wind Wall | 3 | 35.0 | 35 | 35 | 65 | 65 | Area damage with projectile blocking wall; wall effect needs terrain. |  |
| Ray of Sickness | 1 | 34.6 | 25 | 15 | 12 | 85 | Weak attack roll damage with brief poisoned; near copy of other rays. |  |
| Hellish Rebuke | 1 | 34.5 | 35 | 20 | 45 | 80 | Reaction damage save; needs reaction trigger, modest value. |  |

## Tier C (86)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Warding Bond | 2 | 34.0 | 30 | 38 | 62 | 70 | Resistance and AC bonus for ally, but caster shares damage; linked-damage logic. |  |
| Magic Weapon | 2 | 33.5 | 25 | 20 | 25 | 80 | Plain plus one weapon bonus, no concentration; minor combat impact. |  |
| Dispel Evil and Good | 5 | 33.5 | 35 | 30 | 65 | 70 | Disadvantage only against certain creature types; dismissal is situational. |  |
| Contagion | 5 | 33.4 | 32 | 30 | 58 | 70 | Big damage plus poison, but three-save tracking and touch range limit use. | heuristic tier A |
| Freedom of Movement | 4 | 33.0 | 28 | 22 | 38 | 70 | Counters restrain and paralysis only; situational, needs condition immunity. |  |
| Gust of Wind | 2 | 32.8 | 30 | 38 | 68 | 65 | Push and line control, needs forced movement; modest combat effect. |  |
| Animal Shapes | 8 | 32.5 | 42 | 35 | 95 | 55 | Powerful mass buff but shape change is costly. |  |
| Wish | 9 | 32.1 | 55 | 12 | 95 | 50 | Duplicates other spells or open-ended effects; impractical to model faithfully. |  |
| Prismatic Wall | 9 | 31.6 | 42 | 30 | 92 | 55 | Level 9 layered terrain wall; rarely decisive and very hard to model. | heuristic tier A |
| Levitate | 2 | 30.5 | 28 | 25 | 55 | 60 | Situational single-target removal from melee; needs positioning. |  |
| Shillelagh | 0 | 29.5 | 22 | 15 | 30 | 75 | Druid melee cantrip boost; modest damage gain. |  |
| Calm Emotions | 2 | 29.5 | 22 | 25 | 45 | 65 | Mostly noncombat; suppresses charm/fear, rarely decides a fight. | heuristic tier A |
| Dominate Beast | 4 | 29.4 | 28 | 30 | 68 | 70 | Beast-only control; needs charm commands and rarely has targets. |  |
| Protection from Energy | 3 | 29.2 | 20 | 14 | 25 | 70 | Situational single-type resistance; rarely decides fights. |  |
| Faithful Hound | 4 | 28.8 | 28 | 28 | 68 | 65 | Invulnerable pet dealing small damage; needs a summon-like entity. |  |
| Fog Cloud | 1 | 28.0 | 22 | 30 | 60 | 70 | Heavy obscurement area; needs vision rules, rarely decisive. |  |
| Tsunami | 8 | 26.2 | 30 | 28 | 86 | 60 | Casts in one minute, moving wall terrain; hard to model, rarely used. |  |
| Dimension Door | 4 | 26.0 | 22 | 20 | 55 | 65 | Escape teleport, rarely decides fights. |  |
| True Strike | 0 | 25.5 | 12 | 15 | 25 | 70 | Weak cantrip weapon attack with spell ability; rarely beats other options. |  |
| Antilife Shell | 5 | 24.1 | 22 | 25 | 72 | 60 | Emanation barrier keeps melee foes out; needs movement blocking rules. |  |
| Modify Memory | 5 | 23.5 | 14 | 15 | 40 | 80 | Charm and incapacitate breaks on damage; memory edit is roleplay. |  |
| Major Image | 3 | 23.4 | 30 | 20 | 88 | 60 | Illusion cannot damage or impose conditions; mostly utility in a simulated fight. |  |
| Simulacrum | 7 | 23.0 | 35 | 15 | 95 | 65 | Twelve-hour cast makes it a pre-fight clone, needing summon modeling. |  |
| Expeditious Retreat | 1 | 22.4 | 14 | 8 | 35 | 70 | Extra Dash; positional value only, rarely shapes fights. |  |
| Magic Circle | 3 | 22.0 | 20 | 20 | 70 | 70 | 1-minute cast; type-restricted protection and a terrain-like cylinder. |  |
| True Seeing | 6 | 21.4 | 10 | 8 | 30 | 80 | Grants truesight; matters only against invisible or illusion foes. |  |
| Light | 0 | 21.1 | 3 | 2 | 5 | 90 | Cantrip light on an object; pure utility. |  |
| Animal Friendship | 1 | 20.9 | 5 | 8 | 20 | 80 | Beast-only charm, rarely relevant to fights. |  |
| Darkvision | 2 | 20.8 | 8 | 6 | 25 | 85 | Vision utility; only matters in darkness scenarios. |  |
| Guidance | 0 | 20.5 | 6 | 5 | 20 | 90 | Ability check bonus only; rarely matters in combat. |  |
| Feather Fall | 1 | 20.3 | 9 | 6 | 30 | 80 | Reaction negating fall damage; rarely matters in fights. |  |
| Pass without Trace | 2 | 20.3 | 6 | 3 | 18 | 90 | Stealth bonus only; does not decide combat in a simulator. |  |
| Elementalism | 0 | 20.2 | 4 | 2 | 12 | 90 | Cosmetic cantrip effects with no combat value. |  |
| Protection from Poison | 2 | 20.0 | 7 | 5 | 25 | 80 | Narrow poison defense; rarely decides a fight. |  |
| Alarm | 1 | 19.8 | 3 | 1 | 10 | 92 | Ritual intrusion ward; no effect on a fight. |  |
| Identify | 1 | 19.8 | 1 | 1 | 5 | 97 | Item divination ritual; pure utility. |  |
| Continual Flame | 2 | 19.8 | 1 | 1 | 5 | 95 | Permanent light source; no combat effect. |  |
| Locate Object | 2 | 19.8 | 1 | 1 | 5 | 98 | Pure exploration divination, no combat use. |  |
| Legend Lore | 5 | 19.8 | 1 | 1 | 5 | 99 | Ten minute lore divination. |  |
| Mage Hand | 0 | 19.7 | 3 | 2 | 12 | 95 | Utility cantrip that cannot attack. |  |
| Message | 0 | 19.7 | 2 | 1 | 8 | 95 | Whispered communication cantrip; no combat effect. |  |
| Sending | 3 | 19.7 | 2 | 1 | 8 | 95 | Long-range message; no combat effect. |  |
| Thaumaturgy | 0 | 19.6 | 2 | 2 | 10 | 97 | Cosmetic roleplay cantrip. |  |
| Clairvoyance | 3 | 19.6 | 2 | 2 | 10 | 97 | Ten minute scrying divination, irrelevant to combat. |  |
| Druidcraft | 0 | 19.2 | 1 | 1 | 8 | 95 | Cosmetic cantrip with no combat value. |  |
| Glyph of Warding | 3 | 19.1 | 15 | 12 | 60 | 75 | One hour casting and trap trigger; rarely used mid-fight. |  |
| Longstrider | 1 | 19.0 | 5 | 5 | 25 | 90 | Extra speed rarely decides a fight. |  |
| Purify Food and Drink | 1 | 18.8 | 1 | 1 | 10 | 95 | Utility spell with no combat relevance. |  |
| Secret Chest | 4 | 18.8 | 1 | 1 | 10 | 98 | Item storage utility, never in combat. |  |
| Detect Evil and Good | 1 | 18.6 | 2 | 2 | 15 | 92 | Pure detection utility. |  |
| Tongues | 3 | 18.6 | 2 | 2 | 15 | 95 | Language utility with no combat effect. |  |
| Symbol | 7 | 18.6 | 14 | 22 | 75 | 70 | Needs a prepared trap and trigger; rarely used mid-fight. |  |
| Find Familiar | 1 | 18.5 | 22 | 15 | 85 | 70 | Hour-long ritual; familiar cannot attack, minor combat help. |  |
| Geas | 5 | 18.4 | 8 | 8 | 40 | 85 | One minute cast, long duration charm; not a combat spell. |  |
| Telepathic Bond | 5 | 18.3 | 7 | 6 | 35 | 85 | Communication utility; only minor tactical coordination. |  |
| Enhance Ability | 2 | 18.2 | 6 | 4 | 30 | 85 | Only ability check advantage; no combat impact. |  |
| Water Breathing | 3 | 17.9 | 4 | 3 | 25 | 85 | Exploration utility, only matters in underwater fights. |  |
| Detect Poison and Disease | 1 | 17.8 | 1 | 1 | 15 | 95 | Divination utility only. |  |
| Floating Disk | 1 | 17.8 | 1 | 1 | 15 | 98 | Carrying utility, no combat impact. |  |
| Speak with Animals | 1 | 17.8 | 1 | 1 | 15 | 95 | Communication utility ritual. |  |
| Enthrall | 2 | 17.5 | 4 | 5 | 30 | 85 | Only a Perception penalty; foes in combat auto-succeed. |  |
| Glibness | 8 | 17.3 | 2 | 1 | 20 | 95 | Social check buff with no combat effect. |  |
| Water Walk | 3 | 17.0 | 5 | 5 | 35 | 90 | Travel utility on liquids; rarely combat relevant. |  |
| Jump | 1 | 16.9 | 4 | 3 | 30 | 85 | Pure movement utility. |  |
| Forbiddance | 6 | 16.6 | 10 | 12 | 60 | 80 | Ten minute ward, rarely relevant in a fight. |  |
| Zone of Truth | 2 | 16.5 | 6 | 5 | 40 | 85 | No combat effect; only prevents lying. |  |
| Contact Other Plane | 5 | 16.3 | 2 | 1 | 25 | 95 | Divination with a self-harm risk; not a combat spell. |  |
| Illusory Script | 1 | 15.8 | 1 | 1 | 25 | 95 | Secret writing; no combat relevance. |  |
| Create or Destroy Water | 1 | 15.6 | 2 | 2 | 30 | 95 | Pure utility with no combat effect. |  |
| Find Steed | 2 | 15.5 | 18 | 15 | 90 | 75 | Summoned mount; mostly mobility, costly summon stat block. | heuristic tier A |
| Plant Growth | 3 | 15.4 | 10 | 8 | 60 | 70 | Huge slow-terrain area but action version rarely used; terrain cost. |  |
| Daylight | 3 | 14.8 | 8 | 6 | 55 | 80 | Light only; matters just against darkness effects. |  |
| Spider Climb | 2 | 14.7 | 5 | 4 | 45 | 85 | Movement utility with little combat impact. |  |
| Detect Magic | 1 | 14.4 | 3 | 3 | 40 | 95 | Pure divination utility; sensing magic never changes combat. |  |
| Arcane Lock | 2 | 13.8 | 1 | 1 | 35 | 98 | Door locking utility with no combat effect. |  |
| Mislead | 5 | 13.6 | 14 | 10 | 82 | 70 | Invisibility plus illusory double; mostly utility and hard to model. |  |
| Sequester | 7 | 13.6 | 2 | 2 | 40 | 95 | Storage and hiding spell with no combat use. |  |
| Alter Self | 2 | 13.4 | 8 | 6 | 62 | 85 | Mostly utility and disguise; shape change needs new behavior. |  |
| Prestidigitation | 0 | 13.3 | 2 | 1 | 40 | 95 | Pure flavor cantrip with no combat effect. |  |
| Clone | 8 | 13.3 | 2 | 1 | 40 | 95 | One hour resurrection insurance with 120 day delay. |  |
| Dancing Lights | 0 | 13.1 | 3 | 2 | 45 | 90 | Light cantrip; no direct combat effect. |  |
| Create Undead | 6 | 13.0 | 15 | 15 | 95 | 75 | One-minute night ritual creating ghoul minions; rarely cast mid-fight. |  |
| Tiny Hut | 3 | 12.9 | 7 | 8 | 65 | 75 | 1-minute cast, 8-hour shelter; barrier rarely used mid-fight. |  |
| Gentle Repose | 2 | 12.8 | 1 | 1 | 40 | 98 | Corpse preservation ritual; no combat relevance. |  |
| Speak with Plants | 3 | 11.5 | 4 | 5 | 60 | 90 | Utility communication and terrain tweak; never decides fights. |  |
| Gate | 9 | 11.5 | 12 | 15 | 95 | 65 | Planar portal; combat use needs summoning named creature, unpredictable. |  |

## Tier D (61)

| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |
|---|--:|--:|--:|--:|--:|--:|---|---|
| Meld into Stone | 3 | 11.2 | 4 | 4 | 60 | 90 | Hiding and travel utility, no combat effect. |  |
| Hallow | 5 | 11.2 | 12 | 12 | 92 | 80 | 24-hour casting area enchantment; terrain and base-defense utility. |  |
| Control Water | 4 | 11.0 | 12 | 10 | 90 | 75 | Situational water manipulation; needs water terrain and mostly utility. | heuristic tier B |
| Tree Stride | 5 | 11.0 | 7 | 5 | 70 | 80 | Teleport between trees needs terrain features; little fight impact. |  |
| Contingency | 6 | 11.0 | 10 | 12 | 88 | 70 | Ten minute cast; meta spell wrapping another spell, hard to model. |  |
| Disguise Self | 1 | 10.9 | 4 | 3 | 60 | 90 | Social illusion with no combat effect. |  |
| Mending | 0 | 10.8 | 1 | 1 | 50 | 95 | Object repair, no combat use. |  |
| Nondetection | 3 | 10.8 | 1 | 1 | 50 | 95 | Anti-divination utility. |  |
| Commune with Nature | 5 | 10.8 | 1 | 1 | 50 | 98 | Information-gathering ritual with no combat effect. |  |
| Teleportation Circle | 5 | 10.8 | 6 | 6 | 70 | 80 | 1-minute cast to preset destination; travel utility, not combat. |  |
| Rope Trick | 2 | 10.4 | 8 | 8 | 80 | 85 | Extradimensional hideout; escape or rest utility, needs terrain support. |  |
| Detect Thoughts | 2 | 10.1 | 3 | 2 | 60 | 90 | Information-gathering utility. |  |
| Comprehend Languages | 1 | 10.0 | 0 | 0 | 50 | 97 | Language utility with no combat value. |  |
| Magic Mouth | 2 | 10.0 | 0 | 0 | 50 | 95 | Message trigger utility with no combat use. |  |
| Magic Jar | 6 | 10.0 | 12 | 10 | 95 | 70 | Possession needs body swap; long cast and risky in combat. |  |
| Animal Messenger | 2 | 9.8 | 1 | 1 | 55 | 98 | Message delivery utility; no combat relevance. |  |
| Create Food and Water | 3 | 9.8 | 1 | 1 | 55 | 95 | Survival utility with no combat effect. |  |
| Gaseous Form | 3 | 9.8 | 8 | 6 | 80 | 85 | Utility shape change; caster cannot attack, so no fight impact. | heuristic tier A |
| Antipathy/Sympathy | 8 | 9.8 | 4 | 6 | 70 | 85 | One hour cast area-denial effect; not usable in combat. |  |
| Planar Ally | 6 | 9.4 | 10 | 8 | 90 | 80 | Ten minute cast negotiated ally with payment; not combat usable. |  |
| Project Image | 7 | 8.9 | 4 | 3 | 70 | 90 | Remote illusion for scouting and talk; never decides a fight. |  |
| Silent Image | 1 | 8.8 | 8 | 6 | 85 | 80 | Visual illusion with no mechanical effect in a combat sim. | heuristic tier B |
| Unseen Servant | 1 | 8.8 | 1 | 1 | 60 | 95 | Cannot attack; pure utility servant. |  |
| Locate Animals or Plants | 2 | 8.8 | 1 | 1 | 60 | 95 | Pure divination utility. |  |
| Speak with Dead | 3 | 8.8 | 1 | 1 | 60 | 95 | Divination roleplay utility. |  |
| Commune | 5 | 8.8 | 1 | 1 | 60 | 95 | Yes/no divination, no combat effect. |  |
| Word of Recall | 6 | 8.1 | 3 | 2 | 70 | 90 | Escape teleport, but needs a sanctuary and rarely used mid-fight. |  |
| Augury | 2 | 7.8 | 1 | 1 | 65 | 95 | Omen divination with no combat effect. |  |
| Knock | 2 | 7.8 | 3 | 1 | 70 | 92 | Opens locks; utility only. |  |
| Fabricate | 4 | 7.8 | 1 | 1 | 65 | 95 | Ten-minute crafting spell. |  |
| Plane Shift | 7 | 7.8 | 6 | 6 | 85 | 80 | Travel spell; offensive banishing use needs touch attack not modeled. |  |
| Minor Illusion | 0 | 7.7 | 5 | 4 | 80 | 85 | Utility cantrip illusion; no direct combat effect. |  |
| Planar Binding | 5 | 7.7 | 5 | 4 | 80 | 80 | One-hour ritual binding creatures; never happens in a fight. |  |
| Awaken | 5 | 7.6 | 2 | 2 | 70 | 97 | Eight-hour roleplay ritual; no combat relevance. |  |
| Instant Summons | 6 | 7.6 | 2 | 2 | 70 | 90 | Object retrieval utility, one minute cast, no combat effect. |  |
| Find Traps | 2 | 7.3 | 2 | 1 | 70 | 92 | Exploration detection only. |  |
| Private Sanctum | 4 | 7.1 | 3 | 2 | 75 | 90 | Ten-minute security ward; no direct combat effect. |  |
| Passwall | 5 | 7.0 | 5 | 5 | 85 | 90 | Terrain utility for passage through walls; no combat role. |  |
| Divination | 4 | 6.8 | 1 | 1 | 70 | 95 | Information spell with GM-adjudicated answer, no combat effect. |  |
| Demiplane | 8 | 6.7 | 5 | 4 | 85 | 85 | Hideout door utility; rarely used mid-fight. |  |
| Dream | 5 | 6.6 | 2 | 2 | 75 | 90 | Out-of-combat messaging spell. |  |
| Phantom Steed | 3 | 6.4 | 5 | 3 | 85 | 88 | Ritual-length mount for travel; needs a creature. |  |
| Seeming | 5 | 6.4 | 3 | 3 | 80 | 90 | Disguise illusion; no direct combat effect. |  |
| Wind Walk | 6 | 6.4 | 3 | 3 | 80 | 85 | Travel spell with one-minute casting and shape change. |  |
| Arcane Eye | 4 | 6.1 | 3 | 2 | 80 | 90 | Scouting only; no combat effect. |  |
| Arcanist's Magic Aura | 2 | 5.8 | 1 | 1 | 75 | 95 | Illusion for disguising auras; no combat use. |  |
| Reincarnate | 5 | 5.8 | 1 | 1 | 75 | 95 | One-hour ritual resurrection; never in combat. |  |
| Find the Path | 6 | 5.3 | 2 | 1 | 80 | 94 | Navigation divination with long casting time. |  |
| Stone Shape | 4 | 5.1 | 3 | 2 | 85 | 85 | Terrain and object utility with no combat effect. |  |
| Hallucinatory Terrain | 4 | 4.6 | 2 | 2 | 85 | 95 | Ten minute cast terrain illusion; not a combat spell. |  |
| Creation | 5 | 4.6 | 2 | 2 | 85 | 90 | Crafting utility creating objects. |  |
| Scrying | 5 | 4.6 | 2 | 2 | 85 | 90 | Divination ritual, never decides a fight. |  |
| Guards and Wards | 6 | 4.4 | 5 | 3 | 95 | 85 | Hour-long casting, area defense; not a combat spell. |  |
| Locate Creature | 4 | 4.3 | 2 | 1 | 85 | 92 | Divination for tracking; never used in combat. |  |
| Transport via Plants | 6 | 4.3 | 2 | 1 | 85 | 92 | Travel spell; no combat role. |  |
| Magnificent Mansion | 7 | 4.2 | 3 | 1 | 88 | 92 | Extradimensional dwelling; pure utility. |  |
| Control Weather | 8 | 4.0 | 2 | 2 | 88 | 95 | Ten minute cast weather change; no combat use. |  |
| Programmed Illusion | 6 | 3.7 | 3 | 2 | 92 | 90 | Triggered illusion for trickery; no combat effect and costly illusions. |  |
| Move Earth | 6 | 3.5 | 2 | 3 | 92 | 95 | Slow terrain reshaping utility; never decides a fight. | heuristic tier B |
| Astral Projection | 9 | 3.4 | 3 | 1 | 92 | 92 | Planar travel ritual; never decides a fight. |  |
| Mirage Arcane | 7 | 3.2 | 1 | 1 | 88 | 95 | Ten minute cast mile-wide terrain illusion; no combat role. |  |
