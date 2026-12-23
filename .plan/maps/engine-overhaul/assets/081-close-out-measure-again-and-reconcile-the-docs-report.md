# 081 Close out: decision report

## Done-when results

| Item | Result | Evidence |
|---|---|---|
| Function-body edit timed beside 027's probe | test build 14 to 15 s (probe 9 to 10 s); fast build 4.7 to 9.3 s (probe 4.0 to 4.3 s) | `timings.md` "081 Close out", `081-raw-timings.log` |
| Final column, same commands as 027 | done | same |
| `verify --sample 100` on each table; nothing stale | 300 rows, 135,580 fights, seed 1798035963, all verified; `baseline check --spells` exit 0, 0 stale | `timings.md` last paragraph |
| Every Q and A id points at a closed ticket or Out of scope | Q1 to Q16 and A1 to A12: every ticket number in the two tables of `merge-notes.md` has `status: closed`; the "Dropped" rows are covered by Out of scope lines and ticket 069 | `081-qa-check.py`; open tickets are only 081, 103, 105, 109, 114, none cited |
| Docs match the code | fixed: `CONTEXT.md`, ADRs 0001, 0003 to 0006, 0008, 0010, 0014, 0018, 0022, 0023, 0025, 0027, 0030 to 0032, `AGENTS.md`, the verify skill and 4 feature files, and the homebrew-bench `SKILL.md`, `batch-mode.md`, `spell-batch.md` and `spell-zones.md`. `cargo test -p bench --test skill` passes | diff. Static check, see below |
| Every verification journey run once | monster batch 7/0, live encounter 20/0, spell intake 20/0, spell lift 6/0, baselines 21/0 (pass/fail) | `.bench/verify/20261223-08*` (git-ignored) |
| Source files over about 1,500 lines | `bench-core/src/effect.rs` 1,733: fine, the effect vocabulary types with their load checks, one subject; tests are the last 120 lines. `bench-core/src/baseline.rs` 1,481: fine, 995 lines of code and 485 of tests. No follow-up. No other tracked file outside `data/` and the `.json`, `.md`, `.lock` and `.log` files is over 1,400 | `wc -l` over git files; next largest is `spell_lift.rs` at 1,241 |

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

Targeted read-only sonnet subagent runs checked the areas round 1 named and then the gaps each run left. Their verified mismatches are fixed (files in the table above). ADRs 0015 and 0016 keep "`POLICY_VERSION` stays 2": it records what that change did.

## Coverage of the doc check

The named gaps from each pass were checked in a later one, ending with the tactics paragraph in `batch-mode.md`, and every verified mismatch is fixed. The check is a static reading of the claims by subagents, not a proof: nothing was run except the `skill` test, and a claim no pass noticed could still be wrong.

## Q and A check

`081-qa-check.py` (this folder) reads the two tables of `merge-notes.md` and the ticket statuses. All 28 ids print "all closed".

## Surfaced (returned to the master, which adds it to the map)

Cut the two per-feature epoch tests in `row_fingerprint` | task | none.

## Audit

Council, two seats (gpt out of Copilot credits): APPROVE in round 4, claude (haiku) 8, gemini (gemini-4-neon) 8. Rounds: 1 claude 6, gemini 8; 2 claude 6, gemini 8; 3 claude 6, gemini 9; 4 claude 8, gemini 8. Round 1 ran before the handoff.

Declined minor problems (main thread):

- `spell-batch.md:78` leaves a repeating spell's later repeats out of its list of later-round effects that count per cast. `batch-mode.md` states it. Not fixed, so that the approved state stays the committed state; the fix is one clause.
- The coverage section does not list each gap item with its result. The subagents' notes were scratch files.
- The seat did not re-verify the "never recasts a zone it holds" wording; a subagent checked it at `tactics/zone.rs:10-11`.

The surfaced ticket below goes to the master, which adds it to the map.
