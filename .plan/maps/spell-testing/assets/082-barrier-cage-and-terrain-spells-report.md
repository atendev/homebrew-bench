# 082 Barrier, cage and terrain spells: decision report

Auto mode. The main thread wrote each question with options and a recommendation; a sonnet grilling subagent decided (two rounds, 20 questions). It accepted every recommendation, with refinements noted below. The council verdict is added after the audit. Builds on 080 (zones) and 081 (summons).

| # | Question | Options | Decision | By |
|---|---|---|---|---|
| 1 | Model geometry or terrain? | (a) no grid, decompose into bands, engagement, zones; (b) barrier-position model | (a) | grilling subagent |
| 2 | Enclosures | (a) `seal` effect, sealed-off state; (b) Incapacitated; (c) clause only | (a), refined: one shared predicate on every path | grilling subagent |
| 3 | Size limit | (a) `size_max` on seal, read by `SavingThrow::reaches`; (b) key on SavingThrow only; (c) none | (a) | grilling subagent |
| 4 | Enclosure entries | (a) Sphere save+seal, Forcecage box, Wall of Force dome; (b) also cage form | (a), notes say the area pick is a size-class count | grilling subagent |
| 5 | Win check | (a) all standing sealed = loss for that side; (b) run to cap; (c) count as dead | (a), refined: `won_by_seal` and a draw case | grilling subagent |
| 6 | Seal policy | (a) factor 1.0 over horizon x concentration; (b) also price the fight end | (a), (b) a known bias | grilling subagent |
| 7 | Damaging walls | (a) `wall: true`, batch step-out; (b) members stay; (c) crossing reading | (a), (c) a later ticket if needed | grilling subagent |
| 8 | Caster-turn moments | (a) `source_start_turn`, `source_end_turn`, `turns`, `pick`, shared roster; (b) leave both out | (a) | grilling subagent |
| 9 | Concentration break and entries | (a) `break_concentration`, size class large; (b) `encounter` size class | (a), bias recorded in entry notes | grilling subagent |
| 10 | Reverse Gravity | (a) out; (b) lifted state | (a) | grilling subagent |
| 11 | Other terrain spells | (a) out except Grease; refuse terrain-only homebrew; (b) refuse any terrain part | (a) | grilling subagent |
| 12 | Banishment and Maze | (a) note to 078; (b) block 078 | (a); main thread dropped a wrong repeat-save remark | grilling subagent, main thread |
| 13 | `pick` targets | (a) opponents only; (b) opponents then allies | (a), subagent withdrew (b) | grilling subagent |
| 14 | Seal and zone rosters | (a) drop from rosters (080 leave rule); (b) skip while sealed | (a) | grilling subagent |
| 15 | Both sides sealed | (a) draw; (b) run to cap | (a), a result of its own | grilling subagent |
| 16 | Reporting | (a) `won_by_seal` flag and log line; (b) also a lift column | (a); the draw never sets it | grilling subagent |
| 17 | Wall step-out limits | (a) only if it can move, via the existing predicate; (b) always | (a) | grilling subagent |
| 18 | Sealed creature's effects | (a) concentration holds, summon command crosses; (b) command blocked | (a), stated in the ADR | grilling subagent |
| 19 | Live mode | (a) reuse `bench action`, refusal names seal and spell; (b) new command | (a) | grilling subagent |
| 20 | Records | (a) new ADR, cross-linked to 0003 and 0025; (b) amend 0025 | (a) | grilling subagent |

Six build tickets are surfaced in the Resolution: three regen tickets (2, 4, 5), two engine tickets with no regen (1, 3), and one skill ticket (6).

## Audit

