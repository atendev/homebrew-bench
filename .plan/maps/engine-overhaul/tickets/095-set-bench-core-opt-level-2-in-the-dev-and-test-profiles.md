---
id: 095
title: Set bench-core opt-level 2 in the dev and test profiles
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

Ticket 093 measured that this root `Cargo.toml` override cuts the bench-core lib tests from 305 s to 44 s and the cli tests from 90 s to 52 s, at the cost of a clean build rising from 29 s to 79 s (an incremental rebuild stayed near 5 s):

```toml
[profile.dev.package.bench-core]
opt-level = 2
```

Add it. The `test` profile inherits `dev`, so it reaches bench-core's tests. Then prove it is safe and cheap enough: no fight outcome moves, an incremental rebuild after a real logic edit stays small, and the target folder cap still holds.

## Done when

- [ ] The override is in the root `Cargo.toml`, with a one-line comment saying why.
- [ ] `bench baseline verify --sample N` passes (run it on a `fast` or `release` binary, never debug). If any outcome moves, bump `RULES_EPOCH` in `bench-core/src/row_fingerprint.rs` (ADR 0033) and say so; if none moves, say that.
- [ ] One real logic edit in `bench-core` (not a comment) is timed for the incremental rebuild and the lib test run, and recorded next to ticket 093's comment-only 5 s.
- [ ] `scripts/clean-target.sh` (dry run) still caps the dev folder, and the `AGENTS.md` Build profiles section names the new override.
- [ ] `cargo test -p bench-core --lib` and `cargo test -p bench --test cli` are re-measured and recorded.

## Notes

- Source: surfaced by [Research a test opt-level for bench-core alone](093-research-a-bench-core-test-opt-level.md), whose decision report (`assets/093-research-a-bench-core-test-opt-level-report.md`) holds the measurement table. Its numbers were taken on a machine about 2.8x slower than ticket 088's, so only the ratios carry over (scaled, the lib lands near 16 s).
- Files: root `Cargo.toml`, `AGENTS.md` (Build profiles), possibly `scripts/clean-target.sh`.
- Skills: `verify-homebrew-bench`. Run every build and test under `nice -n 19` and the heavy-job lock, and note the load average with each timing.
- Opt-level 1 is not enough (lib 115 s, cli 59 s, clean build 62 s), so do not take it.
- Ticket 094 cuts two slow lib tests and ticket 091 cuts two more. Their measured gain shrinks if this lands first: measure again before cutting.
- Baseline: moves no numbers if verify passes. No regen unless verify names stale rows.

- Ticket 091 measured the lib at 43.0 s under load 6 to 7 after its cuts; the rest is debug-slow `spell_lift`, `tactics::fills` and `baseline` tests, which this ticket should reach. Remeasure before cutting more.

## Resolution

Timing: wall 16m, active 16m, user 0s, wait 0s, blocked 0s | implement 12m, audit 3m (1 round) | tools 19 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 74k | cost $0.50 sonnet-5-5 + $0.00 haiku-5-5

Added `[profile.dev.package.bench-core] opt-level = 2` to the root `Cargo.toml` and named it in the AGENTS.md Build profiles section. No outcome moved: `bench baseline verify --sample 40` (fast binary) passed on 120 rows, so `RULES_EPOCH` stays and no regen ran. Lib tests: 1059 pass in 9.4 s (was 43.0 s in ticket 091); cli: 50 pass in 8.1 s; no test over 10 s. A real logic edit (reverted) rebuilt in 11 s against 5 s comment-only. `clean-target.sh` dry run: debug 647 MB, fast 255 MB, within the 4 GB cap, no script change. Report: `assets/095-set-bench-core-opt-level-2-in-the-dev-and-test-profiles-report.md`.
