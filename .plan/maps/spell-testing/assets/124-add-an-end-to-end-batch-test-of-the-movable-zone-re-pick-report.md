# 124 decision report

Branch `t3/movable-zone-repick-e2e-test`. Test only; no engine change, no baseline regen.

## Decisions

1. **Where the test lives.** Options: a unit test in `batch.rs` (private `take_turn`), or an integration test over the public `replay_fight`. Chose `bench-core/tests/movable_zone_repick.rs` over `replay_fight`: it runs a whole seeded fight and reads the log, so it is end to end. Main thread.
2. **Fixture.** An ogre with 2000 hp, slots and a `cast` action for a homebrew `pack` zone (`move: with_caster`), against level 1 "dummies": no actions, walk 0. Walk 0 stops them leaving a placed zone by moving; no actions stops them breaking the caster's concentration. Main thread.
3. **Re-pick and zone_move test.** Two frail dummies and one sturdy, slashing-resistant dummy. The cast picks the frail pair; once a zone save wounds one, its damage caps at its hit points and the third outranks it. Asserts: one cast, first `follows ogre` line in a later round than the cast, newcomer fires `enter` once, a dropped member logs `leaves the zone`, and every `follows` line is followed by `DECISION ogre` (the re-pick runs at turn start). Mutation check: disabling `move_zones` fails it.
4. **Stable roster test.** Three identical dummies, small cube (count 2): no `follows` line over six rounds, members fire `end_turn` every round, the third never joins. It passes with re-pick disabled, so it shows no spurious `zone_move`, not tie-keeping itself.
5. **Tie-keep.** A fight cannot reach the explicit keep tie-break (the hp-fraction key already favours wounded members), so I added a unit test in `engine/tests/zones.rs`: two equal ogres, count 1, the member stays over the lower id; one hp lower flips it. Mutation check: dropping the keep key fails it. Main thread.
6. **No engine defect found.** The 1-hp member dropped by the re-pick and re-added when a better target fell is correct behaviour.

## Audit

Council auto, two seats (gpt skipped: Copilot credits 18 <= 20). Round 1: claude 8 APPROVE, gemini 8 APPROVE, gpt skipped. Declined minors:
- Gemini: the stable-roster test never exercises keep-current. Accepted and the test renamed to say only what it shows.
- Stable-roster test passes with re-pick off: disclosed; the unit test pins tie-keep.
- "Second turn" checked as round after the cast, not exact turn: the caster acts once a round and the engine's `movable` gate (`source_turn >= 2`) is already unit tested in `zones.rs`.

## Verification

`nice -n 19 cargo test -p bench-core`: 948 lib + integration tests pass, 2 new integration, 1 new unit.
