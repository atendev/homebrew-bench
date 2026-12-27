---
id: 109
title: Re-profile the policy with samply
type: task
mode: AFK
blocked_by: [036]
claimed_by: bff6799d-a941-45e9-98a2-46125841235a
claimed_at: 2026-12-27T18:46:04Z
---

## Question

Ticket 035 could not run `samply` because `perf_event_paranoid` is 2, so it used timing probes. Re-profile the policy workload (bane, 3 fights, 1 thread, and the curve pass) with `samply` once the user has lowered `perf_event_paranoid` to 1 or lower (needs sudo, a user step: write a `wizard.sh` for it and stop), after ticket 036's valuation cache has landed. Then check the string-id compares in the hot loops and make the safe fixes the profile supports (integer combatant indices only where it shows string compares; keep float arithmetic and its order).

## Done when

- [ ] A samply profile before and after is saved under `assets/` with top functions.
- [ ] The bane `--fights 5 --threads 1` run is timed before and after (18.99 s at ticket 035).
- [ ] Equality pass on all three tables and a canary sample pass.
- [ ] Tests pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: [035 report](../assets/035-profile-the-policy-and-pre-parse-dice-report.md).
- User step: lowering `perf_event_paranoid` needs sudo. Write a `wizard.sh` for it and stop until the user has run it.
- Baseline moves no numbers, no regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Waiting on the user (hands-on step). The T3 server runs in a Docker container (hostname `t3-nas`): `/proc/sys` is read-only, there is no `sudo`, and Docker's system-call filter blocks `perf_event_open` even where the kernel setting would allow it. So lowering the setting is not enough on its own.

- Done: [wizard.sh](../assets/109-profile/wizard.sh) (run on the TrueNAS host; it sets `perf_event_paranoid` to 1, starts a temporary unfiltered container, restores the value) and [record.sh](../assets/109-profile/record.sh) (checked with a stand-in for samply, never with samply itself).
- "Before" binary: `target/p109/before/bench`, built at beae6fe2 with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` (untracked; rebuild if gone).
- Before timing: bane `--fights 5 --threads 1` 3.12 s and 3.04 s wall (load about 3.8). Ticket 035 measured 18.99 s, before the 036 cache.
- Left: user runs the wizard; read `assets/109-profile/before/*.json.gz` and write the top functions; check string-id compares; build to `target/p109/after/bench`; user runs the same wizard again; after timing, equality pass, canary, tests.
