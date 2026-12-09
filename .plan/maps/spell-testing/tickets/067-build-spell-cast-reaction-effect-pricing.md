---
id: 067
title: Build spell-cast reaction effect pricing
type: task
mode: AFK
status: open
blocked_by: [064]
claimed: false
---

## Question

Build the decision from [Spell-cast reactions that counter nothing](052-spell-cast-reactions-that-counter-nothing.md): batch scores each spell-cast reaction as `p × V + E` and takes the option with the best net over reserve, use and cost (policy v10).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 052 first ("The rule", "Build", "Acceptance", "Records"), then its decision report: [../assets/052-spell-cast-reactions-that-counter-nothing-report.md](../assets/052-spell-cast-reactions-that-counter-nothing-report.md).
- Blocked by [Build shared-pool counter pricing](064-build-shared-pool-counter-pricing.md): both edit `decide_counter` and the policy version, and 052's net uses 051's `use` term.
- The build first confirms what the engine does with a melee reaction attack on a caster the reactor is not engaged with, as the Build paragraph of 052 says.
- Acceptance: baselines regenerated with no win change in any cell. This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063, 064).
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Resolution

<Filled in at close: the decision and the reason for it.>
