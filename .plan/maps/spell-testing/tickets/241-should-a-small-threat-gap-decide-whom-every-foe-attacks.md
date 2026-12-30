---
id: 241
title: Should a small threat gap decide whom every foe attacks?
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T14:22:15Z
---

## Question

Against four giant apes at level 11 the striker's threat is 30.2 and the caster's 30.0, so a strong level 6 spell turns all four apes onto the caster. Should a small threat gap decide whom every foe attacks? Cover both sides and monster testing, keep leaving it alone as an option, and first measure how far rating labels move from reruns alone.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [238](238-should-a-spells-lift-include-the-attacks-its-caster-draws.md) (report: ../assets/238-should-a-spells-lift-include-the-attacks-its-caster-draws-report.md).

## Answer

Yes: the target rule stays as it is, on both sides. A creature in batch attacks the opponent with the highest threat however small the lead. No engine, data, epoch or vintage change, and no regen. All choices were made in auto mode. Measurements: [241 report](../assets/241-should-a-small-threat-gap-decide-whom-every-foe-attacks-report.md).

1. **No margin** (decided in auto mode). Three trial rules treated everyone within 10% of the top threat as tied. None moved mean win lift by more than 0.004 across 141 spell rows. Only one helped the giant ape case much (mean lift there -0.23 to -0.14), and it did so by sending the apes at the caster in the control fights too, whose win rate fell from 0.65 to 0.50. Any margin moves the cliff to its own edge, and adopting one makes the spell table and the curve stale.
2. **Noise from reruns** (decided in auto mode). New dice alone changed 98 and 123 of 983 above, level or below labels, so the 94 that ticket 238 saw is no larger than rerun noise. Hiding the spell reused the same dice, so its effect is small, not zero. No label went from above to below. The percentile is rougher: 59 and 63 of 139 moved by 10 points or more. The spell report guide now says to lean on the labels.
3. **Both sides and monster testing** (decided in auto mode). Foes face a gap above 0 and up to 10% in 20% of main actions in spell tests and 14% in monster tests. The party almost never does, because it mostly faces identical copies. In monster testing the trial rules changed 7 to 18 of 341 headline verdicts, against 63 to 78 from new dice alone.
4. **When to reopen** (decided in auto mode). All three must hold: leaving one monster out moves a row's win lift by more than 0.05, the cause is a target flip on a threat gap of 10% or less, and it is not the level 11 giant ape group. No committed row leans on one monster today, though new dice alone made one or two of the 141 rows do so, which is why the cause must be traced as well. A batch fight with a mixed monster group also reopens it.

Excluded: a margin with ties to immediate damage, to the most wounded, or shared out among the attackers; more fights or a new report line for spells; and a new ADR.

Outside this map, for the user: about a fifth of monster verdicts (63 to 78 of 341) change on new dice alone.

Recorded in ADR 0012 (target priority), ADR 0020 (drawn attacks) and the spell batch reference of the `homebrew-bench` skill. `CONTEXT.md` needed no change.
