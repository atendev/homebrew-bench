---
id: 047
title: Build source-anchored end-of-turn durations
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the two source-anchored durations decided in [Caster-anchored end-of-turn durations](029-caster-anchored-end-of-turn-durations.md): `until_end_of_source_next_turn` and its stored form `until_end_of_source_turn`, ungated.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Meaning.** `until_end_of_source_next_turn` ends when its source's next turn ends. A source turn already under way when it lands does not count. At the source's turn start it becomes `until_end_of_source_turn`, which ends when that turn ends. A downed source skipped in the order still counts, as for `rounds`, and its passing slot converts the effect and ends it in one step. `until_end_of_source_turn` is also open to homebrew for "until the end of your turn" said of another creature.
- **No source.** When the source is None or not in the initiative order, both variants run on the round clock and end once `round >= started_round + 1`. The fallback also covers a source that leaves the order after conversion.
- **Gate and version.** No gate. The fallback and the source count run even when `long_durations` and `round_durations` are both false. `schema_version` stays 1 under ADR 0005's additive-variant exception. Bump the engine version and add a CHANGELOG entry.
- **Must cover every `Duration` match**, including the `decrement_durations` arms, `expire_long_durations` (whose early return and `Rounds`-only `lapsed` must widen), `start_of_turn`, `end_of_turn` (which keys on the bearer, so the new expiry keys on `source` and returns its ended modifiers for `on_end`), and the tactics horizon (1 for `until_end_of_source_next_turn` and 0 for `until_end_of_source_turn`, each an explicit arm; the policy stays v5). Also the schema export, and the cast-card wording ("until the end of the caster's next turn", "until the end of the caster's turn").
- **Required tests.** (1) A downed source's skipped slot converts and ends the new unit in one pass, next to a `rounds: 1` from the same source. (2) A self cast landed on the caster's own turn lasts through the caster's following turn. (3) A reaction cast on an enemy's turn ends at the end of the caster's coming turn. (4) `on_end` effects fire when either new unit ends. (5) The `started_round + 1` fallback covers both variants, on modifiers and conditions, with both settings false, and when the source leaves the order after conversion. (6) The tactics horizon names both variants with no catch-all. (7) `until_end_of_source_turn` landed on the source's own turn ends at that turn's end. (8) A source downed during its own turn after conversion still ends the effect at that turn's end, and the stored form also ends in a later downed pass. (9) The active creature in `passed` only converts, and its real turn end ends the effect. (10) A condition with the new unit converts and ends through the same paths as a modifier, the downed pass included. (11) An encounter state holding both variants survives a serde round trip and a refold, and the spell schema export lists them.
- **A 12th test and a code move.** A downed-source pass ends the new unit with `round_durations` false. This moves the `passed` loop out of its guard at engine.rs:2002. Add `CONTEXT.md` wording that bearer and source units match on self effects only while the creature takes its turns.
- **Docs.** A `CONTEXT.md` term, an ADR 0005 paragraph, and mapping lines in `spell-intake.md` ("until the end of your next turn" becomes `until_end_of_source_next_turn` with no flag, "until the end of your turn" said of another creature becomes `until_end_of_source_turn`, and the "one turn short" sentence goes) and in `batch-mode.md` for monster import. Choose by who the text names: "your", "the caster's" or the using creature's name means a source unit, and "its" or "the target's" said of the bearer means the bearer unit. No SRD entry switches and nothing is migrated.
- **End-of-turn order.** [Repeat save timing](054-repeat-save-timing.md) decision 5 sets one order at the bearer's turn end: everything that expires goes first, then the repeat saves, then delayed effects land. A source-anchored instance that expires at the bearer's own turn end (a self effect, or one whose source is the bearer) expires with the other expiries, before the bearer's repeat saves, so its `on_end` effects join the same batch ahead of modifiers ended by a save.
- Decision report: [../assets/029-caster-anchored-end-of-turn-durations-report.md](../assets/029-caster-anchored-end-of-turn-durations-report.md).

## Resolution

Built `until_end_of_source_next_turn` and `until_end_of_source_turn` in engine 0.1.64, ungated, with `schema_version` still 1. The council approved in round 1 (claude 8, gemini 8, gpt 9). 716 core tests pass.

- **Engine.** `end_source_turn` ends source-anchored units from the bearer's turn end, from the skipped slots of downed sources, and from the felled-`next` branch. The `passed` loop in `start_next_turn` now runs outside the `round_durations` guard, so a downed source's pass ends the unit with both settings false. The active creature in `passed` only converts. `expire_long_durations` lost its early return and runs both units on the round clock (`round >= started_round + 1`) when the source is None, not in the order, or leaves it after conversion.
- **Tactics.** The horizon has explicit arms, 1 and 0, with no catch-all. The policy version is v8, not v5 as the ticket said.
- **Cast card.** "at the end of the caster's next turn" and "at the end of the caster's turn". Only delayed clocks print.
- **Unchanged on purpose.** `pre_cast::stays` keeps both units, like `until_end_of_next_turn`. `check_delayed` still refuses them as a delay. The three baselines had only their `engine_version` line edited, since no SRD entry uses the units.
- **Tests.** 14 in `source_durations.rs` cover required tests 1-12 and the end-of-turn order (a source expiry runs before the bearer's repeat saves). A `live.rs` `fold` test covers the refold in required test 11.
- **Docs.** A `CONTEXT.md` term and the bearer-or-source rule for self effects, an ADR 0005 paragraph, and mapping lines in `spell-intake.md` and `batch-mode.md`. Nothing is migrated and no SRD entry switches.

Decision report: [../assets/047-build-source-anchored-end-of-turn-durations-report.md](../assets/047-build-source-anchored-end-of-turn-durations-report.md).

Timing: wall 15m, active 14m, user 0s, wait 45s, blocked 0s | implement 9m, audit 4m (1 round) | tools 93 (3 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 140k | cost $2.73 sonnet-5-5 + $0.01 haiku-5-5
