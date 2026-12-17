# 021 Monster batch honors --threads: decision report

| Question | Options | Choice | Who |
|---|---|---|---|
| Where does the pool apply | per level, or per fight | per fight: 2,000 jobs balance better than 20 uneven levels; seeds are per fight so order cannot matter | implementer |
| How to reach the pool | new pool, or reuse `baseline::run_parallel` (ticket 017) | reuse; no second pool | implementer |
| Thread arg API | add a `threads` field to `BatchSpec`, or a new `run_with_threads` | `run_with_threads`; `run` keeps one thread, so the panel, lift, verify and test callers stay untouched (085 owns `spell_panel.rs`) | implementer |
| Default | 4 flat, or `default_threads()` | `default_threads()` = `min(cores, 4)`, per ticket 004; the same flag now serves `--test-spell` | implementer |
| Thread count in output | recorded or not | not recorded; stdout, report and logs are identical across counts | ticket 004 |

Evidence: test `thread_count_changes_neither_report_nor_logs`; `diff -r` of `--threads 4` and `--threads 1` ogre runs (100 fights, seed 1) identical; `cargo test -p bench --test skill` 5 pass; 65 `batch::` tests pass. Timing in `assets/timings.md`: 0.82 s at 4 threads, 2.6 s at 1.

Audit: council single-mode (claude seat), round 1 6 (blocking: timing missing, fixed), round 2 6 (blocking: skill test evidence, shown), round 3 APPROVE 8. Declined: none. Fixed the one minor (dropped the 4.9x comparison against the older 4.0 s build). Rebutted three round-1 minors (`default_threads` exists at `main.rs:1226`; `--threads 0` runs one worker via `threads.max(1)`; docs edits were outside the code diff).
