---
id: 126
title: "Correct the test-tier times in the verify-homebrew-bench skill"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

The test-tier table in `.agents/skills/verify-homebrew-bench/SKILL.md` says the full run takes about 215 s. Ticket 124 measured 19 s. Re-measure each tier and correct the table and any other stale test or build time in the skill.

## Done when

- [x] Every time in the skill matches a measurement from this repo.

## Notes

Source: ticket 124.

## Resolution

Re-measured on f6d28a39 and corrected. Full `cargo test` is about 20 s, not 215 s; lib 10 s, cli 5 s. `verify --sample 15` is 11 to 17 s, not 61 s; a clean test build is about 81 s. The debug-built curve pass is 1.7 to 1.8x slower than release, not 9x. Figures with no support in `timings.md` or `AGENTS.md` that were not cheap to measure (full verify "an hour or more", "3 CPU-hours") were dropped; the full regen's "about 46 min" stays on `AGENTS.md`. Also fixed in `features/baselines.md`: the stop step's `timeout 19` no longer fired (now 2 s), and the `bl-seed` and `bl-dry` steps failed. Numbers: `../assets/timings.md` section 126. Report: `../assets/126-correct-the-test-tier-times-in-the-verify-skill-report.md`. Council APPROVE in round 3.

Timing: wall 43m, active 42m, user 0s, wait 1m, blocked 0s | setup 38m, audit 2m (2 rounds), fix 2m | tools 52 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 162k | cost $1.39 sonnet-5-6 + $0.02 haiku-5-5
