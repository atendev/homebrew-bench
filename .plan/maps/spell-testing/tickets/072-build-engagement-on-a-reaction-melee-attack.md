---
id: 072
title: Build engagement on a reaction melee attack
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the decision from [Engagement on a reaction melee attack](071-engagement-on-a-reaction-melee-attack.md): `spell_cast_windows` drops a spell-cast reaction whose melee attack can't reach an unengaged caster.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`. Read the Resolution of 071 and its decision report first: [../assets/071-engagement-on-a-reaction-melee-attack-report.md](../assets/071-engagement-on-a-reaction-melee-attack-report.md). They set the shape, what counts as a melee attack, the mixed-option rule and the known limits.
- Lift the ADR 0019 known limit "a melee `attack` effect on a reaction resolves against the caster with no engagement or reach check" and record the known limits 071 lists.
- The engine version moves; the policy version and the fixture-set and party fingerprints stay. No shipped fixture has a spell-cast reaction with a melee attack, so a regeneration should change only `engine_version` lines.
- Acceptance: baselines regenerated with no win change in any cell. This is a regen ticket: do not batch it with the other regen tickets (048, 050, 060).
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Resolution

<Filled in at close: the decision and the reason for it.>
