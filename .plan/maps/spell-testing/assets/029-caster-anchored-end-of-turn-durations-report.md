# Decision report: Caster-anchored end-of-turn durations (029)

Grilling ticket, resolved in auto mode. The main thread wrote the questions, options and recommendations. One grilling subagent (sonnet) answered over two rounds and 13 questions. A three-seat council audited the resolution. No engine code was written.

| # | Question | Options | Choice | Made by | Audit |
| --- | --- | --- | --- | --- | --- |
| Q1 | Does the vocabulary gain the unit? | (a) new source-anchored end-of-turn unit; (b) keep `rounds: 1` with the inferred flag; (c) add an edge field to `rounds` | (a). `rounds: 1` drops the source's own next turn, which is the turn a caster uses its own debuff in, so lift reads low and live play ends the effect too soon. (c) would change a shipped shape | Main thread recommended, grilling subagent accepted | Approved |
| Q2 | Name | (a) `until_end_of_source_next_turn`; (b) `until_end_of_casters_next_turn`; (c) `until_end_of_your_next_turn` | (a). Monster abilities share the vocabulary, the engine field is `source`, and the name mirrors `until_end_of_next_turn` | Main thread, accepted | Approved |
| Q3 | Meaning and count | (a) ends at the end of the source's next turn, a source turn under way does not count, a downed source's slot counts; (b) a turn under way counts | (a). The subagent noted that `start_of_turn` runs only for the active creature, so a downed source needs its own convert-and-end pass | Main thread, accepted with a build catch | Approved |
| Q4 | Stored form | (a) `until_end_of_source_turn`, also open to homebrew for "until the end of your turn" on another creature; (b) internal-only variant; (c) a flag | (a). It mirrors `until_end_of_turn`, and a state has to serialize the stored form anyway. Its expiry keys on `source`, not the bearer | Main thread, accepted | Approved |
| Q5 | Fallback with no source in the order | (a) round clock as `rounds: 1` (`started_round + 1`); (b) `started_round + 2`; (c) the bearer's next turn end | (a). A source that is gone has no next turn, so that turn's start and end are the same moment. The subagent added that `expire_long_durations` returns early and matches only `Rounds`, so it must widen | Main thread, accepted with a build catch | Approved |
| Q6 | Gate | (a) ungated; (b) behind `settings.round_durations` | (a). No older save can hold the variant, and new encounters always set the flag | Main thread, accepted | Approved |
| Q7 | Intake rule | (a) choose by the text's pronoun; (b) prefer the bearer unit on self effects | (a), reworded as a referent rule: "your", "the caster's" or the using creature's name means a source unit, and "its" or "the target's" said of the bearer means the bearer unit. In monster text, "its" often means the monster | Grilling subagent amended | Approved |
| Q8 | Which SRD entries switch | (a) none, and Ray of Frost stays as it is; (b) switch Ray of Frost to `rounds: 1`; (c) also add the missing modifier targets | (a). Guiding Bolt, Chill Touch, Starry Wisp and Ice Storm are agent clauses whose effects have no modifier target. Ray of Frost's text is "start of your next turn", and a data change would move old-save refolds. No curve, panel or baseline moves | Main thread, accepted | Approved |
| Q9 | Intake guidance | (a) `spell-intake.md` and `batch-mode.md`, with no migration of user files; (b) `spell-intake.md` only | (a). The vocabulary is shared, and monster riders have the same gap | Main thread, accepted | Approved |
| Q10 | Tactics and policy | (a) horizon 1 and 0, as explicit arms, with policy v5; (b) bump to v6 | (a). No existing input changes | Main thread, accepted | Approved |
| Q11 | Build shape | (a) one build ticket; (b) separate engine and docs tickets | (a). The subagent asked that the ticket name every `Duration` match arm | Main thread, accepted | Approved |
| Q12 | Schema and save version | (a) `schema_version` stays 1 under ADR 0005's additive-variant exception; (b) bump to 2 | (a). No loader checks `schema_version` | Main thread, accepted | Approved |
| Q13 | Build checks | (a) seven required tests; (b) amend the list | (b). The subagent added tests 8 to 11: a source downed after conversion, the active creature converting only, conditions, and the serde round trip with a refold and the schema export | Grilling subagent amended | Approved |

## Audit

COUNCIL APPROVE, round 1, auto (full): claude 8, gemini 8, gpt 9. The main thread declined three minor problems, each raised by one seat. Fixing any of them would have made the approvals stale:

1. Claude seat: the claim that spell lift reads low has no measurement behind it. Declined. It follows from the mechanism: the effect is gone for the caster's own turn. Lift can only be measured once the unit is built.
2. Gemini seat: on a self effect, the bearer and source units are not always equal. When the creature is downed and skipped, the bearer unit pauses, and outside the initiative order it has no round-clock fallback. The source unit ends in both cases. Declined for the decision, because the intake rule picks by referent and does not rely on the two being equal. The build ticket should word the CONTEXT.md term as "the same while the creature takes its turns".
3. Gemini seat: `start_next_turn` runs the `passed` loop only inside `if state.settings.round_durations` (bench-core/src/engine.rs:2002), so the downed-source pass would stay gated unless it moves outside that check. No required test covers the downed pass with `round_durations` false. Declined for the decision because it is a build detail. Carry it into the build ticket as a twelfth required test: the downed-source pass ends the new unit with `round_durations` false.

## Surfaced

- Build source-anchored end-of-turn durations | task (AFK) | blocked by nothing. Its scope and its 11 required tests are in the Resolution of [Caster-anchored end-of-turn durations](../tickets/029-caster-anchored-end-of-turn-durations.md). Also add declined problems 2 and 3 above: the CONTEXT.md wording, and test 12 with the `passed` loop moved out of the `round_durations` guard.
