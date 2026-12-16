---
id: 009
title: Checkpoint journal and atomic writes
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Generation keeps every row in memory and writes once, at the end, with a plain `fs::write`. A run killed at 98% loses everything, and the harness kills background jobs at 2 hours. Make each finished row durable as it completes, resume from those rows, write the final table atomically, and cap the default thread count at 4.

## Done when

- [ ] A CLI test stops a `baseline generate --fights 1 --out <tmp>` run partway and runs it again. The second run reuses the journaled rows, and the final file is byte-identical to an uninterrupted run.
- [ ] A journal row whose inputs digest does not match the current run is ignored, not reused (test).
- [ ] The final table is written to a temp file and renamed. A kill during the write leaves the old file intact.
- [ ] `bench baseline generate --help` and `bench baseline panel --help` show a `--threads` default of 4, or the core count if lower.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A2, Q2 (checkpoint and atomic write), Q14 (thread default), A6 (thread cap), missing test (c) in the architecture audit. Conflicts C3 and C4 in [merge notes](../assets/merge-notes.md).
- Files:
  - `baseline.rs:442-485` (`run_parallel`): holds every result in a `Mutex<Vec>` until the end.
  - `bench/src/main.rs:1164-1170` (`write_reference`), `:1175` (threads default to every core), `:1230-1231, 1262-1263, 1286-1287` (the three end-of-run writes).
- Change:
  - As each row finishes, append one JSON line `{row id, inputs digest, result}` to `<out>.journal.jsonl`, beside the output. Add `*.journal.jsonl` to `.gitignore`.
  - On start, read the journal and skip rows whose id and digest match. Resume is automatic. `--discard-journal` starts clean.
  - Delete the journal after the final rename succeeds.
  - The inputs digest is the run's whole-file fingerprints plus fights and seed for now. [Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md) swaps in the row fingerprint.
  - The progress line says how many rows were reused and how many ran.
- Keep assembly in id order (`baseline.rs:499-500`).
- Baseline: moves no numbers. No regen.

## Resolution


## Handoff

Branch `t3/checkpoint-journal-atomic-writes`, wip commit (see `git log -1`). Council rounds used: 1 (two seats: claude + gemini; gpt skipped, Copilot credits 18).

**Done (all four done-when items built and tested):**
- `bench-core/src/journal.rs`: `Journal` (open/take/record/finish, torn-line and digest-mismatch handling) and `write_atomic` (temp + fsync + rename); 9 unit tests pass.
- `baseline::run_journaled` wraps the unchanged `run_parallel` (ids `<phase>/<label>`). `generate_journaled` in baseline (phase `fixture`), spell_panel (`single`, `group`), spell_baseline (`spell`). Each `GenerateSpec::journal_digest()`.
- CLI (`bench/src/main.rs`): `write_reference` uses `write_atomic`, `--discard-journal`, `default_threads()` = min(cores, 4), JSON output has `journal: {reused, ran}`. `.gitignore` has `*.journal.jsonl` and `data/baseline/*.tmp-*`. `float_roundtrip` on serde_json in workspace `Cargo.toml`. Skill doc `verify-homebrew-bench/SKILL.md` updated.
- Tests: `bench/tests/cli.rs` has the threads-default test and the `#[ignore]` kill-and-resume test (passes in release, 56 s: `cargo test --release -p bench --test cli -- a_killed --include-ignored`). Lib 1013 pass. Only the two known-red spell baseline tests fail.

**Round 1 verdicts:** claude 8 APPROVE (4 minor: ignore on slow test declined, since it needs the release binary and runs the full curve three times; loose reuse assert FIXED to equality; float_roundtrip evidence rebutted, calibration passes 9/10 with only the known-red test failing; progress line prints found rows at start and reused/ran at end, declined). gemini 7 DISAPPROVE: (1) blocking, `effects_hash()` missing from panel digest: FIXED in the current uncommitted-at-audit state, also added to the curve digest. (2) minor, UTF-8 torn line wiped journal: FIXED (`from_utf8_lossy`, test extended). (3) minor, `open_journal` runs before the stale-panel check and leaves an empty journal file: declined, harmless.

**Left, in order:**
1. `git diff wayfinder/engine-overhaul-master` hunks since round 1 (spell_panel.rs digest, baseline.rs digest, journal.rs read, cli.rs assert) go to round 2 (gemini first, then claude confirm). Counting continues from round 1.
2. After APPROVE: write decision report `.plan/maps/engine-overhaul/assets/009-checkpoint-journal-and-atomic-writes-report.md`, close with `wf-time.py close` (slug engine-overhaul, ticket 009), delete this Handoff section, record Resolution in the ticket, commit, push (no force), open PR against `wayfinder/engine-overhaul-master`, link it, return DONE.
3. Run deslop was done (no edits needed). Heavy jobs: check `uptime` first (load hit 30 once).

**Read first:** `bench-core/src/journal.rs`, `bench-core/src/baseline.rs` (grep `run_journaled`), `bench/src/main.rs` (grep `journal`), scratchpad brief `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-9df3c28f-854fa43269cdda63/8ad4accf-3c64-461a-88d3-e579f213406e/scratchpad/brief1.md`.

**Surfaced:** none yet.
