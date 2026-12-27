# 107 Delayed Blast Fireball growth: decision report

Branch `t3/delayed-blast-fireball-growth-design`. Grilling ticket, design only, auto mode. Audit: council-audit, two-seat auto (gpt skipped: Copilot credits 18 <= 20). Round 1 DISAPPROVE (claude 6, gemini 6), round 2 APPROVE (claude 8, gemini 8), round 3 confirming APPROVE (claude 8, gemini 10). Two minor problems declined in total. Repo gates: AGENTS.md defines no ticket loop, so the runner's gates applied.

## Decisions

1. **Add growth to the closed vocabulary?**
   - Options: A full vocabulary (placed zone with an `end` moment, `grow` key, voluntary end of concentration, batch detonation rule, planner valuation: about three build tickets plus ADR 0025 and 0028 sections); B no new vocabulary, fold one growth step into a data-only entry; C leave the spell out.
   - Choice: B. Made by: main thread recommendation, accepted by the grilling subagent. Reason: the fold prices the best RAW play at a fraction of A's cost; C leaves level 7 thinner for nothing.
2. **Base dice.** Options: 13d6 (one growth step at the cast turn's end, then end concentration right after that turn) or 12d6. Choice: 13d6, upcast `extra_dice 1d6` per slot. Made by: main thread, accepted; the grilling subagent added that the clause must name the sequence and that a DM who rejects ending concentration between turns treats it as a house ruling.
3. **Concentration flag.** Options: `true` (casting ends the caster's other concentration; leaves an empty hold) or `false` (keeps prior concentration, which RAW forbids). Choice: `true`. The build tests prior concentration ends, a failed save on the empty hold does nothing, replacement is valued 0, and every engine and policy read of concentration is unmoved; else it stops and surfaces. Made by: main thread, tightened by the grilling subagent and the gemini seat (round 1, blocking).
4. **Timing gap.** The explosion lands at cast, not at the turn's end. Accepted and disclosed, naming Reactions in the gap (gemini seat round 1, minor, fixed).
5. **Live hold.** First choice: the DM adds 1d6 per held turn through `bench override`. Reversed after the gemini seat (round 1, blocking) showed it turns a delayed burst into a burst plus damage over time. Final: the engine models only the folded detonation; a DM who wants a held bead runs the whole spell by hand. Live hold joins the fog line.
6. **Homebrew intake.** Choice: the intake skill may fold a growing spell only when it grows a fixed number of dice at the caster's turn end, explodes only when the spell ends, can be ended at any time with no action, and one growth step adds no more than one-tenth of the base damage (a stated bright line). Anything else is refused. The Resolution says why a reviewed fold is not a "default" (claude seat round 1, blocking, fixed; gemini seat round 1 added the dominance line and "no action", blocking, fixed).
7. **Where the precedent lives.** Options: a "Folded mechanics" section in ADR 0005, a new ADR, or CHANGELOG only. Choice: ADR 0005 section with three conditions; condition (1) reworded so the batch policy need not be able to choose the play (claude seat round 2, minor, fixed). Made by: grilling subagent.
8. **Build tickets.** One regen task ticket that adds the entry, flips the absence test, adds the concentration tests and audit, writes the ADR section and the intake rule, and regenerates the spell baseline once, reporting the new row beside every other level-7 row and stopping if another row moves. The grilling subagent's "band change" stop was replaced by "any other level-7 row moved", since adding a row should not move the others (main thread).
9. **Hold claim.** "A deterministic policy would almost never hold" is labelled reasoning, not measurement; the policy has no voluntary concentration end today (claude seat round 1, minor, fixed).

## Minor problems declined

- Claude seat, round 2: add to the fog line that the empty concentration hold may move planner valuation. Declined: the build already gates that risk where it can be measured, and the fog line covers growth vocabulary.

- Claude seat, round 3: the condition (1) parenthetical "it cannot end concentration at will" could read as the spell rather than the policy. Declined: the sentence's subject is the batch policy, and wording is out of the council's scope.

## Surfaced

- Build Delayed Blast Fireball as a folded 13d6 sphere | task (regen) | blocked by nothing open
- Fog for Not yet specified: damage that grows while a spell is held, revisited when a homebrew spell's hold can't be priced by folding one growth step; a live held bead belongs with it.
