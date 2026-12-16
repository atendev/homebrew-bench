---
id: 013
title: Curve cells carry fingerprints and status names stale rows
type: task
mode: AFK
status: open
blocked_by: [009, 012]
claimed: true
---

## Question

Put the row fingerprint on every committed curve cell, replace the whole-file stale check with a per-row one, and make `bench baseline status` say exactly which rows are stale. Stamp the committed curve without re-running it.

## Done when

- [ ] `data/baseline/curve.json` carries a fingerprint per cell, in the shape ADR 0033 fixes. Its result fields are unchanged: a `jq` diff that ignores the fingerprint fields is empty.
- [ ] `bench baseline status` reports, per table, the count of stale rows and names them, through a typed status report. The existing `current` fields still answer, so the verification skill's doctor keeps working.
- [ ] A test builds a small table, changes one row's input, and sees exactly that row reported stale. Another shows a version bump stales nothing.
- [ ] The pooled CR cells are rebuilt from rows at assembly and equal `build_cells(fixtures)`.
- [ ] `calibration.rs:40`, `:218` and `cli.rs:712` are rewritten onto the per-row check with the same meaning. They still pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: A1 (parts c and d), Q1, Q14 (the 45-line nested `json!` status becomes a typed report), the fragile-tests lists.
- Files: `baseline.rs:33-42, 155-164, 199-225` (`stale_reasons`), `:517-558` (`build_cells`), `bench/src/main.rs:1172-1298` (status), `bench-core/tests/calibration.rs:40, 218`, `bench/tests/cli.rs:712`.
- Backfill rule (ADR 0033, point 5): the curve's whole-file stamp is current on `main`, so every cell is stamped from current inputs with no simulation. Do it with a dev-only command, not by hand.
- The journal from ticket 009 now records the row fingerprint as its digest.
- A batch report still says when it was computed against stale data (ADR 0011), by the rule ADR 0033 sets.
- Check that `scripts/curve-tiers.py` and the other readers of `data/baseline/` still parse the file.
- Keep `bench batch` start-up cheap: `baseline check` took 58 ms at the audit. Record the new time.
- Baseline: the file gains fingerprints. No number moves. No regen.

## Scope change from ADR 0033 (ticket 001)

"Stamp the committed curve without re-running it" becomes adoption on differential evidence against the curve's last generation commit (7b0bfff, from git history). Rows exposed to a rule or data change since then are regenerated. Rows record provenance. Add a version-bump test that stales nothing. The monster batch report counts stale rows among those it reads.

## Resolution


## Handoff

Branch t3/curve-cell-fingerprints-stale-rows, wip commit on top of 8f2df56. Audit round 0 (no council yet). Tag wfm-engine-overhaul-013-1797425852. Nothing compiles yet: `baseline.rs` is half edited, no cargo run so far.

**Done in `bench-core/src/baseline.rs` (uncompiled):** `Provenance` (generated/adopted), `CurveInputs` (rules_epoch, policy id/version/hash, party hash, per-level party hashes, engine_version, adopted_from), `FixtureCell` gains `fingerprint` + `provenance`, `FixtureRow` gains `fixture` (hash_json of block), `Baseline.fingerprints` becomes `Baseline.inputs: CurveInputs`. New `Baseline::run_input_reasons` (party/policy of a run vs curve, keeps "party differs" text), `Baseline::row_status(&CurveNow, levels)` -> `RowStatus{total, stale:Vec<StaleRow{key,row,reasons}>}`, `RowStatus::summary`, `CurveNow` (wraps `Rows` with panel_levels empty), `current_curve()` (OnceLock over embedded fixtures/party/spells, default knobs), `embedded_spells()`. The old `Baseline::stale_reasons` method is removed; the free `stale_reasons` fn stays (panel/spell use it). Do NOT edit batch.rs, spell_*.rs, live.rs, encounter.rs.

**Left, in order:**
1. Finish baseline.rs: `compare` = `run_input_reasons` + `row_status(current_curve(), Some(levels of run.cells)).summary("this report reads")`; `basis_line` uses `baseline.inputs.policy_id/version`; `run_fixture(spec, now:&CurveNow, block)` sets cell fingerprint via `now.fingerprint(id, level)`, provenance Generated, row.fixture; `generate_journaled` builds `CurveNow::new(&spec.fixtures, spec.party, &embedded_spells(), &PolicyConstants::default(), base_seed, fights, max_rounds)`, sets `inputs: now.inputs().clone()`; `journal_digest` = hash of ("curve", `now.fingerprints()`) (includes RULES_EPOCH, drops crate version) with a helper taking a CurveNow so a test can use epoch+1; add `Baseline::assemble` (cells via build_cells). Fix tests in baseline.rs (row(), curve(), stale_reasons test -> row_status tests). Check `Rows` is Sync and `Rows::new` works with empty panel.
2. Tests (tdd): one row's input edit stales exactly that row (use `CurveNow::new` with an edited fixture, compare `row_status`); version bump stales nothing (crate version is not in Recipe; also assert `ENGINE_VERSION` change cannot matter); journal written under RULES_EPOCH 1 is not reused under 2 (`Journal::open` with the two digests, as in journal.rs test `a_row_journaled_under_other_inputs_is_not_reused`); committed cells equal `build_cells(fixtures)`; every committed fingerprint equals `current_curve().fingerprints()`.
3. Dev-only hidden command in `bench/src/main.rs` under `baseline`, e.g. `stamp-curve --old-effects <path> [--curve data/baseline/curve.json]`: read the legacy file as serde Value, add `fingerprint`, `provenance:"adopted"`, row `fixture`, replace `fingerprints` by `inputs` (engine_version "0.1.85", adopted_from "7b0bfff", rules_epoch 1), refuse and list rows whose fingerprint under the old effects file (`/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-66f0189a-c9490f6475960054/d6084199-b549-4d49-8c2b-447c36870f16/scratchpad/old-effects.json`, from `git show 7b0bfff:data/spells/effects.json`) differs from the current one (exposed rows must be regenerated, none expected: only holy-aura changed, `bearer: self`, no fixture or party casts it), rebuild cells with build_cells, write with `write_reference`. Then run it on `data/baseline/curve.json`. Verify: `jq` diff ignoring `fingerprint`, `provenance`, `fixture`, `inputs`/`fingerprints` is empty; `cells` identical.
4. `bench/src/main.rs` status (~1200-1260, `spell_baseline_status` ~1337): replace the nested `json!` with typed `Serialize` structs, keeping every existing key (`embedded`, `current`, `reasons`, `fights_per_cell`, `fixtures`, `excluded`, `cells`, `committed`, `computed_now`, `spell_panel`, `spell_baseline`; spell `committed == computed_now` test). Curve: add `rows: {total, stale: n}` and `stale_rows` (names + reasons); `current` = no stale rows; `reasons` empty when current, else summary lines. Panel and spell tables keep whole-file status (ticket 014). Generate output: `inputs` instead of `fingerprints`.
5. Rewrite `calibration.rs:40`, `:218` (still expects "party differs" and empty `comparison.stale` for ogre level 2) and `cli.rs:712` onto the per-row check. Check `scripts/curve-tiers.py`, `scripts/fixture-gaps.py`, `scripts/area-count-sweep.py` and the skill docs (`.agents/skills/*/baselines.md`, SKILL.md) still match (grep `fingerprints`).
6. Evidence: differential run. Old 7b0bfff release binary is building in `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-66f0189a-c9490f6475960054/d6084199-b549-4d49-8c2b-447c36870f16/scratchpad/old` (log `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-66f0189a-c9490f6475960054/d6084199-b549-4d49-8c2b-447c36870f16/scratchpad/old-build.log`, `nice flock target/.heavy-job.lock`). When both release binaries exist, run `baseline generate --fights 1 --threads 4 --out <scratch>` with each and compare rows ignoring the new fields (about 19 s each). Also record: non-test source changed since 7b0bfff is only batch.rs `tally_casts` (report accounting), spell_*/baseline/journal (journal plumbing), row_fingerprint.rs; engine.rs, tactics.rs, effect.rs, data/fixtures and data/party are byte-identical. Time `bench baseline check` (was 58 ms) and record it.
7. deslop against 8f2df56, council audit (<=5 rounds, brief diff vs 8f2df56), decision report to `assets/013-curve-cells-carry-fingerprints-report.md`, close timing, resolution here, commit, push (no force, no PR).

**Surfaced candidate:** stale reasons rely on file-level inputs (rules epoch, policy, per-level party hashes), so ticket 016 (incremental generation, rows at mixed epochs) must move them per row or store row parts.

**Read first:** `bench-core/src/baseline.rs`, `bench-core/src/row_fingerprint.rs` (Recipe, Parts, Rows::keys/parts/fingerprint, KNOBS), `docs/adr/0033-*.md`, `bench/src/main.rs:1171-1345`.
