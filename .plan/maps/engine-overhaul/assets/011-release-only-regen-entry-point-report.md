# 011 Release-only regen entry point: decision report

Audit: two-seat council (GPT out of quota), round 2 APPROVE. Round 1: claude 7 (one blocking, rebutted), gemini 8. Round 2: claude 8. Gemini not re-run on its minor fixes.

| Decision | Options | Choice | By |
|---|---|---|---|
| Debug refusal | per-arm inline check; one function | `refuse_debug_build(allow_debug, fights)` in `bench/src/main.rs`, called by the curve, spell and panel arms after path/argument validation. Refuses when `cfg!(debug_assertions)`, no `--allow-debug`, fights > 5. Ticket 015 (`bench baseline verify`) calls it | implementer |
| Refusal placement | first thing in the arm; after validation | After validation and path resolution, so the existing argument and not-found tests still see their own errors | implementer |
| Timestamps | chrono; pipe through awk; helper in bench | `progress_line` in bench prints ISO UTC (no new dependency; the log is timestamped even without the script) | implementer |
| Regen lock | reuse `.heavy-job.lock`; own lock | `target/.regen.lock` (flock fd inherited by the detached job, so it lasts the job). The build runs through `vb build`, which takes the heavy-job lock and `nice -n 19` | implementer |
| Job name on refusal | pid file; job file | `target/.regen.job` (pid, start, log, args), written before the build and again after launch | implementer |
| Thread cap | pass through; cap | `--threads` above 4 refused; default 4 appended; `--allow-debug` refused in the script | implementer |
| Docs | AGENTS.md, verify skill | AGENTS.md line names the script; verify-homebrew-bench regen order uses it. `skill` tests pass | implementer |

Declined minors: no re-run of the debug `--allow-debug` run path (a 1-fight debug curve is too slow; covered by a unit test of the predicate); relative `--out` resolves against the repo root (documented in the script header); stale job file after a failed build (only read while the lock is held).
Evidence: `scripts/regen.sh generate --fights 1 --out <scratch>` returned in 49 s on a cold build with the job detached, every log line timestamped; a second call refused naming pid and log. Cleaned up after. `cargo test -p bench --test cli baseline_` passes except the known red `baseline_check_with_spells_compares_the_embedded_spell_table`.
Reusable function for ticket 015: `refuse_debug_build`.
