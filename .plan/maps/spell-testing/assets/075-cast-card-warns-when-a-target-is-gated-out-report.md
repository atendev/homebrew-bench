# Decision report: Cast card warns when a target is gated out (075)

Branch `t3/cast-card-gated-target-warning`, auto-mode child of wayfinder-master. Council auto two-seat: `COUNCIL APPROVE | round 2 | claude 9 | gemini 8 | gpt skipped` (gpt: Copilot credits 18 <= 20).

## Decisions

1. **What "the cast card" can warn about.** Question: the card (`bench spell`) is printed before the user picks targets, so it has no target list. Options: (a) add a `--target` flag to `bench spell`; (b) a static line saying which creature types the cast reaches; (c) with a caster, name every active combatant in the encounter the gate rules out. Choice: (b) and (c), no new flag. Made by the implementer (main thread). Reason: the agent shows the card, then asks for targets; naming the skipped combatants at that point is the warning that helps, and it needs no extra argument. Audit: both seats approved.
2. **When the static line shows.** Only when every effect of the cast at its cast level is a saving throw with a `creature_type_gate` (any other effect still reaches every creature, matching the engine and the planner). The line reads `Reaches only <types> creatures: a target of another type is skipped with a no_effect event and takes no save.` Types are lower-cased, deduplicated across effects. JSON gains `type_limit`.
3. **Who counts as gated out.** Active combatants (not Unconscious, Stable or Dead) other than the caster whose stat-block type the gate rules out. A `Warning:` line names each as `id (type)` and says it would be skipped, not hit. JSON gains `gated_out`. Filled by a separate `flag_gated_out(card, state)` so `card()` and its four test call sites keep their signature; `bench spell` calls it on the encounter path only. The no-encounter path prints the static line only.
4. **One predicate.** `cast_card::rules_out(effects, creature_type)` holds the "every effect is a save the gate leaves the type out of" rule. The batch planner's `type_barred` now calls it instead of its own copy, so the card, the planner and the engine's `SavingThrow::reaches` agree. Behavior-identical: the whole suite, baseline tests included, passes unchanged. `SavingThrow::reaches` and `data/spells/effects.json` were not touched (ticket 074 owns them).
5. **No engine version bump, no regen.** The change is card output only and moves no baseline cell, policy or replay hash. A bump would stale the committed baselines and force a regen the brief forbids, so the engine stays 0.1.76. CHANGELOG records it under Unreleased. The master may still choose to bump at merge.
6. **Docs.** CONTEXT.md's cast card entry, the `live-mode.md` cast-card step (read the `Reaches only` and `Warning:` lines and steer the user to another target) and CHANGELOG.

## Tests (tdd, red then green)

- `cast_card`: Hold Person card carries `type_limit = ["humanoid"]` and the line; Fire Bolt carries neither; `rules_out` true for undead, false for Humanoid (case ignored), false for no effects and for an attack.
- `live`: with the standard caster and Hold Person, a goblin retyped Undead is listed as `goblin-warrior (Undead)`, retyped Humanoid is not, and a Dead one is not.
- Workspace `cargo test`: all green (802 bench-core lib tests plus the CLI, baseline and integration suites).

## Audit

- Round 1: claude APPROVE 8, gemini APPROVE 8. The first gemini dispatch stalled on a human approval for its own `git diff`, so it was cancelled and re-sent with the diff pasted into the brief (a retry, not a round).
- Round 2: claude re-checked the one changed hunk, APPROVE 9, no problems.
- Fixed: claude minor, `types.dedup()` only removed adjacent duplicates; now a `contains` check. Rebutted: claude minor, "no_effect event not shown in the diff"; it is emitted at `engine.rs:865` and asserted by the existing engine test.
- Declined (minor, one seat, gemini): (1) `flag_gated_out` returns early when `type_limit` is `None`, so a degenerate empty gate (`Some([])`) would get no roster warning; the static line and `type_limit` also skip it, and no data entry carries an empty gate. (2) No test of a multi-effect cast or of caster self-exclusion in `flag_gated_out`; the predicate's all-effects rule is covered in `rules_out`'s test.

## Surfaced

None.
