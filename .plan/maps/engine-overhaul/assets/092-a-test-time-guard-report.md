# 092 Test-time guard: decision report

Ticket: Add a test-time guard that lists any test over 10 s. Mode: auto, no grilling.

| Decision | Options | Choice | By |
|---|---|---|---|
| Form | script, or a vb subcommand | `scripts/slow-tests.sh [seconds]`, next to `regen.sh`/`clean-target.sh`. vb is not edited | implementer |
| Scope | lib only, or lib + cli | `-p bench-core --lib` and `-p bench --test cli`, two cargo runs | implementer |
| Exit code | gate or report | always exits 0 (ticket). A failed build or test adds `(INCOMPLETE ...)` to the stdout header so "none" is not read as clean | implementer, after audit round 1 |
| Threshold | fixed 10 s or argument | argument, default 10; `SLOW_TEST_PROFILE` picks another cargo profile, default is the test profile that the tier table measures | implementer |
| Where documented | skill, AGENTS.md | both: "Slow-test report" paragraph in skill section 6, short "Slow tests" section in AGENTS.md saying run it after a ticket that adds or changes a simulation test | implementer |

Evidence: a full run listed 8 tests over 10 s (spell_lift 269 s and 137 s, spell_baseline and row_fingerprint 10 to 15 s, two cli tests 12 s) and exited 0. The run was on a busy machine, so times are inflated. 094 owns the spell_lift tests. A bad profile gave the INCOMPLETE header and exit 0.

Audit: single-mode (haiku seat). Round 1 APPROVE 8, round 2 APPROVE 8. Fixed: silent "none" on build failure. Rebutted: section 6 pointer (SKILL.md line 107). Declined, minor: the failure grep could match an `error:` a passing test prints (libtest hides passing output, and a false INCOMPLETE is harmless).

Baseline: no numbers moved, no regen.
