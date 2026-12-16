# Timings

Debug test binaries, 4 test threads, built first with `cargo test --no-run`, machine load 5 to 8 from other jobs.

## 006 Shrink the slow simulation tests

| Run | Command | Before | After |
|---|---|---|---|
| bench-core lib tests | `nice -n 19 cargo test -p bench-core --lib` | 122.7 s (1,005 tests), 95 s in the audit | 13.5 to 18.0 s (1,004 tests); final run 15.2 s |
| bench cli tests | `nice -n 19 cargo test -p bench --test cli` | 61.0 s (1 known red) | 3.6 to 5.4 s (1 known red); final run 3.6 s |
| Full run | `nice -n 19 cargo test --no-fail-fast` | about 178 s (SKILL.md figure) | about 65 s of test time (cli 3.6, lib 15.2, calibration 41.1, rest under 5); 88 s wall with an incremental build |

Fights in the rewritten tests, counting a control fight and a spell fight for each panel member as two (a panel level has 3 single and 3 group members): zone credit 2; whole spell-lift run 12 plus one replay; merged spell baseline 16 (a generate run and a direct run, each on a panel cut to 4 members); burst warning 20 (two runs of 5 members); cli 12 plus one replay. Only the two known reds fail: `baseline_check_with_spells_compares_the_embedded_spell_table`, `committed_spell_baseline_is_current_and_covers_every_srd_spell_row`.
