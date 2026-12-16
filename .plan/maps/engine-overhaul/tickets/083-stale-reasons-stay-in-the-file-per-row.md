---
id: 083
title: Stale reasons stay in the file, per row
type: task
mode: AFK
status: closed
blocked_by: [013]
claimed: false
---

## Question

[Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md) keeps the facts that explain a stale row (rules epoch, policy, party hashes per level, knobs) in one file-level `inputs` block in `data/baseline/curve.json`. That is true only while every row was built at the same moment. [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md) rewrites only the stale rows, so a file will hold rows at mixed epochs, policies and party hashes. A file-level block can then name only the newest inputs, not the ones a given row was built from, and `baseline status` cannot say why a row is stale.

Keep the reasons per row, so each stale row names the input that moved for that row.

## Done when

- [x] Each curve cell keeps what `baseline status` needs to name which input moved for that row (the pieces of its fingerprint, or the inputs it was built from). The file-level `inputs` block no longer decides a row's stale reason.
- [x] A test stamps two rows at different epochs (or different party-level hashes) in one file and shows `baseline status` names a different reason for each.
- [x] The `stale-rows` warning still lists every distinct reason.
- [x] A version bump still stales nothing, and an epoch bump still stales every row.
- [x] The committed `curve.json` moves to the new layout through the hidden `baseline stamp-curve` command, on differential evidence as in ticket 013. A `jq` diff that ignores the new per-row fields is empty. No curve number moves. No regen.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `domain-modeling` if ADR 0033 needs a line about per-row inputs.
- Source: the 013 report, section Surfaced.
- Files: `bench-core/src/baseline.rs` (`row_status`, `moved_inputs`, `stamp_curve`), `bench/src/main.rs` (the `baseline status` arm), `bench-core/tests/calibration.rs`, `bench/tests/cli.rs`, `data/baseline/curve.json`. Line numbers drift; find the functions with `grep -n`.
- Overlap: do not share a batch with a ticket that edits `baseline.rs` or `main.rs`. Tickets 010, 016, 017, 082 and 084 do.
- This blocks ticket 016. Add it to 016's `blocked_by`.
- Baseline: format change only. No number moves. No regen.

## Resolution

Each curve cell now carries `inputs` (`CellInputs`: rules epoch, policy, party hash at its level, seed, max rounds); with the cell's `fights` and the row's `fixture` hash they name which input moved for that row alone. `Baseline::moved_inputs` reads the cell, never the file-level `inputs`, which now records only the newest stamp and provenance. A test stamps rows at different epochs and party hashes in one file and gets a different reason for each, and the summary lists every distinct reason. The committed curve was moved by `bench baseline stamp-curve` (6820 cells, none exposed); a `jq` diff ignoring the new `inputs` field is empty, no number moved, no regen. Audit: council APPROVE in round 1 (claude 8, gemini 8, gpt skipped). Decision report: [083 report](../assets/083-stale-reasons-stay-in-the-file-per-row-report.md).

Timing: wall 11m, active 10m, user 0s, wait 56s, blocked 0s | setup 8m, audit 2m (1 round) | tools 35 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 117k | cost $1.11 sonnet-5-5 + $0.01 haiku-5-5
