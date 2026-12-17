---
id: 020
title: Stored control outcomes for spell tests
type: task
mode: AFK
status: open
blocked_by: [004, 018]
claimed: true
---

## Question

Only if [User-facing batch speed defaults](004-user-facing-batch-speed-defaults.md) said yes. Otherwise close this ticket as out of scope with a line in the map.

Store each control's per-fight outcomes in the committed data, so the generator never re-runs a current control and `bench batch --test-spell` runs only the spell half.

## Done when

- [ ] The 13 controls x 6 members x 100 fights are stored as rows with fingerprints: per fight, a win bit and a casualty bit.
- [ ] `bench batch --test-spell sleep --fights 100` gives identical output with stored controls and with a forced live control. Timed: about half the 2.2 s the audit measured on one thread.
- [ ] A stale stored control, or a fight count the stored data cannot serve, falls back to running the control and prints a warning (test).
- [ ] A regen after a change to one spell runs zero control fights.
- [ ] ADR 0020 has the "as built" note agreed in ticket 004.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: Q3 (second half), A3 (option), quality audit section 6 question 5.
- Files: `spell_lift.rs:354-399, 567-602`, `spell_panel.rs:254-295` (the panel already ran the nine headline controls with the same member seeds, and keeps only aggregates), `spell_baseline.rs`.
- Check whether per-fight seeds are prefix-stable, so a `--fights 20` run can reuse the first 20 stored outcomes. If not, reuse only at the stored count.
- The four cantrip controls (party levels 1, 5, 11, 17) are not panel measurements. They need their own rows.
- Baseline: adds control data (7,800 fights, about a minute). No lift number moves.

## Scope change from ADR 0033 (ticket 001)

If it goes ahead, the stored outcomes are rows under ADR 0033.

## Resolution


## Handoff

Branch `t3/stored-spell-control-outcomes`, SHA in the `wip:` commit at its tip. Audit round: 0 (no council yet). Tag `wfm-engine-overhaul-020-1797425852`. 004 said yes, so 020 is built, not out of scope.

Done (code compiles on `--profile fast`, tests not yet run):
- `spell_lift.rs`: `ControlRow` (fingerprint plus a digit string, 1 = win, 2 = casualty), `ControlCache::with_stored`, `live_summary`, `rows`. A stored row is used only when the fingerprint matches, the fight count matches and no homebrew spell shadows an SRD id. Else it runs live and records a reason.
- `spell_baseline.rs`: `controls` field on `SpellBaseline`, `control_fingerprints`, `is_srd_spell`, control status in `row_status`, `plan` and `generate` fill and reuse controls (`controls_to_run`, `stored_controls`, `reusable`).
- `bench/src/main.rs`: hidden `--live-control`; stderr line printed after the run.
- `data/baseline/spell-lift.json` regenerated through `scripts/regen.sh generate --spells`: 78 control rows, no lift row changed.
- Four new unit tests written, never run: two in `spell_lift.rs`, two in `spell_baseline.rs`.

Left, in order:
1. Run `flock ... nice -n 19 cargo test -p bench-core --lib spell_` and fix test failures. Then the full `cargo test` tier (see the verify skill) and `bench baseline status`, which must be current.
2. Check `git diff --stat data/baseline/spell-lift.json` shows only the added `controls` block.
3. Time `target/release/bench batch --test-spell sleep --fights 100 --threads 1`, stored vs `--live-control`, and diff the two outputs (they must match).
4. `stamp_rows` does not restamp controls; decide and note it as surfaced if left.
5. Add the ADR 0020 "as built" bullet (text in `assets/004-user-facing-batch-speed-defaults-report.md`, "Agreed ADR 0020 note"). Check verify-homebrew-bench docs for stale text.
6. Deslop, council audit (single-mode), decision report, timings, close, commit, push.

Read first: `bench-core/src/spell_lift.rs` (ControlCache), `bench-core/src/spell_baseline.rs` (generate, controls_to_run).
