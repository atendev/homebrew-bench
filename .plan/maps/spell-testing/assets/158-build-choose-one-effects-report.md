# Decision report: Build choose-one effects

Audit: APPROVE in round 2, single-mode (opus; Gemini and Copilot were out of quota). Claude seat 8, then 9. No problems declined.

## Build decisions (implementer)

| Question | Choice | Other option |
| --- | --- | --- |
| How an ability with a choice is validated and planned | Expand it into one ordinary variant per option (`effect::variants`, `splice`) and reuse the existing checks and planner | Teach every check and valuation about `choose_one` |
| Where the picked option lives while an action resolves | A field on the encounter state that is never stored; the lasting copy is on `StepRequest::Action` | A parameter through every resolve function |
| A choice that is an area's effect | Each option holds exactly one effect, refused otherwise | Let an area hold a list |
| A choice reached from a trait | Refused, along with reactions and legendary actions: no live use could name the option | Only the places 117 listed |
| Where the reaction-spell refusal sits | At spell load, as the ticket says | `check_block_casts` |
| A batch pre-cast | `ready` refuses it, shared with live mode; batch `prepare` now calls `check_block_casts` on monster and party | A separate batch check |
| Saves and held requests made before the spell had a choice | Take the first option (Blinded), which the old entry applied | A migration setting |
| `RULES_EPOCH` | Not bumped. Curve 0 stale of 6,820, panel current, `baseline verify --sample 25` passed on 75 rows | Bump and regenerate everything |
| Regen | Only the 8 Blindness/Deafness lift rows; their values did not change, only fingerprints | |

## Audit round 1 (claude seat), all fixed

1. No batch pre-cast test: added one.
2. The ADR 0005 sentence on `ends_on_damage` named the wrong side: corrected.
3. The remaining Blindness/Deafness clause still said "Blinded": now "the chosen condition". This restamped the 8 rows.

## Gates

The commit question was skipped (auto mode, child of the master). CI was not run; the master runs it on the merged batch.
