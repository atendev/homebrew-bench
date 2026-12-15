---
id: 092
title: Batch policy for summons
type: task
mode: AFK
status: closed
blocked_by: [091]
claimed: false
---

## Question

Build the batch policy for summons from 081: a commanded summon scores its plans by the ADR 0012 rules, the caster's command Bonus Action is scored as the expected damage its summons deal if commanded against the Dodge they take if not, a summon cast is valued as expected damage per round over the buff horizon (soak unvalued, recorded in ADR 0012 as a known bias), and a new concentration spell counts the summons it would dismiss as lost value. Policy version bump.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Baselines move only in version fields. No baseline regen.

## Resolution

Built in `bench-core/src/tactics.rs` and `batch.rs`; policy v14, ADR 0012 "Summons" paragraph, CHANGELOG, batch-mode reference.

- **Command Bonus Action** (`command_plan`): scored as the sum of each uncommanded `bonus_action` summon's best Action plan damage if commanded on a fresh turn, against a Dodge worth 0 (the engine gives Dodge no effect). It competes in `Section::Bonus` through `pick_best`.
- **Summon cast** (`summon_plan`): a cast whose effects are all `summon` has no targets. Value = per-round damage of one hypothetical commanded summon x count (max 10) x weighted rounds (buff horizon cut to rounds left, concentration keep, first round safe). Soak, control and healing unvalued (known bias, in the ADR). `{calc}` counts left unbound give no plan.
- **Dismissal** (`plan_for` wraps `plan_for_inner`): a concentration cast while the caster holds summons of its current concentration subtracts their commanded per-round damage x the same weighted rounds, as negative survival, with a `dismisses N summons` reason. Recasting the same summon over its own scores no better than nothing, so `pick_best` bars it.
- **Dodge in batch** (`take_turn`): an uncommanded `bonus_action` summon takes a logged Dodge instead of the no-op fallback.
- **Version**: `POLICY_VERSION` 13 -> 14. The three baselines changed only in `policy_version` and the derived `policy` hash (recomputed from `tactics::fingerprint`); no regeneration. No engine version bump (batch policy only, and parallel tickets 079/111 touch versions).
- Council: single Claude seat (Gemini seat hung past 10 minutes and was cancelled, GPT out of quota). Round 1 DISAPPROVE 7 (command plan untested through take_turn: fixed with a test; two minors fixed or rebutted), round 2 APPROVE 9.

Timing: wall 25m, active 24m, user 0s, wait 45s, blocked 0s | implement 20m, audit 3m (1 round) | tools 98 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 142k | cost $3.20 sonnet-5-5 + $0.02 haiku-5-5
