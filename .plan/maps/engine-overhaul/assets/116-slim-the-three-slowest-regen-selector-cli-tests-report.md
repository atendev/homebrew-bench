# 116 Slim the three slowest regen-selector cli tests: decision report

Test-only change in `bench/tests/cli.rs`. No baseline regen, no engine change.

## Decisions

1. **Shrink fixtures or table copies?** Options: trim the curve copy to a few fixtures; use fewer fights; run independent calls in parallel. Choice (implementer): run independent calls in parallel. Evidence: trimming the curve copy moved `baseline status` from 0.63 s to 0.49 s, because status, check and dry-run recompute every row fingerprint whatever the file holds (0.5 s curve, 1.0 s with `--spells`). Fights were already at 1.
2. **Which calls can pair?** `status` with `check` (same input, read only); a dry run with the real run, once the real run writes a second copy (`panel-run.json`, `lift-run.json`, and `curve-dry.json` for the curve test, where the dry run is pointed at the copy). The spell test still asserts the dry run left `lift.json` and its journal untouched. Choice: implementer.
3. **Level test.** 1.5 s here (the ticket's 6.5 s was taken under load). Paired anyway for consistency; saves 0.3 s.
4. **Result.** Binary wall 5.6 s to 4.2 s; the three tests 4.9 to 3.1 s, 3.0 to 2.0 s and 1.5 to 1.1 s. Same CPU, two processes at a time. `scripts/slow-tests.sh`: none over 10 s. Timings in `assets/timings.md`.

## Audit

Round 1 (APPROVE): claude 8 APPROVE, gemini 8 APPROVE (two minors, both fixed: the load note and the before-run counts in timings.md). Minor problems from claude, all handled: timing note reworded (fixed), slow-tests output quoted (fixed), concurrency flake risk (rebutted: six repeats at 4 threads pass; each process writes only its own `--out`). gpt seat out of quota.
