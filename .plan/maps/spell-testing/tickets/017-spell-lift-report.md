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

Branch `t3/spell-lift-report-auto-mode` (base `wayfinder/spell-testing-master`); SHA `9f22f76` (wip), plus this note's commit. Not pushed.

Commit rule: no Co-Authored-By line (user's CLAUDE.md). `9f22f76` has one by mistake; it was not amended because rewriting history needs permission. It is unpushed.

Done: `spell_report.rs` (placement types, `relation`, `place`, `SCOPE`, `BaselineUse`, `baseline_use`, 5 unit tests). Wired into `spell_lift::run` (placement, scope, homebrew_spells, findings, spell_baseline, warnings), `batch.rs` helpers, `main.rs` passes the embedded table. `cargo build` passes; tests not yet run.

Left, in order:
1. `nice -n 19 cargo test`; check the `shape` unused warning at spell_lift.rs:329 is not new.
2. TDD: `spell_report::render_text(&LiftReport)`: scope sentence, interval sentence, warnings, homebrew entries and fingerprints, assumptions, clause findings, per row lift/single/group/casualty/control, per-cast diagnostic labelled ungraded, never cast / not measured with reason, percentile or thin data, neighbours, "reads like" with its party level and cross-panel caveat, samples. No pass/fail words. CLI writes `report.txt`, adds `text` and `text_path` to stdout.
3. Tests: run-level stale warning, homebrew fields, CLI (bench/tests/cli.rs).
4. ADR 0020 "report, as built" bullet; CONTEXT.md term for placement/level with; CHANGELOG; bump 0.1.48; rebuild and regenerate curve, panel, rebuild, spells table (`--threads 4`); `bench baseline status --spells`; diff should be engine_version only.
5. code-review skill, council audit (round 1 next), report, timing close, resolution, push, PR to master branch.

Council: no rounds yet (last round 0).

Read first: assets/017-spell-lift-report-report.md (decisions), spell_report.rs, spell_lift.rs `run`, main.rs `run_lift`. Ticket 018 owns skill docs.
