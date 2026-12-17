---
id: 085
title: Panel level currency ignores non-member fixtures
type: task
mode: AFK
status: closed
blocked_by: [016]
---

## Question

An incremental panel run decides whether a panel level is current from the level's member fixtures only. A new or edited fixture outside the members can change who the level selects, so the run keeps a level that is really stale. Store what the panel needs to see that change, and mark the level stale when it happens.

## Done when

- [x] A test adds a fixture outside a level's members that the level would now select: an incremental panel run reruns that level.
- [x] A test edits a member fixture: the level reruns, as it does today.
- [x] On an unchanged repo, `baseline panel` runs zero fights and leaves the file byte-identical.
- [x] If the panel file gains a field, a `jq` diff that ignores the new field shows `data/baseline/spell-panel.json` unchanged, and the committed file is stamped without fighting.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: surfaced by [Incremental generation with a full rebuild option](016-incremental-generation-with-a-full-rebuild-option.md), whose decision report lists it.
- Files: `committed_level` and `level_fingerprint` in `bench-core/src/spell_panel.rs`, the panel row type, and the stamping command from [Lift rows and control runs carry fingerprints](014-lift-rows-and-control-runs-carry-fingerprints.md). Find them with `grep -n`.
- Overlap: edits `spell_panel.rs`. Do not share a batch with a ticket that edits it.
- Ticket 018 does not wait for this ticket. Its first panel run uses `--full`, or runs after this ticket merges.
- Baseline: moves no numbers. No regen.

## Resolution

Each panel level now stores `pool`: a hash of every rated fixture's panel-cell row fingerprint at that level, both shapes. A level is current only when `fingerprint` (members' cells) and `pool` both match; an empty `pool` reads stale. `stamp_level` sets both stamps and is used by generation, the dev stamp command and test helpers. Lift and control rows hash members only, so none move. The committed `spell-panel.json` is stamped without fighting (`jq` diff ignoring `pool` is empty; `baseline panel` reuses all 9 levels and a copy stays byte-identical). Tests: a fixture outside the members that the level then selects reruns the level; a member edit reruns it; an unchanged repo runs zero fights. Council: claude seat APPROVE 9, round 2. Report: `assets/085-panel-level-currency-ignores-non-member-fixtures-report.md`.

Timing: wall 14m, active 14m, user 0s, wait 0s, blocked 0s | setup 12m, audit 2m (2 rounds) | tools 45 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 110k | cost $1.32 sonnet-5-5 + $0.01 haiku-5-5
