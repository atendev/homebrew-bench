# 125 research: batch tactics policy and spell casting

Read-only. Source: bench-core/src/tactics.rs (policy), bench-core/src/batch.rs (driver). ADRs 0012, 0019, 0026, 0027.

## 1. Scoring, buff horizon, modifier valuation

- Turn loop: batch.rs:950-975 `take_turn` runs sections Action, Bonus, Extra; each calls `tactics::choose` (tactics.rs:223).
- `choose` builds candidates per ability via `plan_for` (tactics.rs:1078) -> `plan_for_inner` (tactics.rs:1089), which dispatches to `summon_plan` (853), `zone_plan` (889), `heal_plan` (1512), `modifier_plan` (1284) and damage via `effect_value` (1753).
- Buff horizon: `BUFF_HORIZON = 2` (tactics.rs:33). `horizon(duration)` at tactics.rs:2814-2820 gives Rounds(n) min 2, UntilEndOfNextTurn 1, Concentration/Permanent 2. Cut to `h = min(2, rounds_left)`; `rounds_left` at tactics.rs:716 is opponents' HP over the side's per-round damage.
- Valuation: `bearer_value` (1374) -> `modifier_term` (1421). AC +n = attack damage x AC_POINT_VALUE x n; save advantage = save damage x 0.3; attack-roll bonus = threat x AC_POINT_VALUE x n; `attacks_against` disadvantage (1466) = incoming attack damage x AC_POINT_VALUE x ATTACK_DISADVANTAGE_POINTS.
- Concentration keep `k`: `concentration_keep` (tactics.rs:750). Rounds counted are the ADR 0012 sum with `k^(i-f)`; `f` depends on initiative order (ADR 0012 "Buffs" paragraph).
- Target choice in `modifier_plan` (1284-1310): candidates are actor, allies, and opponents with threat; `buff_score` picks the best bearer, ties to the actor. Cost is 1.0 if limited, times `weights.resource_cost`.

## 2. Resource cost and slot level

- Cost: `is_limited` (tactics.rs:2484) is true for any slot-level cast or limited usage. The price is `1.0 x weights.resource_cost` (tactics.rs:1308, 1711, 876), and `resource_cost` defaults to 0.0 (tactics.rs:80). Slots are free in batch by default.
- No slot reserve on the action path. Reserve exists only for reactions: `reaction_reserve` (tactics.rs:2061), counter rule `p x V > reserve + use + cost` (tactics.rs:2272-2293, ADR 0019).
- Slot level is not chosen by the policy. `cast_slot` (tactics.rs:2489-2497) reads the level declared on the Cast effect, or the spell's own level when `slot_level` is None. Gap: no code path picks a lower or higher slot. Counter casts set level from the window (tactics.rs:2371).

## 3. Bonus action and summons

- Separate step: `choose(.., Section::Bonus)` (tactics.rs:223-262) uses `block.bonus_actions`, returns None when `bonus_action_used`, and appends `command_plan` (1024) for the Bonus section (tactics.rs:257-258).
- Summon command gate: `choose` returns None while a BonusAction-command summon is not yet commanded (tactics.rs:229-231).
- Summons scored by `summon_plan` (853): per-round damage x count x `summon_rounds` (845), with `k` only when concentration.
- Bonus Disengage is folded into the action plan (tactics.rs:576-600), not a standalone plan (ADR 0012).

## 4. Concentration

- `breaks_own_concentration` (tactics.rs:801-815): a new concentration cast is refused (plan_for_inner returns None, tactics.rs:1094) when the caster already holds a modifier or an opponent condition from its own concentration. Refusal, not valuation.
- Summons lost to a new concentration cast are valued: `dismissal_cost` (~tactics.rs:1000-1020) sums their per-round damage over the horizon; `plan_for` (1078-1087) subtracts it from survival and logs "dismisses N summons".
- Gap: a dropped buff or zone from the old concentration is not subtracted as a loss. Zones with concentration are blocked by duplicate check (tactics.rs:891), not priced.

## 5. Expected hits helper

- `incoming_rolls(reactor, kind)` (tactics.rs:2086): expected hits/damage a combatant takes from opponents' rolls. Used by `attacks()` in `modifier_term` (tactics.rs:1422) for `attacks_against`.
- Lower level: `roll_value` (tactics.rs:2103), `hit_chance` (1838), `hit_average` (2183). `concentration_keep` (759) uses `roll_value` with `Rolls::Attacks(AttackFilter::Any)`.

## 6. Policy version

- `POLICY_ID = "homebrew-bench.tactics"` (tactics.rs:21), `POLICY_VERSION = 15` (tactics.rs:23).
- Read by fingerprint (tactics.rs:118), baseline.rs:160, batch.rs:646 and batch.rs:1222 (log header). Test pinned at tactics.rs:4204.
- Bumps are manual, in feature commits: 8b19023 (v15, zone valuation), 457a0e6 (v14, summons), e63306c (v9), 884eed3 (v10), a7e4d80 (v3). ADR 0012 is amended per version.

## Open gaps

- Slot-level choice: no code found that picks a slot level.
- Lost buffs from an old concentration spell are not valued; the policy refuses the cast instead.
- `dismissal_cost` line range is approximate (not read in full).
