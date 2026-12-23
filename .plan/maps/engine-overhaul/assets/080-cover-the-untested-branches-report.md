# Ticket 080: cover the untested branches, decision report

Mode: auto, run by an implementation child. No grilling. Council: claude and gemini (gpt out of quota).

## Decisions

1. **Where the CLI arm tests live.** Options: add to `bench/tests/cli.rs`, or a new file. Choice: new `bench/tests/uncovered_arms.rs` with its own small `Bench` helper, because ticket 116 owns `cli.rs`. Made by the implementer.
2. **Which CLI arms.** Listed by hand against `bench help --json` and the existing CLI tests. Covered now: `schema monster`, `schema spell`, `disengage`, `zone enter` with an unknown zone (`not_found`), `baseline stamp-curve` with unreadable inputs (`internal`), `baseline stamp-spells --panel --panel-file` (`invalid_argument`). Error arms only for the last three; their happy paths need regen inputs.
3. **`embedded: false` and parse errors.** A fake checkout in a temp cwd (symlinked `fixtures`, `spells`, `party`, empty `data/baseline/`) drives the real binary. Tests: both tables report `embedded: false` with "no baseline was embedded at build time"; a corrupt `curve.json` and `spell-panel.json` give "embedded baseline is invalid" and "embedded spell panel is invalid"; a corrupt party file is a clean `invalid_argument` naming the file. `load_disk` has a unit test (empty dir is `None`; one fixture is enough; the other tables are empty).
4. **Corrupt fixture.** It panics at `baseline.rs:225` (`expect("embedded fixtures parse")`) instead of returning an error. Not fixed (scope); surfaced.
5. **`reaction`.** `bench-core/src/reaction.rs` is gone (history a2c95fc1). Its role moved to `engine/reaction.rs` and `engine/decider.rs`, already exercised by `engine/tests/shield_parry_and_windows.rs` and `cast_windows.rs`.
6. **Unrated fixtures.** Tests in `baseline.rs` (generate, fingerprints, stale row) and `spell_panel.rs` (no fights run). Mutation-checked: breaking either exclusion fails them.
7. **Hashes and `run_parallel`.** Content hash and set hash change with content (set hash ignores order). `run_parallel`: result order, progress count, first-error pinned at one worker, and at four workers only item 1 fails, the error is exactly item 1, and workers stop taking items (fewer than 20 of 60 start). The ordering test sleeps so completions reverse; deleting `done.sort_by_key` fails it.
8. **override_path, config, error, paths.** Main-path unit tests in each; `bench-core/tests/paths.rs` sets `BENCH_HOME` once.

## Audit

- Round 1: claude 6 DISAPPROVE (blocking: the public-view test rebuilt the path split itself), gemini 7 DISAPPROVE (blocking: run_parallel test accepted item 3 or 5 and never tested early stop). Both fixed: the test now goes through `apply` (mutation: removing `hp` from `hides_value` fails it); the parallel test was rewritten as above.
- Round 2: claude 8 APPROVE; gemini 9 APPROVE, no problems. Council APPROVE at round 2.

## Declined minor problems

- Uncovered CLI arms not shown complete (claude r1): the list is in decision 2.
- `ErrorCode` array hand-kept (claude r1): no stable way to iterate enum variants; the neighboring match is exhaustive.
- CLI arm tests hit error paths only (gemini r1): happy paths need regen inputs.
- `spell-lift.json` and `effects.json` not tested for `embedded: false` (gemini r1): `baseline status` reports only curve and spell panel as embedded tables.
- `!hides("settings")` instead of `settings.lighting` (claude r2): `settings.lighting` is not a value `apply` can round-trip in this fixture state.
- Sleeps make a missing sort likely, not certain, to fail (claude r2): the mutation was run and failed.

## Timing

`cargo test -p bench-core --lib`: 8.29 s before, 8.50 s after (+0.2 s). The new CLI file runs in 0.2 s. No new test runs a fight.

## Surfaced

- A corrupt fixture file panics instead of returning an error (`baseline.rs:225`).
- `scripts/slow-tests.sh` reports "a build or test failed" whenever a test name contains `error:`, such as the `error::tests` module; its grep needs anchoring to lines that are not `test ... ok`.
