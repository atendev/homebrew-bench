# 082 Barrier, cage and terrain spells: decision report

Auto mode. The main thread wrote each question with options and a recommendation; a sonnet grilling subagent decided (two rounds, 20 questions). It accepted every recommendation, with refinements noted below. The council verdict is added after the audit. Builds on 080 (zones) and 081 (summons).

| # | Question | Options | Decision | By |
|---|---|---|---|---|
| 1 | Model geometry or terrain? | (a) no grid, decompose into bands, engagement, zones; (b) barrier-position model | (a): a grid touches every movement, targeting and reaction path in every fight, while these spells' combat value fits a seal, zones, Prone and lost concentration (reason added in audit round 1) | grilling subagent, main thread |
| 2 | Enclosures | (a) `seal` effect, sealed-off state; (b) Incapacitated; (c) clause only | (a), refined: one shared predicate on every path | grilling subagent |
| 3 | Size limit | (a) `size_max` on seal, read by `SavingThrow::reaches`; (b) key on SavingThrow only; (c) none | (a), changed in audit round 1: a seal-reach predicate on the seal effect itself, shared by engine and planner, so saveless Area seals are covered and a save's damage still lands on a creature too big to seal | grilling subagent, main thread |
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

Council audit, auto mode two-seat: claude (haiku) and gemini (gemini-4-neon). The gpt seat was skipped because Copilot had 18 credits left, at or below the 20-credit floor. Verdict: APPROVE at round 2, claude 8, gemini 9, gpt skipped.

Round 1: claude DISAPPROVE 7, gemini DISAPPROVE 6. The main thread fixed these:

| Problem | Seat | Fix |
|---|---|---|
| No reason given for rejecting a positional model (blocking) | claude | The Resolution's opening gives the cost-benefit reason (ADR 0003 bands, ADR 0017 clauses); report row 1 states it |
| `size_max` through `SavingThrow::reaches` misses saveless Forcecage and would skip a save's damage (blocking) | gemini | A seal-reach predicate on the seal effect, shared by engine and planner, gates only the seal |
| No planner value for wall zones (blocking) | gemini | `appear`, plus `end_turn` only on members that can't move; policy bump; in build ticket 5 |
| Build ticket 4 left to invent caster-turn valuation (blocking) | gemini | New bullet: turns within `BUFF_HORIZON`, past-horizon zero (Storm's turn 3 a known undervalue), `pick` on min(N, opponents), `break_concentration` zero as a known bias, policy bump |
| Build ticket 1 marked blocked by nothing (blocking) | gemini | Blocked by 080's *Build zones* and 081's *Build summoned combatants* |
| Area seals catching allies unspecified | gemini | Area seals fill only from fitting opponents and catch no ally |
| Storm's turns 2 to 10 name no moment | gemini | They are `source_start_turn` zones |
| "Existing movement predicate" doesn't match `movement_affordable` | gemini | "Can move" reads `walk_speed` above 0 and `can_act` |
| Forcecage 10-ft cube unexplained | claude | Rebutted: the box form is up to 10 ft per the spell; the entry says so |
| Wall of Force sphere vs dome | claude | Rebutted: a globe or dome of radius up to 10 ft; a dome reads as a sphere because shape only sets the size-class count |

The main thread also found that 080 and 081 each claimed ADR 0025, so the cross-link now names those ADRs by title.

Round 2: claude APPROVE 8, gemini APPROVE 9, both rebuttals accepted.

Declined minor problems (1): claude's round 2 note that the cited line numbers (`engine.rs:3438`, `engine.rs:3575`, `tactics.rs:33`) were unchecked. The main thread checked them against the source before citing them.
