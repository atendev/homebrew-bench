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

Branch `t3/concentration-repeat-saves-auto`, based on `wayfinder/spell-testing-master` (d8e4688). Tag `wfm-spell-testing-058-1796805033`. Audit rounds used: 0. Next audit is round 1. Commit with no co-author line (global rule).

**Done (wip commit):**
- `Duration::UntilSave` gained `concentration: bool` (serde default, skipped when false) in `bench-core/src/effect.rs`, plus `Duration::held_by_concentration()` and `Effect::concentration_save_path()`.
- `held_by_concentration()` replaces the bare `Duration::Concentration` match in `end_held`, `holds_by_concentration` (engine.rs), tactics `breaks_own_concentration` modifier test and the lethargic/keep check. The opponent-condition test is unchanged. The other matches in engine.rs and tactics.rs are in tests or already cover `UntilSave`.
- Load refusal `SpellEffect::check_concentration_saves` in spell.rs, called from `parse` and `check_homebrew_list`. A stat block loads the flag with no refusal.
- Tests, all passing: `engine/tests/concentration_repeat_saves.rs` (9), 2 in spell.rs, 1 in stat_block.rs, 3 in tactics.rs.

**Left, in order:**
1. Bump the engine to 0.1.64 (`Cargo.toml`, `Cargo.lock`). Regenerate `data/baseline/curve.json`, `spell-panel.json` and `spell-lift.json` with `nice -n 19 cargo run ... bench baseline generate --threads 4` (and `--spells`). Diff every cell. Expect only `engine_version` to move. Name any cell that moves.
2. Docs: add a line to the "Repeat save" term in `CONTEXT.md`. Record the change in ADR 0005 (`docs/adr/`). Edit `.agents/skills/homebrew-bench/references/spell-intake.md` as the build notes of ticket 055 say. Add a CHANGELOG entry above the 0.1.63 line (keep both lines on a conflict).
3. Run `nice -n 19 cargo test` in full (4 test threads cap is in `.cargo/config.toml`).
4. Council audit rounds 1 to 5 (`council-audit` skill), then write the report to `.plan/maps/spell-testing/assets/058-build-concentration-tied-repeat-saves-report.md`.
5. Run the Timing close, record the resolution in this ticket (delete this section), commit, push, open a PR against `wayfinder/spell-testing-master`, link it, return DONE.

**Open audit problems:** none yet.

**Read first:** `bench-core/src/effect.rs` (`Duration`), the new test file, and the 055 ticket's build notes.
