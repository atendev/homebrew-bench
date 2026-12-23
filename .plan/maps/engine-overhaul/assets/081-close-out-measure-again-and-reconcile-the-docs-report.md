# 081 Close out: decision report

## Done-when results

| Item | Result | Evidence |
|---|---|---|
| Function-body edit timed beside 027's probe | test build 14 to 15 s (probe 9 to 10 s); fast build 4.7 to 9.3 s (probe 4.0 to 4.3 s) | `timings.md` "081 Close out", `081-raw-timings.log` |
| Final column, same commands as 027 | done | same |
| `verify --sample 100` on each table; nothing stale | 300 rows, 135,580 fights, seed 1798035963, all verified; `baseline check --spells` exit 0, 0 stale | `timings.md` last paragraph |
| Every Q and A id points at a closed ticket or Out of scope | Q1 to Q16 and A1 to A12: every ticket number in the two tables of `merge-notes.md` has `status: closed`; the "Dropped" rows are covered by Out of scope lines and ticket 069 | `081-qa-check.py`; open tickets are only 081, 103, 105, 109, 114, none cited |
| Docs match the code | fixed: `CONTEXT.md` (Sees, Rules epoch, fill member), ADR 0005 (6 statements), ADR 0010 (zones), `AGENTS.md` (lib test time), verify skill and 3 feature files. `cargo test -p bench --test skill` passes | diff; `CONTEXT.md`, ADRs and both skills. Coverage is partial, see below |
| Every verification journey run once | monster batch 7/0, live encounter 20/0, spell intake 20/0, spell lift 6/0, baselines 21/0 (pass/fail) | `.bench/verify/20261223-08*` (git-ignored) |
| Source files over about 1,500 lines | `bench-core/src/effect.rs` 1,733: fine, the effect vocabulary types with their load checks, one subject; tests are the last 120 lines. `bench-core/src/baseline.rs` 1,481: fine, 995 lines of code and 485 of tests. No follow-up. Nothing else in `.rs`, `.py`, `.sh` is over 1,400 | `wc -l` over git files |

## Targets

`cargo test` (26.9 to 29.4 s, target 30) and one-spell regen (2.0 to 8.8 s, target 2 min): met. Edit-to-green loop (target 40 s): **missed**, probe loops 41.1, 37.2, 40.8, 39.4 s. Cause: two `row_fingerprint` tests from ticket 058 (15.3 s, 8.2 s); the lib binary takes 17.7 to 18.7 s with them and 10.0 to 10.2 s without. Ticket 058 named the 15 s one as a new slow test. Surfaced as a ticket.

## Decisions

| Question | Choice | By |
|---|---|---|
| Disturbed measurements (another project's `bun test`) | builds and tests run twice, both listed with load; passes run twice on disk and tmpfs | implementer |
| Edit-to-green with 2 of 4 loops over 40 s | report as missed, not as met on the best run | implementer |
| Doc check method | read-only sonnet subagents plus `verify-homebrew-bench` journeys by a sixth; every finding checked against code before editing | implementer |
| ADR wording | amend the false present-tense statements in place; no new ADR, no decision changed | implementer |
| Fix the slow tests here? | no: close-out measures; surface a ticket | implementer |

Skipped gates: none that ask the user. Full-regen time "about 17 min" is an estimate from 1-fight passes, not a run. Commit gate: auto commit per the master's brief. CI: not run, per the brief.

## Doc check after council round 1

Eleven read-only sonnet subagents, one area each, checked the areas round 1 named. Their verified mismatches are fixed in ADRs 0001, 0003, 0004, 0006, 0008, 0014, 0018, 0025, 0027, 0030, 0031, 0032, `CONTEXT.md`, and the homebrew-bench `SKILL.md`, `spell-batch.md` and `spell-zones.md`. ADRs 0015 and 0016 keep "`POLICY_VERSION` stays 2": it records what that change did.

## Coverage gaps in the doc check

Each subagent stopped near 100k tokens, so these claims are still unchecked against code. Nothing was run; the checks are static.

- ADR 0001 (build from source), 0004 (reaction windows), 0009 (agent-side behaviour).
- ADR 0014 scaffold and `check-spell-effects.py` rules; 0017 thrown weapons and `within_feet` over 5.
- ADR 0021 report listing and batch refusals; 0022 start checks and cast card; 0023 batch fill and creature-type gates; 0024 pre-cast.
- ADR 0025 to 0032 and 0034: a few sub-claims each (turn placement, every spell-end path, live dice).
- homebrew-bench: intake-step behaviour, the report-reading rules in `spell-batch.md`, parts of `batch-mode.md`.

## Q and A check

`081-qa-check.py` (this folder) reads the two tables of `merge-notes.md` and the ticket statuses. All 28 ids print "all closed".

## Surfaced (returned to the master, which adds it to the map)

Cut the two per-feature epoch tests in `row_fingerprint` | task | none.
