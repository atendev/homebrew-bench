---
id: 080
title: Cover the untested branches
type: task
mode: AFK
status: open
blocked_by: [072]
claimed: true
---

## Question

Both audits list code that no test runs. The tickets that rewrote the regen path covered their own. Cover what is left.

## Done when

- [ ] Each item below has a test that fails when the behavior breaks, or the report says the code is gone and where it went.
- [ ] Each of these modules has at least one test of its main path: `override_path`, `config`, `paths`, `error`, and whatever replaced `reaction`.
- [ ] No new test runs more than a few fights. The full `cargo test` time is recorded and is not more than 2 s slower.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "missing" lists and the "not tested at all" line of both audits.
- Items (lines at 1177f6e):
  - Fixtures with no CR are left out of the curve and the panel (`baseline.rs:402`, `spell_panel.rs:306`).
  - Parse errors in embedded or disk reference data.
  - The order in which the parallel runner reports errors (`run_parallel`, `baseline.rs:442-485`).
  - The `embedded: false` branches.
  - A fixture's content hash changes when its content changes.
  - CLI arms in `main` that no CLI test reaches. List them first with the help catalog (`bench help --json`).
- Already covered elsewhere: generator passing paths (ticket 017), resume (009), the missing-panel error (010), fingerprint invariants (012 to 014), the walker's zone behavior (057).
- Baseline: none.

## Resolution


## Handoff

Branch `t3/cover-untested-branches-auto-mode`. Council round 0 done (no audit yet). Tag `wfm-engine-overhaul-080-1797993239`.

Done (committed as wip, all pass with `cargo test -p bench-core`):
- Unit tests appended to `override_path.rs`, `config.rs`, `error.rs`; new `bench-core/tests/paths.rs` (sets BENCH_HOME once).
- `baseline.rs` tests: unrated fixtures left out of curve (generate, fingerprints, stale row), fixture/set hash changes, `run_parallel` order and first-error. `spell_panel.rs`: unrated fixture left out of panel (no fights).
- `reaction`: `bench-core/src/reaction.rs` is gone (history a2c95fc1); its role moved to `engine/reaction.rs` + `engine/decider.rs`. Existing tests: `engine/tests/shield_parry_and_windows.rs`, `cast_windows.rs`. Verify they hit the main path, then say so in the report.

Left, in order:
1. New file `bench/tests/uncovered_arms.rs` (own tiny Bench helper; do NOT edit `bench/tests/cli.rs`, ticket 116 owns it). Tests found by hand: `schema monster`, `schema spell` (status ok, `$schema` in data); `disengage goblin-warrior` after `start party/standard/standard-striker-03.json fixtures/goblin-warrior.json --seed 11` (event kind `disengage`); `zone enter nope goblin-warrior` -> `not_found`; `baseline stamp-curve --old-effects /x --curve /x --adopted-from a --engine-version 1` -> `internal`; `baseline stamp-spells --because x --panel --panel-file /x` -> `invalid_argument`.
2. `embedded: false` + parse errors: fake checkout in a temp cwd, `data/{fixtures,spells,party}` symlinked to repo data, empty `data/baseline/`; `bench baseline status` -> curve and spell_panel `embedded:false`, reasons "no baseline was embedded at build time". Then corrupt `data/baseline/curve.json`/`spell-panel.json` (write `{`) -> error "embedded baseline is invalid" / "embedded spell panel is invalid"; corrupt a copied party member -> error; corrupt a fixture (copy fixtures dir) -> check whether it errors or panics (`current_curve` uses `expect`); a panic is Surfaced.
3. Unit test in `embedded.rs`: `load_disk` on an empty temp dir is `None`; with `fixtures/a.json` only, baseline/panel/lift are `None`.
4. Mutation-check a few new tests, run `deslop`, full `cargo test --workspace -q` under flock. Baseline was 18 s wall (lib 8.29 s); record new time (limit +2 s). Run `scripts/slow-tests.sh`.
5. Council audit (claude, gemini), decision report to `.plan/maps/engine-overhaul/assets/080-cover-the-untested-branches-report.md`, Timing close, resolution, push.
