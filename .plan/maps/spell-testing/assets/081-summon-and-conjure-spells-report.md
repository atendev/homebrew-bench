# 081 Summon and conjure spells: decision report

Grilling ticket, auto mode. Two grilling rounds (main thread asked, sonnet grilling subagent decided) in the first thread; the council audit ran in the pickup thread. Council: two-seat auto mode (claude haiku, gemini-4-neon); gpt skipped, Copilot credits 18 <= 20. Gate used: wayfinder-runner council audit (the repo's AGENTS.md defines no ticket loop).

## Decisions from grilling

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | How to sort the spells | one model for all; families by SRD 5.2.1 text | Four families by what the effects hold, no family field | grilling subagent |
| 2 | Shapechange, True Polymorph, Polymorph | model form replacement; out of scope | Out of scope; intake refuses with "form replacement is not modeled"; Polymorph keeps its agent clause | grilling subagent |
| 3 | Creature summons: combatant or damage rider | combatant; rider | Combatant, because HP soak and Dodge-when-uncommanded are the summon's real value and cost | grilling subagent |
| 4 | How an entry holds the creature | reference a monster file; inline template | Inline stat block template; numbers may name cast level, spell attack, save DC, spellcasting modifier, PB; fingerprint covers it | grilling subagent |
| 5 | Variant choices (dragon resistance, insect form, object size) | model all; one per entry | One per entry, the rest stay agent clauses | grilling subagent |
| 6 | Size limits | combatant cap; HP cap; both | At most 10 combatants per cast, checked at load; no HP cap, since the round cap bounds runtime | combatant cap: grilling subagent; no HP cap: main thread |
| 7 | Initiative | roll; slot after summoner | Slot after summoner, no roll, creation order, acts in the round it appears | grilling subagent |
| 8 | Position | engaged; near band | Near band to everyone, engaged with nobody | grilling subagent |
| 9 | Command | always free; per-entry | `command: free` or `command: bonus_action` per entry; uncommanded summons only Dodge | grilling subagent |
| 10 | Control | policy; user; agent | Batch: policy on the summoner's side. Live: user drives party summons, agent drives monster summons | grilling subagent |
| 11 | End state | Dead; Unconscious; new state | New terminal vanished state at 0 HP, on spell end or concentration loss, or summoner death | grilling subagent |
| 12 | Win check | count summons; ignore them | A side with only summons left loses | grilling subagent |
| 13 | Casualties | count; never | Never casualties; `pc_deaths` and role warnings filter them | grilling subagent |
| 14 | RNG | separate stream; encounter stream | Encounter stream in turn order; a no-summon fight draws as today, with a test | grilling subagent |
| 15 | Planner value of a summon cast | damage only; damage plus soak | Expected damage per round over the buff horizon; soak unvalued, recorded in ADR 0012 as a known bias | main thread |
| 16 | Diagnostic | per summon; credited to the cast | Credited to the cast; side totals include summons | grilling subagent |
| 17 | Spiritual Weapon, Arcane Hand, Arcane Sword, Conjure Fey | creatures; repeat grant | Repeat grant: a Bonus Action repeating the entry's effects at cast level, any enemy, no engagement check, gone once the caster is down | grilling subagent |
| 18 | Conjure Animals, Elemental, Celestial, Woodland Beings, Minor Elementals | combatants; zones | Zones, through a grilling ticket blocked by 080 | grilling subagent |
| 19 | Other summons | in; out | Find Steed, Simulacrum, Gate, Planar Binding, Find Familiar, Faithful Hound out; Animate Dead and Create Undead noted as pre-cast candidates | grilling subagent |
| 20 | Build order | one ticket; six tickets | Six tickets and a new ADR "Summoned combatants" | grilling subagent |

## Decisions from the audit

Round 1: claude DISAPPROVE 6, gemini DISAPPROVE 6. All fixes and rebuttals by the main thread.

| Problem | Seat | Choice |
|---|---|---|
| Soak unvalued while lift is a win-rate verdict (blocking) | claude | Rebutted and guarded. The bias touches only when the policy casts; once cast, the summon soaks and lift counts it. The planner already values temp HP at zero (`tactics.rs:1483`). A soak term was rejected because enemy targeting decides whether the summon is hit. Guard: the SRD entries ticket checks each summon is cast at its level, else surfaces a soak-term ticket. |
| Conjure zone classification has no evidence (blocking) | claude | Fixed: quoted the SRD 2024 JSON ("intangible", "pillar of light", "flit around you") and stated the answer for those spells. |
| Count cap derivation unclear (minor) | claude | Fixed: the loader evaluates any count formula at the maximum of every input. |
| Policy omits command and repeat Bonus Action scoring (blocking) | gemini | Fixed: both are scored as expected damage this round, taken when they beat every other Bonus Action plan; a repeat cast is valued over the buff horizon; a new concentration spell counts lost repeats. |
| Repeat could fire on the cast turn (blocking) | gemini | Fixed: later turns only, per SRD "on your later turns". |
| Command rules unclear (blocking) | gemini | Fixed: one Bonus Action commands every summon of the cast, allowed on the cast turn; "since the summon appeared" covers a new summon; `free` summons are always commanded. Summon Dragon and Giant Insect are `free`, Animate Objects `bonus_action`, from SRD text. |
| Non-integer results vs "half, round down" (minor) | gemini | Fixed: division rounds down. |
| PB 6 does not bound CR 21-30 monsters (minor) | gemini | Fixed: the check uses PB 9. |
| Conjure zone shapes differ (minor) | gemini | Fixed: ticket 6 is "Conjure spells as zones" and lists each shape. |
| Repeat damage attribution (minor) | gemini | Fixed: credited to the granting cast. |

Round 2: claude APPROVE 8, gemini APPROVE 8. Council APPROVE at round 2.

Declined minor problems:
- claude r2: command types taken on the draft's word. Declined: the main thread checked the SRD JSON ("no action required by you" for Summon Dragon and Giant Insect; "a Bonus Action to mentally command" for Animate Objects).
- claude r2: the cast guard misses a summon cast too rarely. Declined: each lift row already reports its cast count, so a rare cast shows in the report; a threshold would be a guess.
- gemini r2: the count check names maxima only for cast level, modifier and PB, not attack bonus or save DC. Declined: the rule is "the largest value of every input it may name", and those two follow from the same maxima (DC 8 + 10 + 9 = 27, attack +19); the build ticket applies it.
- gemini r2: the command Bonus Action is scored by damage only, leaving out control or healing for homebrew summons. Declined: it matches the damage-only summon cast value (decision 15), and the commanded summon's own plan still uses full ADR 0012 scoring.

## Surfaced tickets

1. Build summoned combatants | build | none. Baselines move only in version fields.
2. Batch policy for summons | build | blocked by 1. Policy bump, version-field moves only.
3. SRD summon entries | build | blocked by 1, 2. Regen ticket.
4. Build repeat spell attacks | build | none. Regen ticket with a diff of the moved rows.
5. Skill: summon spells | build | blocked by 1 to 4. Docs only.
6. Conjure spells as zones | grilling | blocked by Persistent zone and aura spells (080).
