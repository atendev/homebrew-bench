---
id: 083
title: Stale reasons stay in the file, per row
type: task
mode: AFK
status: open
blocked_by: [013]
claimed: false
---

## Question

[Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md) keeps the facts that explain a stale row (rules epoch, policy, party hashes per level, knobs) in one file-level `inputs` block in `data/baseline/curve.json`. That is true only while every row was built at the same moment. [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md) rewrites only the stale rows, so a file will hold rows at mixed epochs, policies and party hashes. A file-level block can then name only the newest inputs, not the ones a given row was built from, and `baseline status` cannot say why a row is stale.

Keep the reasons per row, so each stale row names the input that moved for that row.

## Done when

- [ ] Each curve cell keeps what `baseline status` needs to name which input moved for that row (the pieces of its fingerprint, or the inputs it was built from). The file-level `inputs` block no longer decides a row's stale reason.
- [ ] A test stamps two rows at different epochs (or different party-level hashes) in one file and shows `baseline status` names a different reason for each.
- [ ] The `stale-rows` warning still lists every distinct reason.
- [ ] A version bump still stales nothing, and an epoch bump still stales every row.
- [ ] The committed `curve.json` moves to the new layout through the hidden `baseline stamp-curve` command, on differential evidence as in ticket 013. A `jq` diff that ignores the new per-row fields is empty. No curve number moves. No regen.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `domain-modeling` if ADR 0033 needs a line about per-row inputs.
- Source: the 013 report, section Surfaced.
- Files: `bench-core/src/baseline.rs` (`row_status`, `moved_inputs`, `stamp_curve`), `bench/src/main.rs` (the `baseline status` arm), `bench-core/tests/calibration.rs`, `bench/tests/cli.rs`, `data/baseline/curve.json`. Line numbers drift; find the functions with `grep -n`.
- Overlap: do not share a batch with a ticket that edits `baseline.rs` or `main.rs`. Tickets 010, 016, 017, 082 and 084 do.
- This blocks ticket 016. Add it to 016's `blocked_by`.
- Baseline: format change only. No number moves. No regen.

## Resolution
