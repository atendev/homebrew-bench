---
id: 058
title: Per-feature rules epochs
type: task
mode: AFK
status: open
blocked_by: [001, 018, 057]
claimed: true
---

## Question

Optional. Only if ADR 0033 chose a per-feature table, or chose to add one later and the user now asks for it. Otherwise close this ticket as out of scope with a line in the map.

With one rules epoch, a behavior change in one feature re-runs every row. Give each engine feature its own epoch, and have a row read only the epochs of the features its inputs use.

## Done when

- [ ] A `RULES` table in code lists the features, for example `core`, `zones`, `summons`, `repeat_saves`, `reactions`, `counterspell`. `core` is in every row.
- [ ] The features a row uses come from walking its inputs' effect trees with `Effect::children()`, so the list cannot drift from the vocabulary.
- [ ] A test bumps one feature and sees exactly the rows whose inputs use it go stale. Bumping `core` stales everything.
- [ ] The committed tables are re-stamped with no simulation, no result field changes, and a canary sample passes on each table.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: Q1 (the `RULES` table and "features used"). Conflict C1 in [merge notes](../assets/merge-notes.md).
- The risk the audit itself names: a person choosing which feature a change touches is a person computing a dependency fingerprint by hand. The canary is the guard, so the ADR must say when it runs.
- Policy changes are not covered by this table. The policy version stays one number unless ADR 0033 says otherwise.
- Baseline: fingerprints are re-stamped. No number moves. No regen.

## Scope change from ADR 0033 (ticket 001)

Stays optional. It is taken up only on phase 1's measurements, and it also covers splitting the policy version by feature.

## Go-ahead (2026-12-23)

The user asked for this ticket, which meets the ADR 0033 condition. The re-stamp of the committed tables is done by code, with no simulation and no hand edits.

## Resolution


## Handoff

Branch `t3/per-feature-rules-epochs-auto-mode`, the `wip:` commit that adds this section.

Done: built (`row_fingerprint/features.rs`, tests, ADR 0036, AGENTS, CONTEXT, verify skill), deslop pass. Epoch 0 is left out of fingerprints, so no re-stamp: release `baseline check --spells` 0 stale (6820, 532), `verify --sample 15` 45 rows pass. `cargo test` 1283 pass, ignored row_fingerprint tier 2 pass.

Left:
1. `scripts/slow-tests.sh` (stopped before it finished).
2. Audit. Round 1 is used. Claude seat (haiku): DISAPPROVE 6. Gemini seat: cancelled, no verdict. Seats: claude, gemini (gpt had no quota).
3. Report `assets/058-per-feature-rules-epochs-report.md`, Timing close, resolution, commit, push, PR against `wayfinder/engine-overhaul-master`.

Round 1 problems (all claude, all blocking), with draft rebuttals:
- Summon templates walked only at `Inputs::LOW`. `calc` replaces integers only (`summon.rs` `resolve`), so it cannot change which effects or durations exist.
- `"reactions":[` marker could match an empty list. `StatBlock.reactions` is skipped when empty.
- Canary never ran after a bump. No epoch was bumped here; the Done-when asks for a sample on the committed tables, which ran (15 per table).

Decision for the report: no separate policy split. A policy change confined to a feature raises that feature's epoch (ADR 0036).

Read first: `bench-core/src/row_fingerprint/features.rs`, `docs/adr/0036-per-feature-rules-epochs.md`. The diff is `git diff wayfinder/engine-overhaul-master`. Never redirect output to a path under `.plan/..` (it overwrites `.git`).
