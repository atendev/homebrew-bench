---
id: 017
title: Spell lift report
type: task
mode: AFK
status: open
blocked_by: [011, 016]
claimed: true
---

## Question

Build the batch report for a tested spell from [Spell value metric](001-spell-value-metric.md) ([ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md)): placement among same-level SRD spells, row by row.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Per row: the spell's percentile among same-level SRD spells by mean lift, its nearest neighbours by name, and the single-monster and group columns. Neighbours whose intervals overlap read "level with". No pass or fail.
- A row with fewer than three modeled SRD spells is thin data and gets no percentile.
- "Reads like level N" appears only when the spell falls outside its own level's SRD range.
- Damage or healing per cast is shown ungraded.
- The report says batch measures the spell as a party tool only, and that monster testing and live mode cover the other side.
- Stale spell baseline flagged. Homebrew entry fingerprints and clause resolutions shown, as from [Batch homebrew clause resolution](../../../tickets/011-batch-homebrew-clause-resolution.md).
- Both the JSON envelope and the text report.

## Resolution

<!-- Filled in at close. -->

## Handoff

Branch `t3/spell-lift-report-auto-mode-3` (base `wayfinder/spell-testing-master`), at this note's commit. Not pushed. It holds the earlier wip commits re-created without the Co-Authored-By trailer (user: "Reword the copy"). Never push `t3/spell-lift-report-auto-mode` or `-2`: both still carry the trailer. Check `git log wayfinder/spell-testing-master..HEAD` for trailers before pushing. The auto mode classifier denied `commit-tree` + `update-ref` on `-2`; the new branch with cherry-picks replaced it. Report that.

Done: placement, `spell_report::render_text`, CLI `report.txt` + `text`/`text_path`, run, staleness and CLI tests (653 passed, 1 ignored, at 0.1.47). Real fireball run read well. ADR 0020 bullet, CONTEXT.md "Placement", CHANGELOG, bump to 0.1.48. Release build done before the bump's data regen.

Left, in order:
1. `nice -n 19 cargo build --release`; `./target/release/bench baseline generate --threads 4`; rebuild; `... baseline panel --threads 4`; rebuild; `... baseline generate --spells --threads 4` (~10 min); rebuild; `baseline check --spells`. Data diffs should be engine_version and fingerprints only. The CHANGELOG already claims this; verify.
2. `nice -n 19 cargo test`. The `shape` warning at spell_lift.rs:329 predates this ticket.
3. code-review skill, council audit (round 1 next), report, timing close, resolution, push, PR to master branch.

Council: no rounds yet (last round 0). No open problems.

Read first: assets/017-spell-lift-report-report.md, spell_report.rs. Ticket 018 owns skill docs.
