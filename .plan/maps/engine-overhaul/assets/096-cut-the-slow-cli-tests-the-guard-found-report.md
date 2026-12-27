# 096 Cut the two slow cli tests the guard found: decision report

## Decision

Close as already met. No test was cut and no code changed.

- Question: which cli tests are still over 10 s, and how to cut them?
- Evidence: `scripts/slow-tests.sh` (10 s limit) printed `none` for both the bench-core lib and the bench cli binaries. A second run at a 4 s limit listed one test, `a_level_selector_reruns_only_that_panel_level`, at 6.39 s. Load average was 5.2 during the runs, because tickets 039 and 048 were running beside this one, so the times are upper bounds.
- Cause: ticket 095 set bench-core to opt-level 2 for dev and test, which cut the cli suite to about 8 s and removed the two 12 s tests the guard found in ticket 092.
- Options: (a) cut or `#[ignore]` the tests anyway, (b) close as met with the measurements. Chose (b) because the done-when bar is "no cli test over 10 s" and nothing breaches it. Cutting a test that is under the bar loses coverage for no gain.
- Made by: main thread. The two tests named in ticket 092's report were not re-identified, since the guard no longer lists them.

## Times

| Test | Before (092, busy machine) | After |
|---|---|---|
| two cli tests, about 12 s each | about 12 s | none over 10 s |
| slowest cli test, `a_level_selector_reruns_only_that_panel_level` | not recorded | 6.39 s |

## Audit

No diff to audit. Council skipped: the change is a measurement, and the ticket file and this report are the only edits.
