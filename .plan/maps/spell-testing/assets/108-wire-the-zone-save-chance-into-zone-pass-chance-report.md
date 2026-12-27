# Wire the zone save chance into zone pass chance: decision report

All decisions were made by the implementer (main thread) unless noted. The ticket is a task, so no grilling subagent ran.

1. Which saves count. Options: every zone save the creature faces, or only those that would land the escaped condition again. Choice: only the same condition, because a damage-only save does not undo an escape.
2. What "before its next turn" covers. Choice: the rest of this turn (its own end_turn), every other caster's source moments, and its own next start_turn, since that fires before it acts. One firing per spell per turn, and the record already set this turn is respected (ADR 0025).
3. Gates. Choice: read the engine's own gates (membership, `pick`, `hold`, trait-aura skips) through a new `query::acts_on`, and `turns` for caster-turn moments. Save chance uses the planner's `save_success` on the freed state, and `save_skips` for type and target limits.
4. Rules epoch. Choice: raise the `zones` feature epoch only (ADR 0036). No policy version bump, no rules vintage step, since live play never calls `choose_escape`.
5. Engine version 0.1.109 to 0.1.110.
6. Baseline. 34 of 587 spell lift rows went stale and were regenerated. Curve rows and the spell panel did not move. `bench baseline verify --sample 40` passed.

Known limits (in ADR 0025): a different condition that would also spoil the plan is not counted, nor a creature newly entering, nor a zone or its concentration ending first.

## Audit

Council round 1, two seats (GPT out of Copilot credits): APPROVE, Claude 8, Gemini 8. Declined minors:

- Claude: the `source_turn + 1` offset for later turns was not confirmable from the diff. It matches `fire_source_turn`, which raises the counter at each caster turn start.
- Gemini: two same-spell zones with different moments could dedupe in another order than the engine. Zones of one spell come from one entry, and no entry with two zones lands a condition with an escape.
- Gemini: a trait aura with `immunity_after_success` due on two turns multiplies both saves, though passing the first grants immunity. No shipped stat block aura lands an escapable condition. Worth a fix if one appears.
