---
id: 063
title: Fold spell_baseline into the lift generator and collapse the digest wrappers
type: task
mode: AFK
status: closed
blocked_by: [051, 055]
---

## Question

Two modules add a layer without adding anything. Deleting them moves no complexity, and one of them causes an import cycle. Fold them.

## Done when

- [ ] `spell_baseline.rs` is gone or holds only data types. Its `generate` is part of the lift generator, and `spell_lift` and the spell table no longer import each other in a cycle.
- [ ] One function builds a digest. The two wrapper layers over `build` (`digest.rs:56-66` and `live::digest_of`, `live.rs:581`) are one.
- [ ] `bench baseline status --spells` and `bench batch --test-spell sleep --fights 2` print identical output before and after. The spells equality pass is identical.
- [ ] Tests pass. Tests that moved with the code keep their names.

## Notes

- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A12 (spell_baseline and digest), blocker 5 in A8's list.
- At the audit `spell_baseline.rs` had no private functions, and `generate` (103-151) was a loop over `spell_lift::run`. After tickets 014 and 016 most of it already went through the shared generator. Finish the job.
- The other A12 items have their own tickets: `reaction.rs` is ticket 064 and the export wrappers are ticket 066.
- Baseline: moves no numbers. No regen.

## Resolution

Done. `spell_baseline.rs` is gone. `spell_lift` is now a directory module: `spell_lift/row.rs` holds the row data types, `spell_lift/table.rs` the committed table and its freshness checks, `spell_lift/generate.rs` the generator (`GenerateSpec`, `plan`, `generate`; the generate tests keep their names). The table imports nothing from the `spell_lift` root. `digest::digest(state, public)` is the one digest builder; `public_digest` and `live::digest_of` are gone. Spells equality pass (`--fights 1 --threads 4`) is byte-identical, `baseline status --spells` and `batch --test-spell sleep --fights 2` print identical output, 1,153 tests pass. `bench/src` took import-line fixes only (aliases in `main.rs` and `verify.rs`, four use sites in `generate.rs`). A longer loop remains through `spell_report` (`Row.placement` names `spell_report::Placement`, and `spell_report` reads the table). Report: [assets/063-fold-spell-baseline-and-collapse-the-digest-wrappers-report.md](../assets/063-fold-spell-baseline-and-collapse-the-digest-wrappers-report.md).

Timing: wall 13m, active 13m, user 0s, wait 0s, blocked 0s | implement 6m, audit 7m (1 round) | tools 45 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 143k | cost $1.71 sonnet-5-5 + $0.01 haiku-5-5
