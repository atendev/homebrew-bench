# 022 Counter pricing: decision report

Ticket: [Counter pricing](../tickets/022-counter-pricing.md). Grilling ticket, resolved in auto mode. The main thread wrote the questions, options and recommendations; a sonnet grilling subagent decided (one for rounds 1-2, a fresh one for round 3 after a handoff, briefed with every earlier decision); the council audited. Gate: wayfinder-runner (the repo's AGENTS.md defines no ticket loop). Commit gate skipped per the master's brief (commit every time); CI skipped per the brief.

## Facts the questions rest on (main thread, from the code)

- `decide_counter` (bench-core/src/tactics.rs:1713) counters when `cast_value > reaction_reserve + cost`, cost = `weights.resource_cost` (default 0.0) for a limited counter. No landing chance.
- `reaction_reserve` (tactics.rs:1534) prices only this round's hit-trigger reaction, not later Shields lost from a shared pool.
- `rounds_left` (tactics.rs:612) counts the current round and falls back to `BUFF_HORIZON` (2.0) when the side deals no damage, so it is never 0.
- A counter lands only when the caster fails a Constitution save against the reactor's spell save DC (ADR 0019).
- `decide_hit` (tactics.rs:1666) takes Shield whenever it turns a hit into a miss.
- `weights.resource_cost` applies to every limited ability on both sides; `--assume policy.weights.<w>=<n>` sets it per run (bench/src/main.rs:352, batch.rs:338).
- Ticket 111: the Mage got easier after counters landed (66 to 78 party wins of 100 at level 3).

## Decisions

| # | Question | Options | Choice | By | Notes |
| --- | --- | --- | --- | --- | --- |
| Q1 | What a limited counter costs | (a) raise global `resource_cost`; (b) authored per-entry price; (c) derived pool cost for later Shields lost from a shared pool, plus today's reserve; (d) leave, known limit | (c), as recommended; superseded by Q15 and Q17 | grilling subagent | (a) moves every limited ability on the curve; (b) is an arbitrary number; (d) keeps the bug. Final price: landing chance plus today's reserve and weight cost |
| Q2 | Weight the denied value by the chance the counter lands | yes / no | yes, as recommended | grilling subagent | reaction and use are spent either way; uses `save_success` |
| Q3 | Should a counter value buffs | (a) same build; (b) keep zero, known limit; (c) separate later ticket | (c), against the recommendation of (a) | grilling subagent | keeps the pricing regeneration diff clean; becomes "Counters value buffs" |
| Q4 | Who sets `resource_cost` | unchanged user standing assumption, default 0 | as recommended | grilling subagent | no stat block carries a price (the round-1 note on a derived pool cost lapsed with Q15) |
| Q5 | How the price reads in the curve and in lift | curve via Mage, Archmage, Lich cells only; lift with no new term | as recommended | grilling subagent | wording revised by Q18: a tested counter on the party caster is priced like a monster's |
| Q6 | Regeneration | POLICY_VERSION 5 to 6, regenerate curve, panel, spell baseline in the build | as recommended | grilling subagent | |
| Q7 | A "countered" count in the lift per-cast diagnostic | (a) same build; (b) separate ticket; (c) no | (b), as recommended | grilling subagent | changes report and table schema, not the policy |
| Q8 | Pool cost formula | (a) S × min(1, R/u); (b) step S if u ≤ R; (c) S whenever shared | (a), as recommended; withdrawn by Q15 | grilling subagent | council round 1 (gemini) found it counted Shield twice and that its R guards could never trigger |
| Q9 | What counts as the pool | per_day group, own usage count, or one slot level; actions sharing a slot level not priced | as recommended; retired by Q16 | grilling subagent | nothing left to attach it to once the pool term was dropped |
| Q10 | Should Shield pay for counters it denies later | yes / no | no, as recommended | grilling subagent | a hit is certain, a later cast may not come; folded into one known limit by Q16 |
| Q11 | Full test and reason line | `p × V > reserve + pool + weight cost`, every term logged | as recommended; amended in round 3 to `p × V > reserve + weight cost` | grilling subagent | the subagent made the amendment to match Q15 |
| Q12 | Where it is recorded | ADR 0019 "as built" bullet and CONTEXT.md (Reaction reserve) in the build; the round-1 "Pool cost" glossary term lapsed with Q15 | as recommended | grilling subagent | this ticket edits neither |
| Q13 | Acceptance for the Mage | report v5 and pre-counter numbers at levels 2 to 4, no numeric gate, follow-up ticket instead of tuning | as recommended | grilling subagent | |
| Q14 | Ticket order | pricing build, then diagnostic, then buffs | as recommended, with the subagent's ordering of the two blocked tickets | grilling subagent | the diagnostic needs no policy bump so it goes first; buffs bump the policy again |
| Q15 | The pool term, after council round 1 | (a) drop it, record the later-counter opportunity and the (1−q) run-dry case as known limits; (b) corrected term (1−q) × S × clamp(L·q − (u−1), 0, 1); (c) price later counters from the enemy's best ready leveled cast | (a), as recommended | grilling subagent (round 3) | the reserve already prices this round's Shield, so a pool term counts it twice; (b) is about 0 for the Mage's 3/day pool; (c) is speculative |
| Q16 | What happens to Q9, Q10 and the R guards | retire Q9 and the guards, keep "a pool with no uses offers no counter", fold Q10 into one known limit | as recommended | grilling subagent (round 3) | known limit: neither reaction prices the other's later uses |
| Q17 | Does the smaller rule still need a policy bump and regeneration | yes, POLICY_VERSION 5 to 6, regenerate curve, panel, spell baseline / no | yes, as recommended | grilling subagent (round 3) | the landing chance changes counter decisions; reason line `expected 6.2 = 9.5 × 0.65 > reserve 2.0 + cost 0.0` |
| Q18 | Lift wording (gemini minor 3) | state that a party counter is priced like a monster's and drop the slot-level sentence | as recommended | grilling subagent (round 3) | removes the apparent clash with a monster-only known limit |
| Q19 | What the Q13 follow-up says | name the unpriced later-counter opportunity as the likeliest cause | raised and decided by the grilling subagent | grilling subagent (round 3) | so a Mage that still reads easy after v6 is not read as a bug in this rule |

## Surfaced tickets

1. Build counter pricing | task | none
2. Countered casts in the lift diagnostic | task | Build counter pricing
3. Counters value buffs | task | Countered casts in the lift diagnostic

## Audit

Council audit (council-audit, auto mode, full: all three seats sat). Verdict: APPROVE in round 3 of 5. Final scores: claude 8, gemini 8, gpt 8.

- **Round 1** (full draft, pool term included). claude APPROVE 8, one minor: `--assume` unverified. Rebutted by bench/src/main.rs:352 and bench/src/batch.rs:338-342; the seat dropped it in round 3. gpt APPROVE 9, none. gemini DISAPPROVE 6, two blocking problems and one minor:
  1. Blocking: the pool cost on top of the reserve counted Shield twice. Fixed by Q15 (pool term dropped).
  2. Blocking: `rounds_left` counts the current round and falls back to 2.0, so the R guards could never trigger. Fixed by Q16 (no R term left).
  3. Minor: the lift slot-level sentence read as contradicting a known limit. Fixed by Q18.
- **Round 2** (gemini only, the dissenter). APPROVE 8, two minor problems: the Q4 and Q12 notes still named the pool cost. Both fixed in the report's notes. claude and gpt saw these fixes in round 3. gemini's approval was "minor problems only" and the fixes only applied its own two notes, so it was not dispatched again.
- **Round 3** (confirming round, claude and gpt). claude APPROVE 8, gpt APPROVE 8. Three minor problems, all declined:
  1. claude: the resolution never says outright that the slot is not a cost. Declined because the Test bullet prices the slot or use through the weight cost and the reaction through the reserve, and the opening line names both.
  2. claude: the "later Shield valued at this round's worth" limit was dropped without a row. Declined because that limit described the pool term's S. With no pool term, no later Shield is valued, so the limit has nothing to describe.
  3. gpt: "about zero" for the run-dry cost has no calculation. Declined. The arithmetic belongs here and does not change the rule. The Q15 (b) term is (1−q) × S × clamp(L·q − (u−1), 0, 1). With the Mage's u = 3 and L ≤ 2 later rounds, L·q − 2 ≤ 0, so the term is 0. With L = 3, the term peaks at 0.083 × S, at q = 5/6. That is under a tenth of one Shield.

Gate: wayfinder-runner (the repo's AGENTS.md defines no ticket loop). The commit gate's question was skipped and CI was skipped, both per the master's brief.
