---
id: 033
title: Measure an LTO regen profile
type: task
mode: AFK
status: closed
blocked_by: [011, 018]
claimed: true
---

## Question

Regeneration runs the plain `release` profile. Would link-time optimization and one codegen unit make fights faster? Neither audit measured it. Measure, and keep the profile only if it pays.

## Done when

- [x] A table in `assets/timings.md`: build time and the three 1-fight passes for `release`, for `lto = "thin"`, and for `lto = "fat"` with `codegen-units = 1`.
- [x] Rows are byte-identical across all the profiles tried.
- [x] If the best profile cuts total pass time by 10% or more, it is added as `[profile.regen]` and `scripts/regen.sh` uses it. Otherwise nothing is added and the Resolution says so.

## Notes

- Skills: `verify-homebrew-bench`.
- Sources: Q5 ("a `regen` profile is the runtime auditor's call"), quality audit section 6 item 7 ("not measured"). Added by the merge agent as a ticket.
- Files: `Cargo.toml` (`[profile.dist]` already sets `lto = "thin"` for shipped binaries), `scripts/regen.sh`.
- The regen profile may build slowly. It is built once per regen, not per edit.
- Baseline: moves no numbers. No regen.

## Resolution

No `[profile.regen]` added; `release` stays the regen profile. Measured plain release, `lto = "thin"` and `lto = "fat"` with `codegen-units = 1` on the three 1-fight passes (`--fights 1 --threads 4`, three repeats): sum of medians 73.4 s, 69.4 s (-5.4%) and 67.6 s (-8.0%); fat builds in 176 s against 47 s. Best of three differs by under 3%, and the panel pass alone swings 45 to 54 s on one binary. No profile reaches the 10% bar. Within each pass, all nine outputs (three profiles, three repeats) are identical. Details in `assets/timings.md`, section `### 033 LTO regen profile`. Report: `assets/033-measure-an-lto-regen-profile-report.md`.

Timing: wall 23m, active 23m, user 0s, wait 0s, blocked 0s | implement 22m, audit 1m (1 round) | tools 32 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 83k | cost $0.74 sonnet-5-5 + $0.02 haiku-5-5
