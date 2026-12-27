# Decision report: 125 On-hit damage riders: Hex, Hunter's Mark and Divine Smite

Auto mode, design ticket, no engine code. Grilling: main thread asked, one `sonnet` grilling subagent answered, two rounds. Research: two `haiku` subagents (engine hit path, batch policy), notes in `125-research-*.md`. Council: Claude seat only in the end (GPT skipped, Copilot credits 18 <= 20; Gemini hung and was cancelled).

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| 1 | Rider shape | ModifierTarget `extra_damage`; separate Mark effect; reuse `damage_rolls` | `extra_damage {dice, type, from: source/bearer, attack}`, change `none` | main, subagent accepted |
| 2 | Damage rules | every hit vs once-per-turn; crit doubling | attack-roll hits only, every hit, crit doubles, own `adjust_damage`, ExtraDice reaches it, fires on 0-HP targets | main; subagent's skip-at-0-HP withdrawn |
| 3 | Weapon filter | AttackFilter `weapon`/`melee_weapon` computed; per-action flag | computed: an attack roll no spell makes; natural and unarmed count | main, accepted |
| 4 | Divine Smite timing | own-hit window; `--smite` on the attack; 2014 next-hit buff | own-hit window after the target's Hit window, before damage | main, accepted |
| 5 | Fiend/Undead dice | `creature_type_gate` on Damage; agent clause | gate on Damage (073 semantics) | main, accepted |
| 6 | Hex/HM side clauses | model; agent clause | Hex `ability_checks {strength}` disadvantage (fixed), rest agent clauses | main, accepted |
| 7 | Moving the mark | 094 grant later; free auto-move; new command now | later build B3, blocked by 094 | main, accepted |
| 8 | Mark cast value | formula | rider avg x expected hits x min(horizon, target survival) x keep; mark cast before the Action as a rider-only exception | main + subagent tweak |
| 9 | Smite policy | every hit at declared slot with HP-left cap; crits only; slot pricing | every hit when value > resource cost, capped by HP left | main, accepted |
| 10 | Spell lift | caster role; move to a martial | caster role, low read recorded as a known bias | main, accepted |
| 11 | Build split | B1/B2/B3 + grilling; one build | split; 114 re-blocked to B1 and keeps `within` | main, accepted |
| 12 | Recast after the bearer drops | allow when held instances sit on downed/gone creatures; keep refusal | allow, general rule, reads HP and presence | main, accepted with test guard |
| 13 | Own-hit window edges | — | not opened if Bonus spent, no slot, or miss; once per attack; non-Damage effects after damage, skipped on dead target | main, accepted |
| 14 | Riders stacking on one hit | — | fixed roll order: attack, marks, bearer riders, own-hit spell | subagent concern, adopted |

## Audit

- Round 1: claude APPROVE 8, one minor (roll order contradicted the "joins the attack's damage" line). Fixed in b74f6c6.
- Round 2: claude APPROVE 8, none. Gemini seat hung past 10 minutes and was cancelled; approved on the Claude seat alone.
- Declined minor problems: none.

## Surfaced

- Build on-hit damage riders | task | blocked by 125
- Build the own-hit window and Divine Smite | task | blocked by Build on-hit damage riders
- Move a Hex or Hunter's Mark mark | task | blocked by Build on-hit damage riders, Build repeat spell attacks (094)
- Other SRD on-hit spells (Divine Favor, Searing Smite, Shining Smite, Ensnaring Strike) | grilling | blocked by Build the own-hit window and Divine Smite
- Map change: Build Conjure Minor Elementals (114) blocked by Build on-hit damage riders in place of 079
