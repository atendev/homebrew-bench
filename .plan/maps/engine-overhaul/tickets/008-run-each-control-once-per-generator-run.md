---
id: 008
title: Run each control once per generator run
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

A lift row's control run depends on party level, control spell level, panel member, shape, seed and fight count. It never depends on the tested spell. Yet the generator re-runs it for every spell: the 390 rows that fight use only 13 distinct controls, so 226,200 of 468,000 spell-table fights are exact repeats (about 53 of 111 CPU-min). Compute each control once per run and share it.

## Done when

- [ ] Equality: `bench baseline generate --spells --fights 1 --threads 4 --out <scratch>` gives byte-identical rows before and after. `bench batch --test-spell bane --fights 2` gives identical output before and after.
- [ ] A unit test shows that a lift row computed with a shared control equals the same row computed with its own control.
- [ ] The spells pass at 1 fight on 1 thread is timed before and after (67.7 s at the audit). Expected: about 45% less. The numbers go in `assets/timings.md`.
- [ ] The `unused variable: shape` warning is gone.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A3, Q3 (first half), Q15 (`shape`), missing test (h) in the architecture audit.
- Files:
  - `spell_lift.rs:354-399` (`batch_spec`, `member_fights`). `batch_spec`'s `shape` argument at `:355` is unused; shape lives in `member.copies`. Drop it so the control key is honest.
  - `spell_lift.rs:567-602`: each job runs `member_fights(..., false)` for the control and `member_fights(..., true)` for the spell.
  - `spell_lift.rs:612-627`: a logged `replay_fight` per measured row, for a sample whose log the table generator throws away (`spell_baseline.rs:137` keeps rows only). Skip it when the caller keeps rows only.
  - `spell_lift.rs:916-925`: the test that already proves the control does not depend on the spell.
  - `spell_baseline.rs:117-141`: calls `spell_lift::run` once per spell.
- Change: a first pass computes the controls, keyed by (party level, control spell level, member id, shape, seed, fights, max rounds). `spell_lift::run` takes control records through its interface and runs only the spell side when it has them. A single `--test-spell` run computes each of its own controls once.
- The paired seeds of ADR 0007 and ADR 0020 are unchanged. Only the computation is shared.
- Storing controls in the committed data is a separate decision: [Stored control outcomes for spell tests](020-stored-control-outcomes-for-spell-tests.md).
- Baseline: moves no numbers. No regen.

## Resolution

Each control is computed once per generator run. `spell_lift::ControlCache` is a lazy, thread-safe cache keyed by (party level, control spell level, member id, shape, seed, fights, max rounds). `spell_lift::run_shared(spec, cache, keep_logs, progress)` takes it; `run` keeps its signature with a fresh cache, so a single `--test-spell` run computes each of its own controls once. The spell generator shares one cache across all spells and passes `keep_logs = false`, skipping the sample-fight replays it discarded. `batch_spec` and `member_fights` lost the unused `shape` argument, so the warning is gone. Rows are byte-identical (`generate --spells --fights 1 --threads 1`, and `--test-spell bane --fights 2`). User CPU for the spells pass fell 71.7 s to 43.3 s (-40%); see `assets/timings.md`. Decision report: `assets/008-run-each-control-once-per-generator-run-report.md`.

Timing: wall 21m, active 21m, user 0s, wait 0s, blocked 0s | implement 12m, audit 8m (1 round) | tools 34 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 108k | cost $1.03 sonnet-5-5 + $0.01 haiku-5-5
