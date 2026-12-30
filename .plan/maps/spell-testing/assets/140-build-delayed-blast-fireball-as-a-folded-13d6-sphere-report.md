# 140 Delayed Blast Fireball: decision report

## Decisions
1. Planner read moved by the empty hold: `breaks_own_concentration` refused every concentration cast while the caster had any condition on a living opponent. Options: narrow fix here, fix the rule broadly (own ticket), accept and disclose. Choice: narrow fix (user).
2. Narrow fix shape: `SpellEffect::is_concentration_blast` (only area damage saves, no repeat or delayed). "Holds nothing modelled" also matched Mind Spike and nine partly modeled spells, and dragon fixtures cast Mind Spike, so it was rejected (agent). No epoch bump: no stored row casts a matching spell.
3. Intake fold pattern also requires an area save, so a homebrew fold gets the same planner treatment (council, round 1).

## Reads of a combatant's concentration
| Read | Effect of the empty hold |
| --- | --- |
| `tactics/threat.rs` `breaks_own_concentration` | fixed: free to replace |
| `tactics/summon.rs` `dismissal_cost` | 0: no summons or repeat |
| `tactics/threat.rs` `concentration_keep`, `zone.rs`, `value.rs`, `hold.rs` | read the new cast or zones, not the held field |
| opponent targeting and valuation, counters | no read of the field |
| `engine/concentration.rs` damage save | rolls; a failure ends only the hold |
| `engine/resist.rs` on that save | batch never spends Legendary Resistance; live offers the DM the window |
| `engine/cast.rs` replacement | logs "loses concentration", ends nothing |
| `engine/pre_cast.rs` | would refuse a second concentration pre-cast; unreachable, DBF is an action spell and pre-casts take long ones (ADR 0024). Accepted. |
| `engine/delayed.rs`, `repeat.rs`, `zone.rs` | DBF has none of these |
| `live/overrides.rs`, leaving the fight | ends only the hold |
| `digest.rs`, `spell_lift.rs` label | output only |

## Level 7 win lift (headline row, party level 13)
| Spell | Lift [interval] |
| --- | --- |
| divine-word | 0.0733 [0.0478, 0.0988] |
| finger-of-death | 0.0533 [0.0244, 0.0823] |
| **delayed-blast-fireball** | 0.0483 [0.0231, 0.0736] |
| fire-storm | 0.0467 [0.0204, 0.0730] |
| prismatic-spray | 0.0250 [-0.0005, 0.0505] |
| arcane-sword | 0 |
| etherealness, teleport | never cast |
| regenerate, resurrection | not measured |

It is level with Fire Storm and Finger of Death. Upcast rows: level 8 -0.016 [-0.0295, -0.0025], level 9 0.0167 [-0.0012, 0.0345]. No existing row moved.

## Audit
Council, two seats (gpt skipped: Copilot credits 17 <= 20). Round 1: claude DISAPPROVE 7 (1 blocking, 3 minor, all fixed), gemini APPROVE 9. Round 2: claude APPROVE 9, gemini APPROVE 10. Nothing declined.

`scripts/slow-tests.sh` did not finish: another worktree held the build lock. The new tests run in under 0.1 s together.
