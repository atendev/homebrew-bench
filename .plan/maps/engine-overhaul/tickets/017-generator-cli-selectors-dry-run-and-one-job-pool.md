---
id: 017
title: "Generator CLI: selectors, dry run and one job pool"
type: task
mode: AFK
status: open
blocked_by: [016]
claimed: true
---

## Question

The CLI cannot regenerate one monster, one spell or one level, and it cannot say what a run will cost before it starts. Parallelism is per spell, so one heavy spell runs on one thread (bane: about 345 s at 100 fights). Add selectors and a dry run, and put every job in one pool.

## Done when

- [ ] `--fixture <id>...`, `--spell <id>...` and `--level <n>...` limit a run. The selected rows are merged into the committed table, and the rest are untouched.
- [ ] `--dry-run` prints the rows that would run and the total fight count, and runs nothing.
- [ ] A CLI test runs `baseline generate --spells --spell sleep --fights 1 --out <tmp>` and `baseline panel --fights 1 --out <tmp>` on the passing path. Neither command has any test today.
- [ ] One pool runs row x member x shape jobs. Timed: `generate --spells --spell bane --fights 5 --threads 4` against `--threads 1` (17.8 s at the audit). Output is identical.
- [ ] The baseline arms live in their own file, one function per arm, with one progress helper (four copies today).

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench` (new flags must reach the command catalog and the skill docs).
- Sources: A6, Q2 (`--only`, `--levels`, `--dry-run`), Q11 (main.rs baseline arm), missing test (e). Conflict C5 in [merge notes](../assets/merge-notes.md).
- From [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md): the interface is in `bench-core/src/regen.rs` (`Regen {mode, selector, prior}`, `Selector::Only(ids)`). The CLI `--full` ignores `--out` (prior is `None`); `Regen::full_over` keeps rows outside the selector, for a selected `--full` run. A unit with no committed row always runs. Add the selector flags there and wire `only` from them.
- Files: `bench/src/main.rs:450-490` (`BaselineAction` has no subset flags), `:1260` (`only: vec![]` hard-coded), `:1172-1298`, `spell_baseline.rs:96-97, 111-133` (parallel over spells with `threads: 1` inside).
- Incremental is the default, so there is no `--stale-only` flag. `--full` comes from ticket 016.
- The pool is the same one [Monster batch honors --threads](021-monster-batch-honors-threads.md) will use.
- Baseline: moves no numbers. No regen.

## Scope change from ADR 0033 (ticket 001)

Unchanged. The ADR 0033 provenance and evidence rules apply to rows it writes.

## Resolution


## Handoff

Branch `t3/generator-cli-selectors-dry-run-pool`, wip commit on top of 0360320. Tag `wfm-engine-overhaul-017-1797425852` (context hit 150k). Audit round: 0 (no council yet).

Done (cargo check passes, tests not confirmed):
- `regen.rs`: `Selector::unknown`, `Plan {units, reused, fights, note}`.
- `baseline.rs`, `spell_panel.rs`, `spell_baseline.rs`: `split` helper plus `plan(spec, &regen)`; unknown selector id returns NotFound.
- `spell_lift.rs`: `run_shared` split into `LiftRun::{prepare, pair, finish, jobs, job_labels, control_keys}`. `spell_baseline::generate_journaled` now pools every spell's panel-member job in one `run_parallel`, journals a spell when its last job lands.
- `bench/src/generate.rs` (new): `Run` clap args (`--full --discard-journal --allow-debug --dry-run --fixture --spell --level`), `panel`/`spells`/`curve` fns, moved helpers and the debug-refuse test. main.rs arms call these.
- `bench/tests/cli.rs`: 4 new tests appended (a_level_selector, spells_selector, a_selector, the_curve_dry). A background `cargo test -p bench --test cli -- a_level_selector spells_selector a_selector the_curve_dry` was running: rerun it (debug; the spell test took a while).

Left, in order:
1. Run those 4 CLI tests plus `cargo test -p bench-core regen baseline spell_` (nice, flock, tail).
2. Timing: build `fast` (`vb build` or `cargo build --profile fast -p bench`), time `generate --spells --spell bane --fights 5 --threads 4` vs `--threads 1` into scratch copies (`--out` a copy of spell-lift.json, `--panel data/baseline/spell-panel.json`); diff outputs for identity. Record in resolution.
3. Docs: `.agents/skills/homebrew-bench/SKILL.md` and the command catalog list new flags (grep `--discard-journal`).
4. deslop vs `wayfinder/engine-overhaul-master`, council audit (rounds start at 1), decision report to `.plan/maps/engine-overhaul/assets/017-...-report.md`, resolution in ticket (delete this section), wf-time close, commit, push.

Files first: bench/src/generate.rs, bench-core/src/spell_baseline.rs (generate_journaled), bench-core/src/spell_lift.rs (LiftRun).

Test run after the wip commit: the_curve_dry_run and spells_selector pass. Two were fixed in the next commit but not rerun: a_level_selector (added `--full`, since a selected current level is reused in incremental mode) and a_selector (pass `--panel` so the panel read does not fail before selector validation). Rerun all 4.
