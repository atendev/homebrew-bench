# 064 decision report

Status: built, yardstick passes with the gated rule (no fallback). Branch `t3/shared-pool-counter-pricing-build-2`, engine 0.1.67, policy v9. Numbers are in [064-counter-ab-evidence.md](064-counter-ab-evidence.md).

## What was built

- `decide_counter` charges a `use` cost equal to the reaction reserve when the counter spends a use from a per-day pool shared with a reserve-priced reaction and the pool would hold fewer uses after the counter than the fight has rounds left (the shorter of the reactor's and the caster's rounds left). A counter-only pool and an unlimited counter pay none. The reason line always shows `use`.
- The spell-cast window carries the casting ability as `origin`. `cast_value` returns `(value, redo)`: a heal on a downed ally is valued at one round of the revived ally, not the planner's 2 ×, when the caster can cast the same ability again (ready after its use is spent, before its slot is). The reason line adds `revive 1 round` when that applied. The party planner's own heal scoring is unchanged.
- ADR 0019 as-built bullet, CHANGELOG, `batch-mode.md`, regenerated `curve.json`, `spell-panel.json`, `spell-lift.json`.
- This session: `WindowTrigger::SpellCast.origin` is `#[serde(skip)]`; the batch test for a countered party cast fights at level 2.

## Decisions

1. **Gate semantics.** Question: what "shared with a reserve-priced reaction" means in code. Choice: another reaction in the block with the same per-day group, a hit trigger and a positive AC bonus (the filter `reaction_reserve` uses). By: implementer. Audit: see Audit.
2. **Rounds-left comparison.** Choice: `(uses left - 1) < min(rounds_left(reactor), rounds_left(caster))`, unrounded, as 051 states. By: implementer.
3. **Fallback.** The first gated build missed the yardstick (Archmage levels 6 to 8 by 74, 67, 37 wins over the bound). The ungated rule measured the same, so the use charge was not the cause: the Archmage's counters were Cure Wounds revives valued at 2 × the revived threat. Resolved by the merged revive decision (ticket 066) built here as the 1× redo rule, not by a constant. After it, the gated rule passes every cell and the fallback was not needed.
4. **Cast origin on the window.** Question: how the counter knows the caster can redo the spell. Choice: the window carries the casting ability as `origin`, set in the action loop and restored; nested actions keep the outer origin. By: implementer (from 066).
5. **Redo gate.** Choice: the 1× value applies only when `ability_ready` says the caster can cast it again; legendary casts keep 2×. By: implementer (from 066).
6. **Origin not serialized.** Question: the held window now stored `origin`, which changed the state hash of every saved prompt, so the 0.1.60 save in `pre-srd-clauses.json` diverged at command 0. Options: `#[serde(skip)]`; leave the field out of `game_hash`; re-record the fixture. Choice: `#[serde(skip)]`. Why: the engine rebuilds a held window on replay, and the origin is read only by the policy decider, never by a user's answer to a stored prompt, so nothing is lost and no save changes. By: implementer. Not chosen: re-recording the fixture, which would hide a real compatibility break.
7. **Countered-cast test.** Question: under v9 the Mage at level 5 counters nothing in 20 fights. Choice: fight at level 2, which counters in 13 of 40 fights, rather than change policy. Probe over levels 1 to 12 at 40 fights: 12, 13, 2 counters at levels 1 to 3, none from level 4 up. By: implementer.

## Results

Same seed 20261102, 1000 fights, counters-on minus counters-off party wins: Mage levels 2 to 4: -3, +3, -7. Archmage levels 5 to 9, 11, 12: +3, +17, -6, +21, +7, +18, +14. All inside the 30-win bound. Counters-on equals the revive A/B's variant A exactly (Mage 53, 548, 816; Archmage 317, 447, 530, 823), so the revive rule, not the use charge, closed the Archmage gap; the use charge still prices the Mage's pool.

Baselines: the curve moves 3 of 341 fixtures (Mage 7 cells, Archmage 15, Lich 1), the spell panel 3 of 9 levels, the spell lift table 85 rows in 45 spells.

## Lich control: met per 066

051 called the Lich the control with an empty baseline diff. Ticket 066 superseded that line for this build. Its Resolution, "Build" paragraph, says: "The Lich control changes: the revive value reaches unlimited counters, so its baseline may move. The build reports the Lich's baseline diff; if any Lich cell moves, it runs the same A/B for the Lich at those levels against the same 30-win bound." One Lich cell moved (level 16, 3 to 4 wins of 100), so the Lich A/B ran at levels 15 to 17 and reads -2, +5, -57. The yardstick's bound is one-sided (counters-on at most 30 above counters-off), so all three are inside it. **Control met per 066 (Lich cell moved, A/B in bound).** The wayfinder master ruled this reading in the pickup brief for this build; the ticket Resolution records it.

Seed caveat. Isolated with `bench batch --seed 20261102` and `paralyzing-touch` ignored: with the use charge off the Lich reads the same (1, 7, 31 wins at levels 15 to 17); with the one-round revive rule off it reads 1, 8, 31. These standalone-seed runs are not the curve's per-fixture seeds, so they show the mechanism and not the curve cell's exact direction (this run moves 8 to 7, the curve 3 to 4). The use charge never touches the Lich; the revive rule is the only variant tested that moves it, so it is the likely cause of the curve cell. A rerun on the curve's own seeds was not done. Evidence: [064-counter-ab-evidence.md](064-counter-ab-evidence.md), "Lich cell attribution".

## Audit

Council, full three-seat auto mode, four rounds. Round 1: gemini 8 APPROVE, gpt 6 and claude 6 DISAPPROVE (the Lich control was not empty). Round 2: gemini 8 and gpt 9 APPROVE, claude 6 (control line needed a ruling). Round 3: gemini 9 APPROVE, claude 6 (report overclaimed the Lich cause; fixed with the seed caveat in c600962). Round 4, after the master's ruling that the control is met per 066: claude 8, gemini 8, gpt 8, all APPROVE. Round 4 minor problems were fixed, not declined: the evidence file's Lich cause wording (gemini, gpt), the "master ruled" attribution, "only variant tested" (claude), the stale branch name (claude, gemini). Minor problems declined across all rounds: none.
