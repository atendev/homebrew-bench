---
id: 020
title: Stored control outcomes for spell tests
type: task
mode: AFK
status: closed
blocked_by: [004, 018]
---

## Question

Only if [User-facing batch speed defaults](004-user-facing-batch-speed-defaults.md) said yes. Otherwise close this ticket as out of scope with a line in the map.

Store each control's per-fight outcomes in the committed data, so the generator never re-runs a current control and `bench batch --test-spell` runs only the spell half.

## Done when

- [x] The 13 controls x 6 members x 100 fights are stored as rows with fingerprints: per fight, a win bit and a casualty bit.
- [x] `bench batch --test-spell sleep --fights 100` gives identical output with stored controls and with a forced live control. Timed: about half the 2.2 s the audit measured on one thread.
- [x] A stale stored control, or a fight count the stored data cannot serve, falls back to running the control and prints a warning (test).
- [x] A regen after a change to one spell runs zero control fights.
- [x] ADR 0020 has the "as built" note agreed in ticket 004.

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

Timing: wall 48m, active 48m, user 0s, wait 0s, blocked 0s | implement 46m, audit 1m (1 round) | tools 95 (4 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $3.06 sonnet-5-5 + $0.01 haiku-5-5
