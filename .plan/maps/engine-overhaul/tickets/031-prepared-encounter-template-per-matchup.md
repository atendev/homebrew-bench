---
id: 031
title: Prepared encounter template per matchup
type: task
mode: AFK
status: open
blocked_by: [030]
claimed: false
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

