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

Waiting on the user: one more wizard run (see the wizard in `assets/109-profile/`). It records the before (cd6dff82) and after profiles from `target/p109/{before,after}/bench` (untracked; rebuild with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` if gone).

- Done: the three safe fixes, equality pass, canary, tests, timing. See [findings](../assets/109-profile/findings.md).
- The first run failed because of `--cpus 2` (samply watched only two CPUs) and `record.sh` also profiled the cargo `release/` folder. Both fixed; `record.sh` now rejects an unusable profile. Not tested with real samply.
- Left: after the run, add each profile's top functions to the findings (needs `*.json.gz` and `*.syms.json`), resolve the ticket. The council audit is done (approved, round 1).
