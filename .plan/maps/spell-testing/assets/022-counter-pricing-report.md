# 022 Counter pricing: decision report

Ticket: [Counter pricing](../tickets/022-counter-pricing.md). Grilling ticket, resolved in auto mode. The main thread wrote the questions, options and recommendations; one sonnet grilling subagent decided; the council audited. Gate: wayfinder-runner (the repo's AGENTS.md defines no ticket loop). Commit gate skipped per the master's brief (commit every time); CI skipped per the brief.

## Facts the questions rest on (main thread, from the code)

- `decide_counter` (bench-core/src/tactics.rs:1713) counters when `cast_value > reaction_reserve + cost`, cost = `weights.resource_cost` (default 0.0) for a limited counter. No landing chance.
- `reaction_reserve` (tactics.rs:1534) prices only this round's hit-trigger reaction, not later Shields lost from a shared pool.
- `decide_hit` (tactics.rs:1666) takes Shield whenever it turns a hit into a miss.
- `weights.resource_cost` applies to every limited ability on both sides; `--assume policy.weights.<w>=<n>` sets it per run (bench/src/main.rs:352, batch.rs:338).
- Ticket 111: the Mage got easier after counters landed (66 to 78 party wins of 100 at level 3).

## Decisions

| # | Question | Options | Choice | By | Notes |
| --- | --- | --- | --- | --- | --- |
| Q1 | What a limited counter costs | (a) raise global `resource_cost`; (b) authored per-entry price; (c) derived pool cost for later Shields lost from a shared pool, plus today's reserve; (d) leave, known limit | (c), as recommended | grilling subagent | (a) moves every limited ability on the curve; (b) is an arbitrary number; (d) keeps the bug |
| Q2 | Weight the denied value by the chance the counter lands | yes / no | yes, as recommended | grilling subagent | reaction and use are spent either way; uses `save_success` |
| Q3 | Should a counter value buffs | (a) same build; (b) keep zero, known limit; (c) separate later ticket | (c), against the recommendation of (a) | grilling subagent | keeps the pricing regeneration diff clean; becomes "Counters value buffs" |
| Q4 | Who sets `resource_cost` | unchanged user standing assumption, default 0 | as recommended | grilling subagent | the pool cost is derived and has no setting; no stat block carries a price |
| Q5 | How the price reads in the curve and in lift | curve via Mage, Archmage, Lich cells only; lift with no new term | as recommended | grilling subagent | a tested counter on the party caster has pool cost 0, since no other ability shares its slot level in a lift row |
| Q6 | Regeneration | POLICY_VERSION 5 to 6, regenerate curve, panel, spell baseline in the build | as recommended | grilling subagent | |
| Q7 | A "countered" count in the lift per-cast diagnostic | (a) same build; (b) separate ticket; (c) no | (b), as recommended | grilling subagent | changes report and table schema, not the policy |
| Q8 | Pool cost formula | (a) S × min(1, R/u); (b) step S if u ≤ R; (c) S whenever shared | (a), as recommended | grilling subagent | edge guards added by the subagent: no uses means no counter, R of 0 or unknown means cost 0; a later Shield valued at this round's worth is a known limit |
| Q9 | What counts as the pool | per_day group, own usage count, or one slot level; actions sharing a slot level not priced | as recommended | grilling subagent | known limit; `--assume` is the lever |
| Q10 | Should Shield pay for counters it denies later | yes / no | no, as recommended | grilling subagent | a hit is certain, a later cast may not come; known limit |
| Q11 | Full test and reason line | `p × V > reserve + pool + weight cost`, every term logged | as recommended | grilling subagent | |
| Q12 | Where it is recorded | ADR 0019 "as built" bullet and CONTEXT.md (Reaction reserve, new term Pool cost) in the build | as recommended | grilling subagent | this ticket edits neither |
| Q13 | Acceptance for the Mage | report v5 and pre-counter numbers at levels 2 to 4, no numeric gate, follow-up ticket instead of tuning | as recommended | grilling subagent | |
| Q14 | Ticket order | pricing build, then diagnostic, then buffs | as recommended, with the subagent's ordering of the two blocked tickets | grilling subagent | the diagnostic needs no policy bump so it goes first; buffs bump the policy again |

## Surfaced tickets

1. Build counter pricing | task | none
2. Countered casts in the lift diagnostic | task | Build counter pricing
3. Counters value buffs | task | Countered casts in the lift diagnostic

## Audit

AUDIT_PLACEHOLDER
