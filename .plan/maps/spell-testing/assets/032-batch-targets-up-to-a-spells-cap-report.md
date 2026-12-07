# Decision report: Batch targets up to a spell's cap

Grilling ticket, resolved in auto mode. The main thread ran `grilling` and `domain-modeling`, wrote the questions with recommendations, and a Sonnet grilling subagent decided them over two rounds. The council audited the resolution. Facts behind the questions came from `bench-core/src/tactics.rs` (planners at 734, 885, 1078, 1174), `data/spells/effects.json` and the standard party blocks.

## Decisions

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| Q1 | Should batch pass more than one id to a capped spell? | fill up to the cap; keep one id and record the undervaluing | Fill up to the cap at the cast level | Grilling subagent, accepting the recommendation |
| Q2 | Which plans fill? | every batch plan on both sides; only the tested caster's swapped spell | Every batch plan, through the one tactics policy (ADR 0012) | Grilling subagent, accepting |
| Q3 | Who gets the extra ids? | the per-planner rules below, or a change | `plan_for`: next ranked opponents with value above 0, kill bonus per target. `modifier_plan`: next best bearers with value above 0, today's tie order, cost once. `heal_plan`: revive fills with downed allies of positive revived threat; heal keeps its trigger, then fills with allies missing HP by HP restored. No padding with zero-value targets | Grilling subagent, accepting, and adding that a target the spell can't affect is skipped |
| Q3+ | Does the planner pick a higher slot to raise the cap? | raise the slot; keep today's slot choice | Keep today's slot choice; upcast rows fill to their own cap | Grilling subagent's own addition |
| Q4 | Homebrew abilities mixing an Attack with an open effect? | keep one id as a known limit; fill and value the attack on the first id only | Keep one id, recorded as a known limit (no SRD entry mixes them) | Grilling subagent, accepting |
| Q5 | Uncapped spells? | keep one id; fill some other way | Keep one id | Grilling subagent, accepting |
| Q6 | Gate and versioning? | policy bump with no flag; a `settings.*` flag | No flag; `POLICY_VERSION` 5 to 6; regenerate curve, panel and spell baseline | Grilling subagent, accepting |
| Q7 | Records? | amend ADR 0023; new ADR 0024 | Amend ADR 0023 with a "Batch fill" section; no glossary change | Grilling subagent, accepting |
| Q8 | Where does the planner read the cap? | the engine helper the refusal uses; its own reading | `TargetCount::of` over `engine::cast_effects` at the plan's cast level, with a no-refusal test over every capped SRD spell at base and upcast levels | Grilling subagent, accepting |
| Q9 | Log and report? | reason names targets and adds a mean-ids diagnostic; reason only | Both: the reason names each target and "n of cap"; the lift diagnostic adds mean ids per cast, diagnostic only | Grilling subagent, accepting |
| Q10 | Build shape? | one build ticket with regeneration; split regeneration out | One ticket. In place of a row-equality check, the build reports mean ids per cast for each capped SRD spell and explains any fill below the cap | Grilling subagent, accepting with that change |

## Surfaced tickets

- Build batch target fill (build, blocked by none).

## Audit

COUNCIL APPROVE at round 2 (auto, full): claude 8, gemini 9, gpt 9.

- Round 1: gpt APPROVE 9; claude APPROVE 8 with one minor; gemini DISAPPROVE 6 with three blocking and two minor problems.
- Fixed after round 1: the revive branch now spills leftover cap into injured active allies (gemini); heal plans sum each target's survival term and gain no cost term (gemini); hold-person, hold-monster and invisibility were wrongly listed as curve movers and now are not, since their base cap is 1 (gemini); the no-refusal test now covers only spells the planners can plan today (gemini); every extra heal target must restore more than 0 HP (claude).
- Round 2 went to all three seats at once, with the confirming seats sent alongside the dissenter to stay inside the context limit.

## Declined minor problems

- `plan_for`'s first target can still be a legal 0-value opponent (gemini, round 1). Changing the first pick would change every single-target plan, which is outside this ticket. Extra targets skip 0-value creatures.
- "The build confirms whether reason strings reach any fingerprint" leaves the answer open (claude, round 2). The policy version bump regenerates every baseline either way, so the answer does not change the build's work.
