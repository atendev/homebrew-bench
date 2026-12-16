# Report: run each control once per generator run (ticket 008)

Repo gates used: the wayfinder-runner skill's (the repo has no workflow.md). Commit gate, CI and PR were skipped on the master's orders.

## Decisions

1. **Where the shared controls live.** Options: (a) a first pass that computes every control before any spell runs; (b) a lazy cache filled by whichever generator thread asks first. Chose (b): `ControlCache`, a mutex-guarded map of `OnceLock` slots keyed by (party level, control spell level, member id, shape, seed, fights, max rounds). It needs no extra pass over the 116 spells' plans, and a resumed journal run only computes controls for spells it still has to run. Threads that need a control another thread is computing wait for it. Made by: implementer.
2. **Interface.** `run` keeps its signature (a fresh cache and sample logs on), so `main.rs` and `spell_report.rs` need no edit and a single `--test-spell` run still computes each of its own controls once. New `run_shared(spec, &ControlCache, keep_logs, progress)` is what the generator calls. Made by: implementer (keeps sibling ticket 013's files untouched).
3. **Skip the logged replay.** The generator keeps rows only (`spell_baseline.rs`), so it passes `keep_logs = false` and no longer replays a sample fight per measured row.
4. **`shape` warning.** `batch_spec` and `member_fights` lost their unused `shape` parameter. `replay_fight` keeps it, since it picks the panel pool.
5. **Cache validity.** The key omits lighting and assumptions because they are fixed per generator run; the doc comment says so.

## Evidence

- Rows byte-identical: `bench baseline generate --spells --fights 1 --threads 1` with the 8f2df56 binary and the new one gives identical `spell-lift.json` (two pairs of runs). `bench batch --test-spell bane --fights 2 --threads 2` gives identical stdout (stderr progress order differs only because it is a parallel run).
- New test `a_row_computed_with_a_shared_control_equals_the_row_with_its_own`; 106 `spell_` lib tests pass.
- Timing: user CPU 1m11.7s to 0m43.3s (-40%). Full numbers in `timings.md`.
- No `unused variable: shape` warning in the release build.

## Audit

Round 1, two seats (gpt skipped: Copilot credits 18 <= 20): claude (haiku) APPROVE 8, gemini-4-neon APPROVE 8. Council quota mode: two-seat.

- Fixed (raised by both seats): the new test did not prove the cache was hit. It now asserts that `bane` after `fireball` adds fewer cache slots than `bane` on a fresh cache. Test-only change, re-run green; no second council round.
- Declined (minor, both seats): cached control records carry the first caller's spell tally (`record(r, &spell.id)`). Control fights never cast the spell and `measured_row` reads only `win` and `casualty`, so output cannot depend on it.
- Declined (minor, claude): the lighting/assumptions precondition is documented, not checked. The generator is the only caller of `run_shared` and fixes both.
