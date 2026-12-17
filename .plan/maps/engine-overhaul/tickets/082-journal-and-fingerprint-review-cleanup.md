---
id: 082
title: Journal and fingerprint review cleanup
type: task
mode: AFK
status: open
blocked_by: [013]
claimed: false
---

## Question

The thermo-nuclear review of batch 2 (tickets 009, 012, 024) found four things worth fixing in the checkpoint journal and its callers. None moves a fight outcome. Fix them once [Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md) has wired `row_fingerprint.rs` in, so the digests are not edited twice.

## Done when

- [ ] A journal written by one engine is never resumed by another. A test writes a journal, changes `RULES_EPOCH` and shows the resume discards or refuses it. If ticket 013 already replaced the three `journal_digest` blocks with row fingerprints, this item is a test only.
- [ ] A disk error in `Journal::open` or `Journal::record` reports an internal error, not `invalid_argument`. `BatchError` gets an `Io(String)` variant mapped to `Internal` in `batch_error`. `finish_journal` and `write_reference` use the same mapping instead of hand-rolled `Internal` errors.
- [ ] The three CLI arms in `bench/src/main.rs` that open a journal, generate, write the reference and finish the journal share one helper, and the helper writes the table before it deletes the journal.
- [ ] `generate` takes the `journal: Option<&Journal>` parameter, and the three `generate` wrappers, the three `generate_journaled` functions and the `None` fallback in `run_journaled` are gone.
- [ ] Equality: `bench baseline generate` for each table at `--fights 1 --threads 4` gives byte-identical rows before and after.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: the thermo-nuclear review of batch 2 (findings 1 to 4), run once at the batch 2 gate. Findings 5 to 9 (the `Parts` defaults in `row_fingerprint.rs`, small points in `journal.rs`, `clean-target.sh` branches, timing numbers in `Cargo.toml` comments) are not part of this ticket. Fix them in passing only if the edit touches the same lines.
- Files: `bench-core/src/journal.rs`, `bench-core/src/baseline.rs` (`journal_digest` near `:518`), `bench-core/src/spell_panel.rs` (near `:304`), `bench-core/src/spell_baseline.rs` (near `:110`), `bench/src/main.rs` (the three journal arms and `finish_journal`). Line numbers are from commit `b75a46f` and drift as tickets land; find the functions with `grep -n`.
- After [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md): each table now has `generate_journaled(spec, &Regen, progress, journal) -> Generated<T>` beside a `generate()` wrapper that runs full. Apply the fourth item to that shape. `Regen`, `Mode`, `Selector` and `Fate` live in `bench-core/src/regen.rs`.
- Overlap: do not share a batch with a ticket that edits `baseline.rs`, `spell_panel.rs`, `spell_baseline.rs` or `main.rs`. Tickets 014, 016 and 017 do.
- Baseline: moves no numbers. No regen.

## Resolution
