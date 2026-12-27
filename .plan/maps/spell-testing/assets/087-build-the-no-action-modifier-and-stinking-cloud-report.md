# 087 decision report: no-action modifier and Stinking Cloud

Audit: APPROVE at round 3, two seats (claude 8, gemini 8). GPT skipped: Copilot credits 17 <= 20. Auto mode.

## Decisions while building

| Question | Choice | By |
| --- | --- | --- |
| What `actions: none` blocks | Actions, bonus actions, extra action, summon command, Dodge, Disengage, Escape. Not movement, Reactions, concentration or legendary actions | implementer, from ticket 080 |
| Which targets take `none` | reactions, actions, extra_action, see_invisible, extra_damage | implementer |
| When `while` modifiers end | Read as dead once the condition is gone; dropped at turn end | implementer |
| Where 0.75 lives | Plain const `NO_ACTION_FACTOR`, outside `PolicyConstants`; policy stays v18, `RULES_EPOCH` 1, since no older entry uses `actions` or `while` | implementer |
| Regen | Spell baseline: 1 new `stinking-cloud` row, 453 reused | implementer |
| Standalone `actions: none` modifier was worth 0 | Fixed: 0.75 of the bearer's threat per round (gemini, round 1, blocking). No data entry has one, so no outcome moves | gemini seat, main thread |
| Missing tests for bonus action, Reactions, movement, concentration | Added | gemini seat, main thread |

## Declined minor problems

- `is_held` matches condition type and source, not the instance. It takes one source imposing the same condition through two abilities, one without `while`. No entry does that. (gemini)
- The concentration test sets concentration after the gas lands. Only incapacitating conditions break concentration, and Poisoned is not one. (gemini)
- The loader's `none` refusal covers more targets than `actions`. The ticket asks for that, and every shipped entry loads. (claude)
- Dead `while` modifiers stay until turn end. Direct scans of `active_modifiers` match on concentration duration or `source_ability`, which these lack. (claude)
- Re-landing pushes duplicate `while` modifiers. `none` is idempotent. (claude)
- The standalone modifier is still valued on a creature that already cannot act. No shipped entry has one. (claude)

Rebutted: `tactics::choose` suppressing Reactions. `Section` has no reaction variant. (claude)

## Notes

- The shell guard held one `effects.json` rewrite; the user approved it.
- A gassed uncommanded summon's batch Dodge is refused and logs "dodge failed". That is accurate, so it stays.
- Slow tests: none over 10 s.
- Gate used: runner auto mode, commit without asking, no CI, no merge.
