---
id: 082
title: Journal and fingerprint review cleanup
type: task
mode: AFK
status: open
blocked_by: [013]
claimed: true
---

## Question

The thermo-nuclear review of batch 2 (tickets 009, 012, 024) found four things worth fixing in the checkpoint journal and its callers. None moves a fight outcome. Fix them once [Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md) has wired `row_fingerprint.rs` in, so the digests are not edited twice.

## Done when

- [x] A journal written by one engine is never resumed by another. A test writes a journal, changes `RULES_EPOCH` and shows the resume discards or refuses it. If ticket 013 already replaced the three `journal_digest` blocks with row fingerprints, this item is a test only.
- [x] A disk error in `Journal::open` or `Journal::record` reports an internal error, not `invalid_argument`. `BatchError` gets an `Io(String)` variant mapped to `Internal` in `batch_error`. `finish_journal` and `write_reference` use the same mapping instead of hand-rolled `Internal` errors.
- [x] The three CLI arms in `bench/src/main.rs` that open a journal, generate, write the reference and finish the journal share one helper, and the helper writes the table before it deletes the journal.
- [x] `generate` takes the `journal: Option<&Journal>` parameter, and the three `generate` wrappers, the three `generate_journaled` functions and the `None` fallback in `run_journaled` are gone.
- [x] Equality: `bench baseline generate` for each table at `--fights 1 --threads 4` gives byte-identical rows before and after.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: the thermo-nuclear review of batch 2 (findings 1 to 4), run once at the batch 2 gate. Findings 5 to 9 (the `Parts` defaults in `row_fingerprint.rs`, small points in `journal.rs`, `clean-target.sh` branches, timing numbers in `Cargo.toml` comments) are not part of this ticket. Fix them in passing only if the edit touches the same lines.
- Files: `bench-core/src/journal.rs`, `bench-core/src/baseline.rs` (`journal_digest` near `:518`), `bench-core/src/spell_panel.rs` (near `:304`), `bench-core/src/spell_baseline.rs` (near `:110`), `bench/src/main.rs` (the three journal arms and `finish_journal`). Line numbers are from commit `b75a46f` and drift as tickets land; find the functions with `grep -n`.
- After [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md): each table now has `generate_journaled(spec, &Regen, progress, journal) -> Generated<T>` beside a `generate()` wrapper that runs full. Apply the fourth item to that shape. `Regen`, `Mode`, `Selector` and `Fate` live in `bench-core/src/regen.rs`.
- Overlap: do not share a batch with a ticket that edits `baseline.rs`, `spell_panel.rs`, `spell_baseline.rs` or `main.rs`. Tickets 014, 016 and 017 do.
- Baseline: moves no numbers. No regen.

## Resolution

Done. `BatchError::Io` maps to `Internal`; journal disk errors, `finish_journal` and `write_reference` use it. The panel journal digest lacked `RULES_EPOCH` and now has it, with a test; the curve and spell baseline digests already carried it. `generate` in each table module is the old `generate_journaled` (spec, regen, progress, `Option<&Journal>`); the three wrappers are gone and `run_journaled` has no `None` early return. The three arms in `bench/src/generate.rs` share `journaled`, which writes the table before it deletes the journal. `bench-core/src/batch.rs` got only the `Io` variant and its `Display` arm (own commit).

Equality at `--fights 1 --threads 4 --full`: curve, panel and spell lift tables are byte-identical before and after (`cmp`). Moves no numbers; no regen.

Audit: single-seat council (claude), approved at round 1, score 8, four minor problems declined. Report: [decision report](../assets/082-journal-and-fingerprint-review-cleanup-report.md).

Decisions: The panel digest now includes the rules epoch. `BatchError::Io` is the one disk-error variant, mapped to `Internal`. `generate` takes `regen` and `Option<&Journal>`, with no wrappers.

Timing: wall 17m, active 16m, user 0s, wait 25s, blocked 0s | implement 16m, audit 39s (1 round) | tools 42 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 116k | cost $1.24 sonnet-5-5 + $0.01 haiku-5-5
