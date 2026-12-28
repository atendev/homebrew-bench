---
id: 166
title: Strike plans prefer a band kill over a higher threat
type: grilling
mode: HITL
blocked_by: []
claimed_by: wfm-spell-testing-master-1798449536
claimed_at: 2026-12-28T09:42:29Z
---

## Question

Should `strike_plan` pass over a sure band kill on a low threat to damage a higher threat above the band? Today it takes about 54 damage off a 250 HP threat and passes over a sure kill on a 90 HP enemy, pinned in `a_strike_takes_a_band_kill_only_when_no_bigger_threat_is_above_the_band`.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [151 Build Hit Point bands](151-build-hit-point-bands.md) (report: ../assets/151-build-hit-point-bands-report.md, Surfaced).

## Answer

Sometimes. A use with a **kill band** (a Hit Point band that holds `dies` or `drop_to_zero`) switches to a lower threat it can kill when that removes more danger than damaging the higher threat would. Every other use keeps today's rule. The user chose this (interview, 2026-12-28).

**Why.** Always hitting the top threat wastes a kill on a nearly equal enemy. Always taking the kill wastes the use on a harmless one. Measured with a temporary probe on the pinned test's setup (enemy A at 250 HP, threat 29.2, takes 54.0; enemy B at 90 HP, killed): hitting A is worth 29.2 x 54 / 250 = 6.3.

| B's sword | B's threat | Today | New rule |
| --- | --- | --- | --- |
| 1d4 | 1.9 | A | A |
| 1d12 | 4.9 | A | A |
| 2d12 | 9.8 | A | B |
| 4d12 | 19.5 | A | B |

**The rule.**

1. A use can **band-kill** a target when, as planned on that target, the parts it picks reach a kill band the target's current Hit Points fit, and no ward on the target stops the kill.
2. Find today's pick: the first usable target by threat. If the use can band-kill it, keep it. Otherwise the candidates are the other usable targets the use can band-kill.
3. The danger a use removes from a target is `threat x min(expected damage, Hit Points) / Hit Points + control`, and never more than `threat`. Hit Points include temporary ones, as `hit_points` counts them. Expected damage is the whole use's, already scaled by the chance of a failed save, so an uncertain kill counts by its chance.
4. Take the candidate that removes the most danger if that is strictly more than today's pick removes. On a tie between candidates, the earlier one by threat wins.

A switched plan scores the higher of its own score and the score today's pick would have had. Scores count damage, so a kill on a 30 HP enemy could otherwise score below 54 damage on A, and the actor would drop the use for a weaker action. Its reported expected damage stays that of the target it takes. Only the first target is chosen this way: a use with several targets fills the rest by threat as now.

**Excluded.** Any strike finishing off a weak enemy (it changes targeting in nearly every fight). Bands that do something other than kill, such as Nightmare or Power Word Stun. Holding a kill for a later turn. Switching only on a certain kill, which would never let the Slaying Bow switch.

**Known limits.** A Multiattack adds its other attacks' damage to the chance-scaled kill before the Hit Point cap, as the planner does today. So the Solar's swords plus bow can count as a sure kill on an enemy near 90 HP though the bow's save can be passed. Marks, hold chances and Restrained still assume the actor goes for its top threat, so they misjudge a turn where the kill switches target.

### Follow-up work for the master to open

**Build the kill band target choice** (task, blocked by nothing). Skills: `tdd`, `code-review`.

- Implement the rule in `strike_plan` (`bench-core/src/tactics/plan.rs`). Each target is weighed with the footing and movement its own plan would use. The reason text says when a kill beat a higher threat.
- Tests: the table above, replacing the pinned test `a_strike_takes_a_band_kill_only_when_no_bigger_threat_is_above_the_band`; a save that can be passed scales the kill; a warded target is no candidate, and a warded top threat inside the band is not kept over an unwarded kill that removes more; a killable top threat is kept; a `drop_to_zero` band counts; control counts and the total stops at `threat`; a switch to a low Hit Point enemy does not make the actor drop the use for another action it beat before; a Multiattack whose picks kill without the band does not switch; an unreachable killable target does not switch; an ordinary attack beside a 5 HP enemy still goes at the top threat.
- Add a `kill_bands` feature to `RULES` at epoch 1, detected from a band holding `dies` or `drop_to_zero` (ADR 0036). No `POLICY_VERSION`, `RULES_EPOCH` or vintage step: only batch fights with such an ability can move, and no live command calls the planner.
- Record the rule and the known limits in ADR 0012, and the feature in ADR 0036.
- Baselines: rows with Power Word Kill (standard casters 17 to 20) or the Solar go stale, and so do rows with Divine Word, whose outcomes cannot move (it is planned as an area). If ticket 223's full regen has not run, land this first, block 223 on it, and skip a regen here. Otherwise regenerate the stale rows only, then run `bench baseline verify --sample 40 --threads 4`. Name any test that reads committed rows and fails until then.

Decisions: [166 report](../assets/166-strike-plans-prefer-a-band-kill-over-a-higher-threat-report.md).
