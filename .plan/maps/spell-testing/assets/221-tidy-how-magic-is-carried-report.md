# Ticket 221: decisions

| Question | Options | Choice | By |
|---|---|---|---|
| How a condition or modifier saves its magic | `true` for a spell and `"other"` otherwise; keep `true` for both and guess from `source_spell` on load; a vintage step | `true`/`"other"` under the old key: stores the kind, old spell saves unchanged | agent |
| How the repeat ability states its magic | a skipped `repeats_spell` field; a new ability kind | the field | agent |
| Form of the planner value | a new `Scored` (caster, magic); put the actor in `Footing` | `Scored`, since `Footing` is built without an actor | agent |

## Audit

Council APPROVE in round 2. claude (claude-opus-5-6) 8, gemini (gemini-4-neon) 8. gpt skipped: 17 Copilot credits left.

- claude, blocking in round 1, rebutted and downgraded: non-spell magic saved as `"other"` breaks replay of saves from 0.1.115 to 0.1.120. Now recorded in ADR 0035.
- claude, minor, declined: an old `true` from a non-spell ability loads as a spell's. It matters only against `spell_attacks_miss`, and telling them apart needs the removed guess.
- gemini, minor, fixed: `BuffOutlook::new` takes `Scored`.

The council was the review gate; the separate `code-review` skill in the ticket's notes was not run.
