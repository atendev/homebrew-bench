---
id: 085
title: Panel level currency ignores non-member fixtures
type: task
mode: AFK
status: open
blocked_by: [016]
claimed: false
---

## Question

An incremental panel run decides whether a panel level is current from the level's member fixtures only. A new or edited fixture outside the members can change who the level selects, so the run keeps a level that is really stale. Store what the panel needs to see that change, and mark the level stale when it happens.

## Done when

- [ ] A test adds a fixture outside a level's members that the level would now select: an incremental panel run reruns that level.
- [ ] A test edits a member fixture: the level reruns, as it does today.
- [ ] On an unchanged repo, `baseline panel` runs zero fights and leaves the file byte-identical.
- [ ] If the panel file gains a field, a `jq` diff that ignores the new field shows `data/baseline/spell-panel.json` unchanged, and the committed file is stamped without fighting.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: surfaced by [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md), whose decision report lists it.
- Files: `committed_level` and `level_fingerprint` in `bench-core/src/spell_panel.rs`, the panel row type, and the stamping command from [Lift rows and control runs carry fingerprints](014-lift-rows-and-control-runs-carry-fingerprints.md). Find them with `grep -n`.
- Overlap: edits `spell_panel.rs`. Do not share a batch with a ticket that edits it.
- Ticket 018 does not wait for this ticket. Its first panel run uses `--full`, or runs after this ticket merges.
- Baseline: moves no numbers. No regen.

## Resolution

