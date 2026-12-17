---
id: 029
title: A sampling profiler for the policy hot path
type: grilling
mode: HITL
status: closed
blocked_by: [018]
---

## Question

The batch tactics policy holds about 91% of sampled CPU in spell-lift fights and 44% in curve fights. But the audit's profile lost 82 to 84% of its samples, so the split inside the policy is uncertain. May a real sampling profiler be installed on this machine before the hot-path work starts? Installing software is a system change, so it needs the user's okay.

Options:
1. `samply`, installed for the user with `cargo install` (no root). Recommended.
2. `perf`, from the system package manager (root).
3. Neither. The hot-path tickets then work from timing probes and the audit's relative profile.

## Done when

- [ ] The choice is recorded.
- [ ] If a profiler is chosen: it is installed by the user or with their okay, and its version output is in the Resolution.

## Notes

- Skills: `grilling`.
- Sources: A9, architecture audit section 6 question 5, measurement M13.
- Unblocks [Profile the policy and pre-parse dice](035-profile-the-policy-and-pre-parse-dice.md), which runs either way.

## Resolution

Option 1, chosen by the user at the batch 13 gate on Dec 17: `samply`, installed with `cargo install samply --locked` under `nice -n 19` and the heavy-job lock, into `~/.cargo/bin/samply`.

`samply --version` prints `samply 0.13.1`. `/proc/sys/kernel/perf_event_paranoid` is 2 on this machine. The first profiling child (ticket 035) checks that `samply record` works on a release `bench` run; if the kernel setting blocks it, that child stops and asks the user rather than changing the setting.
