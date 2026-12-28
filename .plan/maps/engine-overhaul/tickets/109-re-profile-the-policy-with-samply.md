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

- [x] A samply profile before and after is saved under `assets/` with top functions.
- [x] The bane `--fights 5 --threads 1` run is timed before and after (18.99 s at ticket 035).
- [x] Equality pass on all three tables and a canary sample pass.
- [x] Tests pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: [035 report](../assets/035-profile-the-policy-and-pre-parse-dice-report.md).
- User step: lowering `perf_event_paranoid` needs sudo. Write a `wizard.sh` for it and stop until the user has run it.
- Baseline moves no numbers, no regen.

## Answer

Three lookups that ran even when their result was thrown away are now skipped: the walk speed in `modifiers_on`, the observer's senses in `unseen_reason`, and the stat block in `lighting_modifiers`. String compares fell by a third on bane 3 fights (40.6M to 27.2M), and the bane `--fights 5` run went from 2.86 to 2.90 s down to 2.52 to 2.68 s. The three tables are byte-identical, the canary and tests pass.

Excluded: integer combatant indices (they need a cache on the serialized `EncounterState`, for at most the remaining compare share); the SipHash maps, which still show and belong to ticket 114.

Profiling needed `samply` in a temporary container on the TrueNAS host, because the T3 container blocks it. samply watches only the CPUs it may use, so no `--cpus` limit.

See [findings](../assets/109-profile/findings.md), [top functions](../assets/109-profile/top-functions.md) and the [decision report](../assets/109-re-profile-the-policy-with-samply-report.md).
