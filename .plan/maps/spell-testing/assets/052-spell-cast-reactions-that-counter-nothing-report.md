# Spell-cast reactions that counter nothing: decision report

## Outcome

Batch values a spell-cast reaction's non-counter effects (`E`) alongside its counter (`p × V`), and picks the offered reaction with the highest net `S − (reserve + use + cost)` instead of the cheapest one. Policy v10, built by a new ticket blocked by Build shared-pool counter pricing. Design only; no engine code changed in this ticket.

Grilling ran in auto mode: the main thread wrote questions, options and recommendations; one sonnet grilling subagent answered in two rounds. Council: APPROVE in round 3, claude 8, gemini 9, gpt 9 (full three-seat auto mode).

## Facts the decisions rest on

- `decide_counter` (`bench-core/src/tactics.rs:1797`) picks the cheapest offered reaction, then takes it when `p × V > reserve + cost`. `counter_chance` takes a product over `counter_spell` effects, so a reaction with none has p = 0.
- `spell_cast_countered` (`bench-core/src/engine.rs:1116`) resolves a taken reaction with the caster as its only target, then commits the held cast unless it was countered. Nothing checks that the caster is still up.
- `ReactionDecider::Policy` (`bench-core/src/reaction.rs:94`) is the only caller of `decide_reaction`; live mode queues human answers, so this policy never runs in live.
- ADR 0019 already reads the spell-cast trigger's "within 60 feet" as any combatant; the trigger has no distance filter.
- No shipped fixture (Mage, Archmage, Lich) has a non-counter spell-cast reaction.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | Value a non-counter spell-cast reaction at all? | Value its effects; keep p = 0 with a report warning; refuse at load | Value its effects. Refusal blocks legal homebrew (a Mage-Slayer-style attack); p = 0 leaves every such batch number silently low. | main thread recommended, grilling subagent accepted |
| 2 | How to value it? | `S = p × V + E` with E from `effect_value` per resolved target; separate Opportunity-Attack-style rule; damage only | `S = p × V + E`, E scored per target the engine resolves (caster; reactor for self effects), no new constant. A Counterspell with a rider adds both. | main thread, accepted with the per-target precision from the grilling subagent |
| 3 | Which offered reaction? | Highest net with cheapest tie-break; cheapest-first skipping S = 0; cheapest among those that pass | Highest net `S − (reserve + use + cost)`, take when above 0, ties by today's cheapest key. Fixes the hiding bug; all-counter fixtures keep today's pick. Single best option, never a sum. | main thread, accepted |
| 4 | Credit E for stopping the cast when the reaction downs the caster? | No, cast lands; yes, add V × P(drop) and change the engine | No. A reaction comes after its trigger unless it says otherwise, so the cast landing is right. The reaction-before-commit order is a known limit in ADR 0019. | main thread, accepted |
| 5 | Reach and legality of a reaction attack | E follows the engine's legality rule; ignore reach | A reaction the engine would refuse is dropped before scoring, through one legality predicate the engine and the policy share. Scoring it 0 was not enough: a refused reaction makes `resolve_action` error, `spell_cast_countered` propagates it, and the batch fight fails. | main thread, accepted; sharpened after the gemini seat's round-1 blocking problem |
| 5a | A worthless cast (V ≤ 0) | Keep the early return that holds the whole window; zero only the counter term | Zero only `p × V`, so a reaction with E > 0 is still priced against it; a pure counter still holds. | gemini seat (round 1, blocking), fixed by the main thread |
| 6 | Records and sequencing | Own v10 build blocked by the v9 build; fold into v9 | Own build ticket, policy v10, ADR 0019 "as built" bullet, no new ADR or CONTEXT term. Folding in would muddy 051's A/B yardstick. | main thread, accepted; grilling subagent added three tests (limited option pays cost and use; equal-S counters keep today's pick; `cast` reaction targets) |
| 7 | Live mode | Touch live; batch only | Batch only, by construction. | grilling subagent raised, main thread confirmed from code |
| 8 | Melee reaction attack on an unengaged caster | Build confirms engine behaviour and surfaces an engine ticket if it resolves; policy-side check now | Build confirms; no policy-side check; if the engine resolves it, record the limit and surface an engine grilling ticket. | main thread, accepted |
| 9 | Distance-gated triggers ("within 5 feet") | Surface a grilling ticket and record the limit; existing limit only; refuse at load | Surface Distance on spell-cast triggers and record the overstatement in ADR 0019's new bullet. The loader cannot read prose, so it cannot refuse. | main thread, accepted |
| 10 | A reaction whose effect is a `cast` | Score bound spell effects via `bound_cast_effects` | Accepted; its slot or usage pays `cost` and `use`, with a unit test that the bound effects target the caster as the engine does. | main thread, accepted with a test from the grilling subagent |
| 11 | The "unmeasured" report warning | Keep; drop | Drop: every such reaction is now measured. | main thread, accepted |

## Audit

- Round 1: claude APPROVE 8 (two minor), gemini DISAPPROVE 6 (two blocking, two minor), gpt APPROVE 9.
- Fixes after round 1: refused reactions dropped through a shared legality predicate (a refused reaction errors the batch fight); the `value <= 0` early return zeroes only `p × V`; tie-break text says equal net, not equal S; the unevidenced "self effects land on the reactor" claim replaced by a build check and test. The claude seat's legality point was fixed by the same change.
- Round 2: gemini APPROVE 8, one minor (net and the cheapest key can disagree for counters with different `use`), fixed: net decides, the key only breaks exact ties, and no fixture has two spell-cast options (checked: one each in lich, archmage, mage).
- Round 3 (confirming, all seats): claude APPROVE 8, gemini APPROVE 9, gpt APPROVE 9.

Declined minor problems:

1. claude (rounds 1 and 3): distance-gated reactions stay overstated. Disclosed as a known limit and surfaced as Distance on spell-cast triggers; fixing it here would widen the ticket past its question.
2. claude (round 3): the Lich control "must be empty" while version fields move. Every engine and policy bump moves `engine_version` and the policy version in every baseline; the control is on win cells, as in 051's yardstick and 034's build.

## Surfaced tickets

- **Build spell-cast reaction effect pricing** (task, build). Blocked by Build shared-pool counter pricing and Spell-cast reactions that counter nothing.
- **Distance on spell-cast triggers** (grilling). Blocked by Spell-cast reactions that counter nothing. Batch overstates distance-gated homebrew spell-cast reactions until it is decided: should the trigger gain an engagement filter, or should intake flag it?

## Gates

Repo rules define no ticket loop, so the runner's rules applied. The Jev audit and the commit question were skipped under the master's brief; CI was skipped and left to the master.
