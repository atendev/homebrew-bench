---
id: 220
title: Decide whether zone plans look past the buff horizon
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: true
---

## Question

Should the batch planner's zone score count caster turns past `BUFF_HORIZON = 2`, and if so what else must change with it, given that a longer horizon alone makes Storm of Vengeance get cast and lowers the party's win rate?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [213 Why batch never casts Storm of Vengeance](213-why-batch-never-casts-storm-of-vengeance.md) (research: ../assets/213-why-batch-never-casts-research.md, report: ../assets/213-why-batch-never-casts-storm-of-vengeance-report.md).
- `zone_plan` counts turns 1 and 2 only (ADR 0028), so the turn-3 lightning bolts, hail and cold never score.
- Measured with a temporary override inside `zone_plan`: at horizon 3 or 10 Storm of Vengeance is cast 137 times with win lift -5.6% (-8.5 to -2.7). The override changes every zone plan, monsters included, in both spell and control fights.
- Not proven: why casting it loses fights. A likely reason is that the planner overrates the turn-3 bolts against what the caster gives up (Haste, concentration often lost), but no fight was traced.
- No ticket for Earthquake: at horizon 10 it is cast 9 times with a lift whose interval spans 0.

## Resolution

No. `BUFF_HORIZON = 2` stays for zones. Storm of Vengeance stays `never_cast` in batch. In its one row (party level 17, five panel members) no arm where it is cast shows a gain.

The Notes' guess is half right. The planner does overrate the turn 3 bolts, but because it reads concentration as certain to hold (`keep 1.00` in all 138 traced picks). Only 18 of 137 casts reached caster turn 2 and 4 reached turn 3. What the caster gives up is mostly Sunburst or Chain Lightning, not Haste.

- **What must change is the concentration estimate, not the horizon.** `concentration_keep` counts zero for an imported breath weapon when the foe ranks someone else first, against ADR 0012's own rule. Breath ended 86 of the 137 casts.
- **The horizon still stays at 2 once breath counts.** At horizon 3 Storm of Vengeance is then cast 66 times at -1.6% (-3.5 to +0.3). Six other zone spells, over 27 rows, average +1.7% at horizon 2 and +2.0% at 3 with the shipped estimate, and +2.0% and +2.4% with breath counted, with single-row intervals of 1 to 5 points.
- **Look again** only as one question covering buffs, conditions, summons and zones.

ADR 0028 records this. Measurements: [220 research](../assets/220-zone-horizon-research.md). Decisions: [220 report](../assets/220-decide-whether-zone-plans-look-past-the-buff-horizon-report.md).

### Follow-up work for the master to open

1. **Count breath weapons in the concentration estimate** (task).
   - `concentration_keep` (`tactics/threat.rs`) and `events_from` (`tactics/hold.rs`) treat an action as an area save when it has an `area` effect or `prose_area` reads one, through one shared helper. A test for each. The `hold.rs` case was read, not traced, so say whether its behavior changes.
   - Tests on a dragon fixture: a ready breath lowers the keep of a caster the dragon does not rank first, and a spent breath still counts 0.
   - Raise `POLICY_VERSION` (ADR 0036: a tactics change not confined to one feature). No rules vintage step and no `RULES_EPOCH` bump, since only batch policy moves: outside `tactics` itself, the engine reaches it only from `batch.rs`, `batch/fight.rs`, `pre_cast.rs` (batch pre-casts) and the baseline fingerprints, and no live command calls it. This stales every row, so name any test that reads committed rows and fails until the regen.
   - Record control win rates before and after at each party level. A drop whose paired interval excludes 0 gets one attempt at an explanation, then stop and ask. It is a check for a mistake in the fix, not a results gate.
   - Update ADR 0012's keep paragraph with the helper and two known biases: foes that switch to the caster after the cast (38 of 41 stone golem casts ended that way), and a spent breath that recharges before the foe acts. With a temporary horizon 3 override inside `zone_plan` (not shipped), report how many Storm of Vengeance casts still lose concentration to an attack on the caster.
2. **Regenerate the baselines for the concentration estimate** (task, blocked by 1). It is a full regen, which needs the user's say-so.

Timing: wall 20m, active 19m, user 0s, wait 57s, blocked 0s | grill 15m, audit 4m (3 rounds) | tools 77 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 189k | cost $3.36 opus-5-6 + $0.16 sonnet-5-5 + $0.02 haiku-5-5
