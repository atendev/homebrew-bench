# Decision report: Checkpoint journal and atomic writes (009)

Build ticket, run as a child of wayfinder-master. Two threads (one handoff). A two-seat council audited it over two rounds (claude and gemini; gpt skipped by auto mode: Copilot credits 18, at or below 20). Gates: the runner's council audit and the master's commit-every-time rule. No user commit question.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| D1 | Where journal and atomic-write code lives | inline in each CLI path; one `bench-core` module | New `bench-core/src/journal.rs` with `Journal` (open, take, record, finish) and `write_atomic` (temp file, fsync, rename) | implementer |
| D2 | How to journal without touching `run_parallel`'s core (ticket 012 edits nearby fingerprint code) | change `run_parallel`; wrap it | `baseline::run_journaled` wraps the unchanged `run_parallel`. Row ids are `<phase>/<label>` (`fixture`, `single`, `group`, `spell`) | implementer |
| D3 | Inputs digest | row fingerprint (ticket 013's job); whole-file fingerprints plus fights and seed | Whole-file fingerprints plus fights and seed, per the ticket. Each `GenerateSpec` has `journal_digest()` | implementer |
| D4 | Digest must also cover effects data | leave out; add `effects_hash()` | Added to the panel digest and the curve digest | council (gemini, blocking, fixed) |
| D5 | Float round-trip in journaled results | default serde_json; `float_roundtrip` feature | Turn on `float_roundtrip` in the workspace `Cargo.toml`, so a resumed run is byte-identical. Claude seat asked for evidence. Rebutted: calibration passes 9 of 10 with only the known-red spell test failing | implementer |
| D6 | Torn last line (killed mid-write) | fail; drop the line; drop the journal | Drop only the torn line. A torn line with invalid UTF-8 is read with `from_utf8_lossy`, so it no longer wipes the whole journal (test extended) | council (gemini, minor, fixed) |
| D7 | Thread default | every core; fixed 4; min(cores, 4) | `default_threads()` = min(cores, 4) for generate and panel, shown in `--help` | implementer, per ticket |
| D8 | Kill-and-resume test | always run; `#[ignore]` | `#[ignore]`, run with `cargo test --release -p bench --test cli -- a_killed --include-ignored` (56 s). The threads-default test always runs | implementer |
| D9 | Reuse assert in the kill test | loose; equality | Equality | council (claude, minor, fixed) |
| D10 | Flag to start clean | none; `--discard-journal` | `--discard-journal`, per ticket. JSON output gets `journal: {reused, ran}` | implementer |

## Audit

Round 1: claude 8 APPROVE, gemini 7 DISAPPROVE (one blocking: D4). Round 2 (changed state): claude 8 APPROVE, gemini 9 APPROVE. The gate opened at round 2.

Minor problems declined:

- Claude, round 1: `#[ignore]` on the slow test. It needs the release binary and runs the full curve three times.
- Claude, round 1: progress line prints found rows at the start and reused/ran at the end, not one combined line.
- Gemini, round 1, and claude, round 2: `open_journal` runs before the stale-panel check, so a refused spell-baseline run leaves an empty, git-ignored journal file. Harmless.
- Claude, round 2: `write_atomic` does not fsync the parent directory. A process kill is safe, which is what the ticket asks for. A power-loss guarantee is out of scope.
- Claude, round 2: the `## Handoff` section sits in the audited diff. Deleted in the resolution commit.

## Evidence

- `journal.rs` unit tests: 9 pass. Lib tests: 1013 pass. The two known-red spell baseline tests still fail, as on the base branch.
- Kill-and-resume CLI test passes in release (56 s): second run reuses the journaled rows, final file byte-identical to an uninterrupted run.
- Baseline numbers: none moved. No regen.
- Not rerun in this thread after the handoff: the test counts above come from the first thread's run of the same tree.
