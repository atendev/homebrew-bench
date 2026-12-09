---
id: 064
title: Build shared-pool counter pricing
type: task
mode: AFK
status: open
blocked_by: [066]
claimed: true
---

## Question

Build the decision from [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): a counter from a per-day pool shared with a reserve-priced reaction also pays a use cost equal to the reaction reserve (policy v9).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 051 first ("The rule", "Fallback", "Acceptance yardstick", "Records"), then its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md) and the evidence file [../assets/051-counter-ab-evidence.md](../assets/051-counter-ab-evidence.md).
- Edit `decide_counter` and the reason line. Bump the policy to v9 and the engine version. ADR 0019 gets the "as built" bullet 051 describes.
- Acceptance is the same-engine A/B yardstick in 051, with the gated rule first and the ungated fallback if it misses. If the fallback also misses, stop and surface a grilling ticket on counter pricing instead of tuning a constant.
- This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063). [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) waits for it because both edit `decide_counter` and the policy version.
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Stopped

The A/B yardstick missed after the fallback. See [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md) and [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md). Not resolved; branch t3/shared-pool-counter-pricing-auto holds the gated build, tests green.

## Resolution

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3A63737091-d8d5-4147-a69d-687ead28757a%3Adelegate-task%3Ab09c8237-2bbc-49f3-b646-49b06e833203 | branch t3/shared-pool-counter-pricing-auto
