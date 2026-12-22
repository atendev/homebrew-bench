# 077 Policy tests go through choose: decision report

Partial run: two whole topic files finished (`forced_moves.rs`, `teleports.rs`); the rest are surfaced to a follow-up ticket. Test count stays 195, all pass. `scripts/slow-tests.sh`: no test over 10 s.

## Exact-float rule applied
A score stays exact only when it is a structural zero (nothing to value: a pull, a ranged target, an unengaged teleport) or when two plans share one computed quantity (the same control at every range or either engagement list). A proportion that was an exact formula (`0.25 x threat`, `SHORT_DISPLACEMENT_SHARE x threat`) is a choice detail, not a contract: it became an ordering assertion (`35 ft push > 10 ft push`; slowed target `0 < score < fast`) or a ratio with a 1e-9 tolerance (hit chance). The 0.0 zeros kept exact are marked in the ticket.

## Decisions
- Helper `lone_effect_plan` / `control_of` (tests.rs): the ogre's only action carries one effect; `choose` returns the plan. Replaces `forced_move_control` and `shove`, which built `Ctx` (main thread; audit: approved).
- `teleport_value` now reads `choose`'s plan survival; it returns 0 when `choose` returns no plan.
- Delayed-effects cast test: retargeted to the plan's `expected_damage`. The second path, `cast_value` (Counterspell valuation), is private and belongs to the counters/buffs files; the test is renamed and the follow-up carries it.
- `b` also given ranged attacks in the ranged-target test: `choose` picks the ogre's best target, so a melee-only `b` would carry the score.
- Parry-hold test: the knife stays an Action and Misty Step moves to Bonus so the reserve is real; the test chooses in `Section::Bonus`. (Council round 1 found the first rewrite vacuous.)
- Avoided-damage test pins the plan's text to the reactor's own `expected` value from `decide_reaction`.
- `horizon` test in forced_moves.rs still calls a private pure function (`horizon`): kept, it has no state to build.
- Mutation checks: zeroing the teleport share fails 3 teleport tests; setting the push share to 1.0 fails 2 forced_moves tests.

## Audit
Round 1: claude 7 (DISAPPROVE), gemini 6 (DISAPPROVE); all blocking items fixed or rebutted. Round 2: claude 8, gemini 8, both APPROVE. Declined minors: scraping "expected N" from the reaction reason (the reason is the only public carrier of the value); redundant `teleport_value == plan.survival` line kept as a cheap cross-check; `cast_value` coverage left to the follow-up.
Seats: claude + gemini (GPT skipped: Copilot credits 17 <= 20).
