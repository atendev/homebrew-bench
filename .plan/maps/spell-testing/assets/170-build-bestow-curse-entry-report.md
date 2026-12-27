# 170 decision report: Bestow Curse entry

Built per 120's Resolution in engine 0.1.103. Council: APPROVE in round 3, single mode (haiku seat), score 9. Gemini weekly quota was used up and Copilot had 17 credits.

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Does turn-start damage need `source_spell` for this entry? | Add it; leave it | Leave it. The only `on_turn_start` list in the data is Bestow Curse's, which has a save and a forced Dodge and no damage | implementer, confirmed by the council |
| Agent clauses | Name the limits; none | Two clauses: touch range is not modelled, and level 5+ still holds Concentration | implementer |
| Version | Bump; keep | 0.1.103 with a changelog line | implementer |
| Changelog said "No entry changes" | Fix; decline | Fixed to "No existing entry changes" | council seat |

No minor problems declined.

## Evidence

- `cargo test` passed (1312 `bench-core` lib tests, plus the other binaries).
- Only the 7 Bestow Curse rows were stale. `scripts/regen.sh generate --spells --spell bestow-curse` wrote them, and `baseline verify --sample 12 --table spells` verified 12 of 12.
- Level 3 row: 31 casts, win lift -0.0017. The six upcast rows are `not_measured` because the upcast clause is text only.
- Replayed fights: a failed save took `dodge_curse`, then the turn-start save failed and the Dodge was forced.

## Skipped gates

The runner's requirement and implementation-note confirmations were not asked (auto mode). The commit gate was waived by the master.
