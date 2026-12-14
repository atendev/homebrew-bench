# Decision report: 085 Build escape by action

Branch `t3/spell-testing-085-escape-by-action-2`, built on `c48d84e` (the earlier child's `wip:` commit). No engine or batch-policy version bump, no baseline regen.

## Decisions

1. **Shape of the key.** Question: how does `escape` name its DC? Options: only `dc: spell` (ticket 080), or also a fixed number. Choice: `dc` is `spell` or `{fixed: N}`. `spell` is bound to the save DC when the save fails (`bind_escape_dc`) and refused anywhere outside a save's `on_failure`. A fixed DC below 1 is refused. Why: live overrides, tests and later grapples need a DC with no save. Made by: implementer (earlier child), kept by this child. Audit: see verdict below.
2. **Check modifier.** The stat block's `skills` entry (matched case-insensitively) if present, else the raw ability modifier. `best` takes the higher of the two checks. No skill system is added (ticket 080).
3. **Which condition ends.** The step ends the first escapable instance of the named condition (or the first escapable one when none is named) on the actor only. It spends the action on success and on failure. It is refused when the actor cannot act, is not the active combatant, has used its action, or holds nothing escapable.
4. **Batch rule.** `tactics::choose_escape` runs first in the Action section. Value = condition factor × plan value for the next round with the condition removed × check success chance × zone pass chance. It wins only when that value beats the best plan's score. Of several escapable conditions it takes the best one. The plan is `choose`'s result, computed once, so the rule adds no second planning pass for the kept plan.
5. **Zone pass chance.** Stub returning 1.0 until ticket 084 (Build zones) lands. Options: guess a chance now, or stub. Choice: stub, with a surfaced ticket to wire it. Made by: earlier child; this child kept it (no defect found).
6. **Versions.** No engine bump (0.1.77) and no policy bump. Why: baselines are pinned to 0.1.77, no shipped entry uses `escape`, and the master said no regen. The master may bump at merge.
7. **Tests added by this child.** Live: `escape_ends_the_condition_and_undoes_and_replays` (override a condition in, escape, undo, replay matches). CLI: `escape_spends_the_action_to_end_a_held_condition`. Batch: `a_restrained_creature_with_nothing_in_reach_spends_its_action_to_escape` (the assassin loses its crossbow, sits at Near and holds Restrained: the log shows the DECISION line and the success).
8. **Docs.** CHANGELOG entry (no version number), CONTEXT.md term "Escape", ADR 0005 bullet with the known limits, `references/live-mode.md` command line, `references/batch-mode.md` mapping line for intake. No new ADR. No schema file is committed for effects, so none changed.

## Known limits

No ability-check dispositions (Poisoned), no Haste extra-action escape, the zone pass chance is 1.0 until ticket 084.

## Surfaced

Wire the zone save chance into `tactics::zone_pass_chance` (task, blocked by Build zones).

## Audit

COUNCIL APPROVE | round 1 | auto two-seat | claude 8 | gemini 8 | gpt skipped (Copilot credits 18 <= 20).

Declined minor problems, none blocking:

- Claude: `zone_pass_chance` returns 1.0, so the zone factor is not exercised. Declined: a known stub, recorded in ADR 0005 and surfaced as a ticket blocked by 084.
- Claude: `choose_escape` uses `condition_factor` rather than a literal 0.25. Declined: the table gives 0.25 for Restrained, Blinded, Frightened, Poisoned, Prone and Grappled, the same table the rest of the planner uses (`tactics.rs:2414`).
- Claude: `escape()` accepts an escape when no turn is active. Declined: `disengage` has the same check (`engine.rs:431`), so the two steps behave alike.
- Gemini: the reason text prints `+-1` for a negative check modifier (`tactics.rs:320`). Declined: log wording only, no effect on the decision or on any test string. Left for a later cleanup.
