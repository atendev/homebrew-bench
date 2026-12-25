---
id: 219
title: Build the can't-approach rule
type: task
mode: AFK
status: closed
blocked_by: [211]
claimed: false
---

## Question

Build the rule decided in [212](212-frightened-creatures-cant-approach-the-source.md): the engine refuses a willing move into a nearer band to a Frightened condition's `source`, and the batch planner shares the check. Includes the `FearApproach` vintage step, the `frightened` feature epoch, the ADR amendments (0012, 0017, 0035, 0036) and the live skill text (`.agents/skills/homebrew-bench/references/live-mode.md`).

Tests:

- each closer band pair is refused, and each legal move in the decision passes;
- an untargeted move with one source far; two instances with two sources; no source; a dead source; an unseen source;
- the `frightened` feature is detected on a stat block ability (action, trait, aura zone) and on a spell, nested effects included;
- a refused move spends nothing and opens no reaction window; `move_then_attack` is refused;
- a pull still works, and so does the source engaging the creature;
- batch: a melee-only creature goes to the next opponent, stays put against a lone source, and a creature with a ranged attack uses it;
- an encounter below `FearApproach` still allows the move, and replays to the same hashes.

## Notes

- Skills: `tdd`, `domain-modeling`, `code-review`.
- Source: the Resolution of 212 (report: ../assets/212-frightened-creatures-cant-approach-the-source-report.md). The [prototype patch](../assets/212-prototype.patch) is a sketch behind an environment variable, not code to merge.
- Regen ticket, blocked by 211 because both regenerate Fear's row. Never run beside another regen ticket.
- Expected stale: the Fear and Conjure Fey spell-lift rows. If `bench baseline status` names more, stop and ask. Then run `bench baseline verify --sample 40 --threads 4`, and `scripts/slow-tests.sh` if a simulation test was added.

## Resolution

Built as 212 decided. The engine refuses a willing move closer to a Frightened condition's source and the batch planner shares the check, from the `FearApproach` vintage; the `frightened` feature epoch staled only the Fear and Conjure Fey spell-lift rows, which were regenerated and verified. Report: [219 report](../assets/219-build-the-cant-approach-rule-report.md).

Timing: wall 34m, active 33m, user 0s, wait 52s, blocked 0s | implement 20m, audit 11m (2 rounds), fix 2m | tools 79 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 199k | cost $1.86 sonnet-5-6 + $0.02 haiku-5-5
