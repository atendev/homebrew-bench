# 116 Flesh to Stone three-save count: decision report

Auto mode. The main thread wrote two rounds of questions with recommendations. A grilling subagent (sonnet) decided them. The council audited the resolution. Gate: wayfinder-runner council audit (the repo's AGENTS.md defines no ticket loop).

## Decisions

| # | Question | Options | Choice | Maker |
|---|---|---|---|---|
| 1 | Worth adding? | A save count; B leave out with absence pin; C flat expected value | A. Flesh to Stone plus four SRD monster actions (Cockatrice, Gorgon, Basilisk, Medusa) need it; an agent clause can't keep a tally | main thread rec, grilling subagent accepted |
| 2 | Where it lives | A key on saving throw; B field on `until_save`; C new effect variant | A, `save_count` beside 106's `repeat_damage`: the save owns the group and writes the count once | accepted |
| 3 | Shape | `{successes (default 1), failures, conditions}`; names `on_count`/`then`; allow timed modifiers | `conditions`, condition effects only, keeps ADR 0005 closed. Subagent's extra rule (a listed condition may not carry `save_count`/`repeat_damage`) dropped in round 2: `ConditionEffect` has no such keys | accepted; round-2 correction by main thread, accepted |
| 4 | Does the landing failure count? | A yes; B repeat failures only | A. Cockatrice calls the landing save "First Failure"; Flesh to Stone says "fails its saves three times". Successes count repeat saves only. ADR and loader error say so | accepted |
| 5 | Reaching a count | as written | Successes reached: group ends. Failures reached: instances end, then listed conditions land with the group's source and source_ability. Below the count only the tally changes | accepted |
| 6 | Loader refusals | as written; subagent proposed duplicate refusal, concentration rule, cap of 10 | 106 one-group rule; failures < 2; successes < 1; empty `conditions`; `until_save` in `conditions`. Round 2 dropped the duplicate refusal (harmless, old instances end first), the cap (planner DP is bounded by H) and the new concentration rule (instead: every existing load walk visits `save_count.conditions`) | accepted |
| 7 | State and settings | stored on instances, ignored with `repeat_saves` off; or refuse to run | stored on each group instance; no new flag; ignored with `repeat_saves` off, ADR note only (no warning channel) | accepted |
| 8 | Order with repeat damage | as written | roll all; saved groups end; failed groups deal `repeat_damage`; reached groups convert even if that damage dropped the bearer; a down bearer's tally freezes and resumes when it is back up | accepted; subagent's concentration reason dropped as wrong (bearer is not the caster) |
| 9 | Batch planner | DP over (s, f) for H rounds | held term plus converted term, each times concentration-hold when concentration-tied; Petrified uses the stop-acting per-round value; nothing valued past concentration | accepted |
| 10 | Live mode and events | as written | no prompt; tally in `repeat_save` events; new `save_count` event; `bench show` shows the tally; stable strings | accepted |
| 11 | Flesh to Stone entry | as written | Restrained `until_save {con, concentration: true}`, `save_count {3, 3, [Petrified, concentration]}`, constructs excluded; agent clauses for success Speed 0 and full-minute permanence; no clause-text pin (round 2) | accepted |
| 12 | Legacy `two_stage` | doc comment plus spell-loader refusal of non-null | as written, fixture nulls stay | accepted |
| 13 | Builds | (a) Build save counts, blocked by Build repeat-save damage; (b) Build Flesh to Stone entry (regen), blocked by (a); (c) petrifying monster actions, blocked by (a), or Out of scope | all three surfaced; (c) lower priority, the master places it; (a) reuses 106's one-group rule as a shared function | accepted |

## Audit

- Seats: auto mode, two-seat. GPT skipped (Copilot credits 18 <= 20). Gemini seat (gemini-4-neon) stalled past 10 minutes in round 1 and was cancelled per the master's brief; the audit went on with the Claude seat alone.
- Round 1, Claude seat: APPROVE 8, three minor problems, all fixed: a success below the count leaves the target Restrained (SRD text); a down bearer's tally resumes when it is back up; construct exclusion stands in for automatic success via `SavingThrow::reaches`.
- Round 2, Claude seat (sole seat, confirming the fixed hunks): APPROVE 9, one minor problem.
- Verdict: COUNCIL APPROVE | round 2 | claude 9 | gemini cancelled (stalled) | gpt skipped.

## Declined minor problems

- The SRD quote "stays Restrained until its third success" rests on the brief, not a file the seat read (Claude seat, round 2). Declined: the text is in `data/srd/2024/5e-SRD-Spells.json`, entry `flesh-to-stone` ("If it successfully saves against this spell three times, the spell ends"), which the main thread read; no change to the decision.
