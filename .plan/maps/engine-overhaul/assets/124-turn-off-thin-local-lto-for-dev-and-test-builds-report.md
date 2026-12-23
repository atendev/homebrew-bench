# 124 Turn off thin-local LTO for dev and test builds: decision report

Answer: kept. `lto = "off"` is set in `[profile.dev]`. The full test run is 1.9 s slower (17.5 to 19.4 s) and a function-body edit build is 17 to 23 s faster. Numbers are in `timings.md` section 124, raw lines in `124-raw-timings.log`.

## Decisions

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Keep the change? | keep; drop | Keep: the run loses 1.9 s, each body edit build saves 17 to 23 s, the clean test build saves 28 s | main thread, by the ticket's rule |
| 2 | How are before and after compared? | two checkouts; two target dirs with a profile env var | Two fresh target dirs, `CARGO_PROFILE_DEV_LTO=off` for "after", order alternated. The landed `Cargo.toml` rebuilt nothing over the "after" dir (0.05 s) | main thread |
| 3 | Which edits? | 069's private-fn probe; 069's function-body edits | Function bodies (`tactics/value.rs`, `engine/turn.rs`), since the probe generates no code | main thread |
| 4 | Lib test time for `AGENTS.md`? | keep 9 s; measure it | Measured: 8.4 s before, 9.5 s after | gemini seat raised it, main thread fixed |
| 5 | Stale "5 s instead of 22 s" comment in `Cargo.toml`? | leave; reword | Reworded to "about 4x" (ticket 002's figures), in the block this ticket edits | implementer |

Ticket 069 named a trigger to reopen the crate split: the `tactics/value.rs` body edit still over 20 s on the test build after this ticket. It takes 14.8 s, so the trigger does not fire.

## Skipped gates

No requirements confirmation was asked (runner override). Commit gate: auto mode, committed without asking. CI: not run, by the master's brief.

## Audit

APPROVE in round 2, two seats (GPT skipped: no quota).

| Round | claude | gemini |
|---|---|---|
| 1 | APPROVE 8 | APPROVE 8 |
| 2 | APPROVE 8 | APPROVE 10 |

Fixed after round 1: the lib test time was measured, and the long comment line in `Cargo.toml` was rewrapped before dispatch.

Declined (3 minor, claude seat):
- The clean build has only 2 runs per setting. The ranges do not overlap (107.3 to 111.4 s against 80.5 to 81.8 s).
- `AGENTS.md` drops the old 29 s clean-build figure. It dates from before `opt-level = 2`.
- The "about 4x" incremental figure was not re-measured. It is ticket 002's, in `timings.md`.
