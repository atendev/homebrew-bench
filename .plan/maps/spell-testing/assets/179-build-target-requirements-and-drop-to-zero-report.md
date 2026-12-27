# 179 decision report: target requirements and drop to zero

Audit: APPROVE, round 2, Claude seat only (haiku, score 8). Gemini and GPT skipped (no quota).

| Question | Options | Choice | Who | Verdict and why |
| --- | --- | --- | --- | --- |
| Where does the predicate live? | engine only; `rules.rs` | `meets_requirement` and `save_skips` in `rules.rs`, read by engine, planner and cast card | implementer | the ticket asks for one shared predicate |
| Where is the legendary refusal checked? | inside the engine's legendary window; in the live command before the turn ends | live command, against the state before `end-turn` | implementer | batch also runs the legendary window, and an error there would break a fight |
| Empty target list on a condition-only ability | let the engine report it; refuse | refuse | council seat, round 1 | it would spend the use and do nothing |
| Unknown target id | refuse; pass through | pass through, so the engine reports the unknown id | implementer | keeps the existing error |
| Cast card shape | extend `gated_out`; new fields | new `requirements` and `unmet` fields; `unmet` only with `--caster` | implementer | `from_actor` cannot be read without a caster |
| Engine version | keep; bump | 0.1.95 | implementer | repo practice for a build; stales nothing |

Declined minor problems: 1 (the version bump being outside the listed scope).

Known limits:

- The legendary refusal reads the state before the turn ends. A condition landed by an end-of-turn effect or an earlier legendary use in the same `end-turn` can give a false refusal. Splitting is not possible for one window, so the DM records the condition with `bench override`.
- The planner does not foresee a condition an earlier step of the same Multiattack would land (stated in the grilling resolution).

Skipped gates: the runner's confirmation gates (auto mode) and CI (the master runs it).
