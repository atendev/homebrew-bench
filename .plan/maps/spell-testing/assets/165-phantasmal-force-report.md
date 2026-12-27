# Decision report: Phantasmal Force

Ticket: [165](../tickets/165-phantasmal-force.md). Auto mode. The main thread (MT) wrote the questions and recommendations; a sonnet grilling subagent (GS) decided them in two rounds. No code was written.

| # | Question | Options | Choice | Decided by |
| --- | --- | --- | --- | --- |
| 1 | Model it | yes; agent clause | yes | GS, as recommended |
| 2 | Carrier of the damage | `source_turn_start` modifier; `turn_start`; zone; key on the save; new variant | `source_turn_start` | GS, as recommended |
| 3 | Damage on the cast turn | yes, as the save's damage; no | yes | GS, as recommended |
| 4 | Firing rules | as zones' caster-turn moments | yes, nested use refused | GS, clarified |
| 5 | Where a modifier's escape is legal | any target; turn-start kinds only; dummy condition | turn-start kinds only | GS, against MT's "any target" |
| 6, 15 | What a success ends | one instance; same escape; same source and ability | everything with the same source and `source_ability`; one escape per `on_failure` | GS, round 2 |
| 7 | "The spell ends" | 119's concentration rule; instance only | 119's rule, helper built here | GS, as recommended |
| 8, 16 | When a batch target tries | value of avoided damage against the best plan | yes, survival-weighted | GS, clarified |
| 9 | Caster's valuation | ADR 0028 count; two firings; escape discount | ADR 0028 count, no discount | GS, as recommended |
| 10 | Live command | `--ability <id>`; new command | `--ability` | GS, as recommended |
| 11 | Position and belief text | agent clauses | yes | GS, as recommended |
| 12 | Entry | as in the resolution | yes | GS, as recommended |
| 13 | Records and split | engine, then entry; no new ADR | yes | GS, as recommended |
| 14 | Blocked by 163 and 167 | yes; no | no, but never side by side | GS, round 2, reversing its round 1 |
| 17 | Order at the source's turn start | own modifiers, made modifiers, zones | yes | GS, as recommended |
| 18 | Clause for a passed save | yes; no | no, it is every save-or-nothing spell | GS, as recommended |
| 19 | Tests | list in the resolution | list plus GS's additions | GS, amended |

## Settled by the main thread from the code

- GS asked to record `source_ability` on a condition only beside an escapable modifier. It is already recorded from the `RepeatSaves` vintage on (`bench-core/src/engine/resolve.rs:139`), so nothing changes.
- GS asked for a per-cast id in the matching key. Neither conditions nor modifiers have one, so the over-ending is a recorded known limit.

## Evidence

Fixture chances: [165-chances.py](165-chances.py) over the 341 `data/fixtures/*.json`, using the `investigation` skill entry or else the Intelligence modifier, and the Intelligence save entry or else the modifier.

| DC | Check succeeds | Highest | Cannot succeed | Save fails |
| --- | --- | --- | --- | --- |
| 13 | 34.1% | 75% | 0 | 65.1% |
| 15 | 24.1% | 65% | 0 | 75.1% |
| 17 | 14.5% | 55% | 119 | 84.7% |

## Known limits

- Batch prices one later firing, so long fights undervalue the spell.
- A batch target with a useful attack almost never studies the phantasm.
- The engine assumes the target is always in reach of the phantasm.
- The cast-turn damage is a reading of "on each of your turns".

## Skipped gates

User interview (auto mode), Jev audit (parent ran it), `unslop` on this report, CI and merge (master).

## Audit

Council in auto mode, two seats (gpt skipped: Copilot credits 17, at or under the 20 limit). APPROVE at round 2: claude 8, gemini 8.

Round 1 was claude 8, gemini 8, with six minor problems. Five were fixed: the script is committed, the cast turn is called a reading, concentration ends only when something held by it ended, the target's weights and Hit Point cap are exact, and the 34% is called a plain mean. One was rebutted with the code line (`resolve.rs:139`).

Declined in round 2, all minor and from one seat each:

- The lower check rate among creatures that fail the save has no figure. It follows from the same Intelligence modifier driving both rolls, and no decision uses it.
- The first agent clause doesn't say that the modifier skips the cast turn. The "Cast turn" paragraph does.
- `keep^i` doesn't state its base. It is 1-based: the first firing after the target's turn weighs `keep`, the second `keep^2`.
