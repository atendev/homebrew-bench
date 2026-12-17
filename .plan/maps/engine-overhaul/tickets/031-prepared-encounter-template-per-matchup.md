---
id: 031
title: Prepared encounter template per matchup
type: task
mode: AFK
status: closed
blocked_by: [030]
claimed: true
---

## Question

After ticket 007 a batch fight still builds its encounter from scratch, 100 times per cell. Build the state once per matchup (monster, copies, party level, party variant), clone it per fight, and re-roll only the RNG stream and initiative per seed. A clone costs about 40 to 80 microseconds; a build cost about a millisecond before ticket 007.

## Done when

- [ ] Equality pass on all three tables.
- [ ] A sample fight replays to a byte-identical log, for one monster batch and one `--test-spell` row.
- [ ] The three 1-fight passes are timed before and after, and recorded in `assets/timings.md`.
- [ ] The template is built without drawing from the RNG. A test or an assertion proves it.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A4 (the medium step).
- Files: `batch.rs:832-918` (`fight`), `encounter::build` from ticket 007, `spell_lift.rs:354-399` (`batch_spec`, `member_fights`).
- Risk: RNG draw order (ADR 0007). Every per-fight draw must happen in the same order as today. The equality pass is the proof.
- Most curve cells are 1 or 2 round wins, so setup is most of their cost. That is where this pays.
- Baseline: moves no numbers. No regen.

## Resolution

Closed. `encounter::prepare` builds the pre-initiative encounter once per party level and `Template::start` clones it, sets the fight id and `RngState::new(seed)`, then rolls initiative as before. The template draws no RNG; a unit test proves it. Equality on curve, panel and spell-lift: byte-identical. Sample ogre logs, a replay and a `--test-spell` run: byte-identical. 1-fight passes unchanged (curve 5.8 s, panel 48 to 50 s, spells 17.2 s); 1000 fights per level: 2.04 s to 1.70 s. Both clone sites in [087](087-remove-the-per-fight-block-clones.md) leave the per-fight path. See [report](../assets/031-prepared-encounter-template-per-matchup-report.md).

Timing: wall 18m, active 18m, user 0s, wait 0s, blocked 0s | implement 1m, audit 16m (1 round) | tools 34 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 102k | cost $1.09 sonnet-5-5 + $0.01 haiku-5-5
