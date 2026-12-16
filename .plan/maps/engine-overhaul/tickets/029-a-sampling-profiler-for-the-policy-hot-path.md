---
id: 029
title: A sampling profiler for the policy hot path
type: grilling
mode: HITL
status: open
blocked_by: [018]
claimed: false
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

