# 020 Stored control outcomes for spell tests: decision report

Gate used: the wayfinder-runner gates with the master's overrides (no unslop, single-mode council, commit with no question, no CI). Audit: Claude seat (haiku), round 1, APPROVE 8/10, 0 blocking.

## Decisions

1. **Build, not close.** Ticket 004 said yes. Chosen by: ticket 004.
2. **Storage.** `controls` block in `data/baseline/spell-lift.json`: 78 rows (13 controls x 6 members), each an ADR 0033 fingerprint plus a 100-digit string (1 = win, +2 = casualty). Data diff is 626 added lines, none removed; no lift row moved. Chosen by: ticket 004 decisions 5 to 9.
3. **Reuse rule.** A stored row serves a run only when its fingerprint matches, the fight count equals the stored count (seeds are not prefix-stable), and every assumption is a spell clause. Otherwise the control runs live and the run prints one summary line with the reasons. Implementer.
4. **Assumption check added this thread.** The first build never checked assumptions; a `policy.*` assumption changes the control party's fights but not the fingerprint. Now falls back live, tested.
5. **Removed the homebrew-shadows-SRD check.** Intake validation (`spell.rs:524`) already refuses a homebrew id equal to an SRD id, so the check and `is_srd_spell` were dead code.
6. **Regen.** A regen of one changed spell reads every control from the stored rows and plans zero control fights (test). A whole-table regen runs only controls with no current stored row.
7. **`stamp_rows` and controls: not fixed, no ticket.** Stamping a control would attach a fingerprint to bits nobody re-fought, which AGENTS.md forbids ("never stamp rows to hide drift"). A stale control is refreshed by a regen of the 78 control rows (about a minute).
8. **ADR 0020 note** added as agreed in ticket 004, with the assumption sentence reworded to match the code.
9. **Test fixes.** Two existing tests expected only `sleep:` units in a run; they now allow `control ` units too (progress reports stored controls as instant reads; `--fights 1` is not the stored count, so its controls plan live).

## Evidence

- `bench batch --test-spell sleep --fights 100 --threads 1`: stored 0.96 s (two runs: 964, 958 ms), `--live-control` 1.44 to 1.61 s. Outputs byte-identical (`cmp`). The 2.2 s the audit measured was on a slower setup; the saving is a third to 40%, not half, because the spell half and startup remain.
- `cargo test --workspace --no-fail-fast`: all pass after the two test fixes (1060 bench-core lib tests, 51 cli tests); `bench baseline status`: current, 0 stale of 6820 rows.

## Audit (round 1, Claude seat, 8/10, APPROVE)

Minor problems declined, 5:
- Fight-count branch untested apart from the generic message: the fingerprint carries the fight count, so the length check is a cheap guard on hand-edited data.
- Digits above 3 decode as no bits: hand-edited data only; the fingerprint is unrelated to the digits, but verify canary covers drift.
- A test relies on fights=1 in its helper: correct, a fragile-looking assertion only.
- `Inputs::read()` called twice in `plan`: harmless.
- ADR wording on assumptions: matches the code (spell clauses allowed).
