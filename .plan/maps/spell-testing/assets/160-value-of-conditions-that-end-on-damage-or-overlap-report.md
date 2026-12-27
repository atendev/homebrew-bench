# Decision report: Value of conditions that end on damage or overlap

Auto mode, one grilling round. The main thread wrote the questions and recommendations; a sonnet grilling subagent decided. The Resolution in the [ticket](../tickets/160-value-of-conditions-that-end-on-damage-or-overlap.md) holds the full rules. Design only: no code, cargo run or regen.

## Decisions

| # | Question | Options | Decision |
|---|---|---|---|
| 1 | Discount `ends_on_damage` in every plan? | A yes; B keep the choice-variant stopgap | A |
| 2 | One rule for both triggers? | A hold chance `exp(-N(1-q))`; B binary for one, separate for the other; C flat factor | A. `q^N` rejected: 0 for any N when q is 0 |
| 3 | Whose damage counts? | as written | Able creatures of the actor's side that act before the target's next turn, the actor excluded |
| 4 | Do they hit this target? | A likely action, split by focused or not; B `concentration_keep`'s action choice | A. B counts area spells an ally would not cast |
| 5 | A cast that catches every able opponent? | A known bias; B plan-level correction | A |
| 6 | Overlap within one roll? | A Poisoned and Frightened only; B highest one; C groups by mechanism | B |
| 7 | Conditions already carried? | same condition only (today); highest carried factor, any source | Highest carried factor, any source |
| 8 | Separate rolls in one use? | sum; union | Still summed, known bias |
| 9 | Timed modifiers with a trigger? | discount; none | None |
| 10 | Turn-end repeat saves? | discount; none | None: they roll after the turn that is counted |
| 11 | Sleeper hit bonus, and allies waking a held creature? | here; known limits | Known limits; the second becomes a grilling ticket |
| 12 | Records and rollout? | as written | Policy v19, ADR 0012 paragraph, glossary term, one build sharing a wide regen |

The subagent accepted every recommendation. It added: remove `wakes_at_once`, keep the nesting guard, test the lone-target case, and confirm live mode does not use the planner. The main thread adopted all four and checked the last (see Evidence). The main thread added the `save_count_value` note and the Charmed case of "focused".

## Evidence

- Sum and stopgap: `bench-core/src/tactics/value.rs`, `wakes_at_once` (line 30), the `SavingThrow` and `Condition` arms of `effect_value`, `save_count_value` (line 180). Factors: `condition_factor`, `bench-core/src/tactics/read.rs:261`.
- Ranking by threat: `ranked_opponents_keeping`, `bench-core/src/tactics.rs:614`. Threat 0 for a creature that cannot act, and no control counted: `threat_unnested`, `bench-core/src/tactics/threat.rs`.
- Expected hits as damage over damage per hit: `concentration_keep`, `threat.rs:97`. Initiative walk: `acts_before_opponents`, same file.
- Entries: `data/spells/effects.json`. `ends_on_damage` is on `sleep` and `hypnotic-pattern` only, plus the incubus fixture. No list holds both Poisoned and Frightened.
- Party: `data/party/standard/standard-caster-01.json` carries `sleep`; `standard-caster-05.json` also carries `hypnotic-pattern`.
- Live mode: `grep tactics` over `bench-core/src/live*` finds nothing.
- Policy version in every fingerprint: ADR 0033 and ADR 0036.

## Worked numbers

These are arithmetic, not measurements. Target threat 20, chance to fail 0.6.

| Case | Today | New |
|---|---|---|
| Sleep, another able opponent, no ally area | 24.0 | 12.0 |
| Sleep, lone target, N = 2.5 before its turn | 24.0 | 1.0 |
| Sleep, lone target, no ally before its turn | 24.0 | 12.0 |
| Hideous Laughter, lone target, N = 2.5, repeat save fails 0.36 of the time (0.6 squared, for Advantage) | 15.0 | 2.4 |

One ally with a single 65% attack: the formula gives 0.52 for `ends_on_damage`, against an exact 0.35.

## Skipped gates

No user interview, commit question or CI, per the master's brief.

## Audit

- Single mode, Claude seat (haiku). Gemini and GPT skipped: no quota.
- Round 1: APPROVE 8, two minor problems, both fixed: the 0.52 against 0.35 error joined the ticket's known biases, and the Hideous Laughter row now names its chance.
- Round 2, confirming: APPROVE 8, two minor notes, both declined below.
- Verdict: COUNCIL APPROVE | round 2 single-mode (haiku) | claude 8 | gemini skipped | gpt skipped.

## Declined minor problems

- The ticket does not derive 0.52. Declined: it is the ticket's own formula with N = 0.65 and `q` = 0.
- N = 2.5 has no source. Declined: it is an example input, and the section says the numbers are arithmetic, not measurements.
