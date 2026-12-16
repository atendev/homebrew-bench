# Timings

Debug test binaries, 4 test threads, built first with `cargo test --no-run`, machine load 5 to 8 from other jobs.

## 006 Shrink the slow simulation tests

| Run | Command | Before | After |
|---|---|---|---|
| bench-core lib tests | `nice -n 19 cargo test -p bench-core --lib` | 122.7 s (1,005 tests), 95 s in the audit | 13.5 to 18.0 s (1,004 tests) |
| bench cli tests | `nice -n 19 cargo test -p bench --test cli` | 61.0 s (1 known red) | 3.7 to 5.4 s (1 known red) |
| Full run | `nice -n 19 cargo test --no-fail-fast` | about 178 s (SKILL.md figure) | 125 s from a clean build; about 60 s of test time (cli 3.7, lib 13.5, calibration 38.0, rest under 5) |

Fights in the rewritten tests: zone credit 2, whole spell-lift run 12, merged spell baseline 24 (two sleep runs of 12), burst warning 24 (two runs of 12), cli 24 plus one replay. Only the two known reds fail: `baseline_check_with_spells_compares_the_embedded_spell_table`, `committed_spell_baseline_is_current_and_covers_every_srd_spell_row`.
