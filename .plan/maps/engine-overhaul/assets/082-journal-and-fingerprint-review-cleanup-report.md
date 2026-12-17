# Decision report: Journal and fingerprint review cleanup (082)

Build ticket, child of wayfinder-master, one thread. Single-seat council (claude haiku; gemini and gpt out of quota). Approved at round 1, score 8.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| D1 | Item 1: do the digests carry the rules epoch? | test only; fix then test | The curve digest (row fingerprints) and the spell baseline digest (`Rows`, whose `Recipe` carries `RULES_EPOCH`) already did. The panel digest hashed `fingerprints_for` (crate version, no epoch), so a `RULES_EPOCH` bump kept its journal. Added `RULES_EPOCH` to it via `journal_digest_at` and a test that an epoch bump orphans the journal. | implementer |
| D2 | Where the `Io` variant goes | edit `batch.rs`; own error type in `journal.rs` | `BatchError::Io(String)` in `batch.rs` (variant and `Display` arm only, own commit 4176df0), mapped to `Internal` in `batch_error`. Master approved the edit. | master |
| D3 | Which errors become `Io` | journal only; journal and `write_reference` | `journal::io_error` returns `Io`; `finish_journal` and `write_reference` go through `batch_error` instead of hand-rolled `Internal`. Test: `Journal::open` under a file parent gives `Io`. | implementer |
| D4 | Item 3 helper | shared fn; macro | `journaled(out, what, digest, discard, generate)` in `bench/src/generate.rs`: open, generate, print summary, write the table, finish the journal. It returns the table, `committed` and `journal` JSON. | implementer |
| D5 | Item 4 shape | keep wrappers; rename | `generate_journaled` renamed `generate` (spec, regen, progress, `Option<&Journal>`); the three wrappers are deleted; `run_journaled` keeps `Option<&Journal>` but has no early-return fallback. Callers (tests, `calibration.rs`) pass `&Regen::full()` and `None`. | implementer |

## Evidence

- `cargo test -p bench-core --lib` filtered to journal, epoch, generate, regen, spell and baseline: 51 pass. `cargo test -p bench`: all pass.
- Equality at `--fights 1 --threads 4 --full`, base binary vs new binary, `cmp` on `baseline generate` (curve), `baseline panel` and `baseline generate --spells`: all three byte-identical. No committed row in `data/baseline/` changed.

## Audit

Round 1, claude 8, APPROVE. Four minor problems declined:
1. No test for the spell baseline digest on an epoch bump: `rows()` hardcodes `RULES_EPOCH`, and `row_fingerprint` tests already show the epoch changes every fingerprint. Not worth a seam.
2. `run_journaled` still takes an `Option`: the ticket keeps `Option<&Journal>` on `generate`, so the option must reach it.
3. The new panel test cleans up only on success: same pattern as the curve epoch test.
4. Evidence not in the diff: it is in this report.
