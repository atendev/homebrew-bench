---
id: 058
title: Build concentration-tied repeat saves
type: task
mode: AFK
status: open
blocked_by: [053]
claimed: true
---

## Question

Build the `concentration` flag on `until_save` decided in [Durations that end on concentration loss or a repeat save](055-durations-that-end-on-concentration-loss-or-a-repeat-save.md).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The decisions and build notes are in the Resolution of [Durations that end on concentration loss or a repeat save](055-durations-that-end-on-concentration-loss-or-a-repeat-save.md). Follow them.
- Regenerate baselines with `--threads 4` or lower and diff every cell.
- Decision report of the source ticket: [../assets/055-durations-end-on-concentration-or-repeat-save-report.md](../assets/055-durations-end-on-concentration-or-repeat-save-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/concentration-repeat-saves-auto-1` (based on `t3/concentration-repeat-saves-auto` a464377, itself on `wayfinder/spell-testing-master`). Tag `wfm-spell-testing-058-1796805033`. Audit rounds used: 0. Next audit is round 1. No co-author line in commits (global rule). Limit reset: 2026-12-09T09:20:00Z.

**Done (wip commits):**
- Code and tests from the first handoff: `Duration::UntilSave.concentration`, `held_by_concentration()`, load refusal in spell.rs, 15 tests (`engine/tests/concentration_repeat_saves.rs` and others).
- Engine bumped to 0.1.64 (`Cargo.toml`, `Cargo.lock`). CHANGELOG entry added above the 0.1.63 line.
- Docs done: CONTEXT.md "Repeat save", ADR 0005 bullet, spell-intake.md bullet.
- Baselines: `curve.json` and `spell-panel.json` regenerated with `--threads 4`; only `engine_version` moved (2 one-line diffs). Panel needed no rebuild.

**Left, in order:**
1. `nice -n 19 cargo build --release`, then `nice -n 19 ./target/release/bench baseline generate --spells --threads 4` (about 10 min, run in background and wait). `git diff data/baseline/spell-lift.json`: expect only `engine_version`; name any cell that moves.
2. `nice -n 19 cargo test 2>&1 | tail -15` in full.
3. Council audit rounds 1 to 5 (`council-audit` skill; judge round 1 against the ticket Done-when and the 055 Resolution build notes). Then write the report to `.plan/maps/spell-testing/assets/058-build-concentration-tied-repeat-saves-report.md` (no unslop).
4. Timing close, record the resolution in this ticket (delete this section), commit, push, open a PR against `wayfinder/spell-testing-master` with gh, link it, return DONE with the Decisions line and Surfaced list.

**Open audit problems:** none yet.

**Read first:** `bench-core/src/effect.rs` (`Duration`, line 290 to 325), `bench-core/src/engine/tests/concentration_repeat_saves.rs`, the 055 ticket Resolution.
