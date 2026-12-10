---
id: 072
title: Build engagement on a reaction melee attack
type: task
mode: AFK
status: closed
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

Built as 071 decided. `spell_cast_windows` now drops a spell-cast reaction option whose melee attack can't reach an unengaged caster, through `reaction_melee_cannot_reach` (`bench-core/src/engine.rs`) beside the `within_feet` filter. Engine 0.1.72; policy v10 and the fingerprints stay. Decision report: [../assets/072-build-engagement-on-a-reaction-melee-attack-report.md](../assets/072-build-engagement-on-a-reaction-melee-attack-report.md).

- **Rule.** Melee is an `attack` effect with no range, at the reaction's top level or in the top level of a `cast`'s bound spell. It needs the reactor and caster engaged (either list holds the other), at any reach. Thrown attacks, ranged attacks and `move_then_attack` are never dropped; a mixed option is dropped whole; a reactor with nothing left gets no window.
- **Tests.** Nine new tests and one rewritten: the old test that pinned "resolves with no engagement" now pins the new rule. All workspace tests pass.
- **Baselines.** Panel, curve and spell lift regenerated with `--threads 4`. Only the three `engine_version` lines changed; no win moved in any cell.
- **Records.** ADR 0019 as-built bullet (replaces the known limit and lists the six limits), ADR 0017 Consequences line, CONTEXT.md Reaction trigger entry, live-mode docs line, CHANGELOG.
- **Declined.** A failed spell-book load reads as "no melee" and keeps the option listed. The SRD book is embedded at compile time and a failing book errors every cast first.

Council APPROVE in round 2 (claude 9, gemini skipped on quota with 8 in round 1, gpt 10). Branch `t3/build-reaction-melee-auto-mode`.

Timing: wall 50m, active 50m, user 0s, wait 0s, blocked 0s | implement 37m, audit 12m (2 rounds) | tools 76 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 152k | cost $2.28 sonnet-5-5 + $0.02 haiku-5-5
