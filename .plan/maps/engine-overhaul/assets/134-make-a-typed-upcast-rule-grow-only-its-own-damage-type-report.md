# 134 report: a typed upcast rule grows only its own damage type

The 11 points of [ticket 133](../tickets/133-which-nested-effects-should-an-upcast-rule-grow.md) are built.

## Decisions

All were made by the agent in auto mode.

| Question | Options | Choice |
|---|---|---|
| How the planner gets the vintage | pass it through every tactics function; keep it on the encounter's `SpellBook` | on the `SpellBook` |
| `cast_effects` and `cast_delayed` | keep a current-vintage form beside a `_under` form; always take a vintage | always take a vintage, so the compiler finds every caller |
| Where the cast card gets the vintage | from the caster; its own parameter | its own parameter |

## Checks

- `cargo test` for the whole workspace passed. `cargo clippy --all-targets` shows no more warnings than before the last fix; none were traced to this change.
- `bench baseline status --spells` reports all three tables current.
- No release-binary drive was run: the tests cover the changed paths.

## Audit

COUNCIL APPROVE, round 2: claude (claude-opus-5-6) 9, gemini (gemini-4-neon) 10. The gpt seat was skipped: Copilot credits 17, at or under 20.

Round 1 had the claude seat only, because T3 refused the gemini seat's full-access mode. It found that the cast card with no caster scaled under the current rules. That is fixed.

Declined: separate old-vintage tests for target selection, pre-casts, reactions and the planner. They read the vintage straight from the encounter or its spell book.
