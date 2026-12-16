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

Branch t3/curve-cell-fingerprints-stale-rows-1 (from 21719b5, fork point 8f2df56), wip commit on top. Audit round 0. Tag wfm-engine-overhaul-013-1797425852. Second attempt; context hit 130k.

**Done and verified:** `baseline.rs` finished (compare uses `run_input_reasons` + `row_status`; `run_fixture` stamps fingerprint/provenance/fixture; `CurveNow::at_epoch` is pub; `curve_journal_digest(&CurveNow)` keys by row name; `Baseline::assemble`). 18 baseline unit tests pass (fixture edit stales only its rows, party edit at one level stales exactly one row, engine version bump stales nothing, epoch bump stales all and orphans the journal, committed curve stamped from current inputs and cells equal build_cells). Hidden `bench baseline stamp-curve --old-effects --adopted-from --engine-version` added in `bench/src/main.rs` and RUN on `data/baseline/curve.json` (341 fixtures, 6820 rows adopted, none exposed; jq diff ignoring new fields identical, cells identical; refusal path checked with a mutated fireball). Status is typed structs (`CurveStatus`, `PanelStatus`, `SpellStatus`, `RowCounts`), curve `rows {total, stale}`, `stale_rows`. `calibration.rs` (:40, :218, regen test ignores `provenance`) and `cli.rs:712` rewritten. verify skill docs updated (`inputs` instead of `fingerprints`). Full `cargo test --workspace --no-fail-fast` green except two PRE-EXISTING spell-table failures (`baseline_check_with_spells_compares_the_embedded_spell_table`, `committed_spell_baseline_is_current...`: engine 0.1.86 vs spell table 0.1.85 and effects file changed; ticket 008 territory, not mine). `baseline check` timing: 127 ms fast build (old binary 7b0bfff: 60 ms). Cause: `current_curve()` hashes all 6820 rows; mention in report, optional speedup.

**Left, in order:**
1. Differential evidence (step 6 old plan): old release binary is built at `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-66f0189a-c9490f6475960054/d6084199-b549-4d49-8c2b-447c36870f16/scratchpad/old/target/release/bench`. Build `nice -n 19 flock target/.heavy-job.lock cargo build --release -p bench` (or use target/fast/bench, identical rows), run `baseline generate --fights 1 --threads 4 --out <scratch>/new.json --discard-journal` with the new binary and the old one `--out old.json`; compare rows ignoring `fingerprint`, `provenance`, `fixture`, `inputs`/`fingerprints`. Also record: non-test source since 7b0bfff only batch.rs `tally_casts`, spell_*/baseline/journal plumbing, row_fingerprint.rs; engine.rs, tactics.rs, effect.rs, data/fixtures, data/party byte-identical (verify with `git diff 7b0bfff HEAD --stat -- <paths>`).
2. deslop vs 8f2df56, run unit tests again, council audit (<=5 rounds, diff vs 8f2df56), decision report to `assets/013-curve-cells-carry-fingerprints-report.md`, Timing close, resolution in this ticket (delete this section), commit (no co-author trailer), push no force, no PR.

**Surfaced candidates:** ticket 016 must move file-level stale reasons (epoch, policy, per-level party hashes in `inputs`) per row for mixed-epoch rows. `baseline check` doubled to ~127 ms (maybe memoize or only hash rows asked).

**Read first:** `bench-core/src/baseline.rs` (tests from `fn run_fingerprints`), `bench/src/main.rs` (`CurveStatus`, `stamp_curve`), `git diff 8f2df56 --stat`.
