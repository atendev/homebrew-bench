---
id: 029
title: Caster-anchored end-of-turn durations
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

"Until the end of your next turn" on another creature has no unit, so intake writes `rounds: 1` and flags it as one turn short. Does the duration vocabulary gain the unit?

Decide:

- Whether the vocabulary gains a caster-anchored end-of-turn unit, and its name
- How it relates to the source-anchored `rounds: N` and `until_end_of_next_turn`
- Which existing entries (SRD and intake guidance) switch to it

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Rounds per round for spell durations](015-rounds-per-round-for-spell-durations.md) and [Build rounds per round](020-build-rounds-per-round.md).
- [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md): the vocabulary is closed, so a new unit is a deliberate change.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

Yes. The vocabulary gains two source-anchored durations, `until_end_of_source_next_turn` and its stored form `until_end_of_source_turn`, ungated. No SRD entry switches. The intake guidance for spells and for monster import does.

- **Why a unit.** `rounds: 1` ends when the source starts its next turn, so it drops the source's own next turn. That is the turn in which a caster uses its own debuff, such as Advantage against the target or a lowered AC or save. Spell lift for such a homebrew spell reads low, and in live play the effect ends before the caster can act on it. Widening `rounds` with an edge field was rejected because saves, the schema and every `rounds` reader depend on its shipped shape.
- **Name.** The word is "source", not "caster" or "your". Monster abilities share the vocabulary, the engine field is `source`, and the Round duration term already says "the creature that applied it". The name mirrors `until_end_of_next_turn`, so the pair reads as bearer against source.
- **Meaning.** `until_end_of_source_next_turn` ends when its source's next turn ends. A source turn already under way when it lands does not count. So a spell cast on the caster's own turn lasts through the caster's following turn. A reaction cast on an enemy's turn lasts through the caster's coming turn. At the source's turn start it becomes `until_end_of_source_turn`, which ends when that turn ends. A downed source skipped in the order still counts, as it does for `rounds`. Its passing slot converts the effect and ends it in one step.
- **Stored form.** `until_end_of_source_turn` is also open to homebrew for "until the end of your turn" said of another creature. This mirrors `until_end_of_turn`. A state has to serialize the stored form anyway, so an internal-only variant would save nothing.
- **No source.** When the source is None or not in the initiative order, both variants run on the round clock, as `rounds: 1` does, and end once `round >= started_round + 1`. A source that is gone never gets its next turn, so that turn's start and end are the same moment, and the two source units stay one family. The fallback also covers a source that leaves the order after its effect converted.
- **Gate.** None. No save from before the build can hold the new variants, and every new encounter sets `settings.round_durations` anyway. The fallback and the source count run even when `long_durations` and `round_durations` are both false.
- **The three units.** `rounds: N` ends when the source starts its Nth turn after the effect landed. `until_end_of_source_next_turn` ends when the source's next turn ends. `until_end_of_next_turn` ends when the bearer's next turn ends. On an effect a creature puts on itself, the source and bearer units give the same result.
- **Intake rule.** Choose by who the text names. "Your", "the caster's", or the using creature's name ("the dragon's") means a source unit. "Its" or "the target's", said of the bearer, means the bearer unit. In `spell-intake.md`, "until the end of your next turn" becomes `until_end_of_source_next_turn` with no flag, and "until the end of your turn" said of another creature becomes `until_end_of_source_turn`. The "one turn short" sentence goes. `batch-mode.md` (monster import) gets the same mapping. Homebrew files users have already written keep their flagged `rounds: 1`, and their notes flag tells the reviewer. Nothing is migrated.
- **SRD entries.** None switch. Every SRD text that runs "until the end of the caster's next turn" is an agent clause because its effect has no modifier target or terrain: Guiding Bolt (Advantage against), Chill Touch (no healing), Starry Wisp (light and no Invisible) and Ice Storm (terrain). A later ticket that adds those targets uses the new unit. Ray of Frost stays `until_end_of_next_turn`. Its text says "until the start of your next turn", which is `rounds: 1` and not this unit. For a Speed change the two give the same result, and a data change would move old-save refolds. No curve, panel or spell baseline moves.
- **Tactics.** The horizon is 1 for `until_end_of_source_next_turn` and 0 for `until_end_of_source_turn`, each as an explicit match arm. The policy stays v5 because no existing input changes its horizon.
- **Version.** Under ADR 0005's additive-variant exception (as with ticket 066), `schema_version` stays 1. The engine version bumps as on every build. An older binary that fails to parse a newer save or entry is expected.
- **Surfaced.** One build ticket, "Build source-anchored end-of-turn durations" (task, AFK, blocks nothing). It covers the two variants and their schema export, the source-keyed conversion and expiry, the downed-source pass, the round-clock fallback, the tactics horizons, the cast-card wording ("until the end of the caster's next turn", "until the end of the caster's turn"), a CONTEXT.md term, an ADR 0005 paragraph, the `spell-intake.md` and `batch-mode.md` lines, and the CHANGELOG and engine version. It must cover every `Duration` match, including the `decrement_durations` arms, `expire_long_durations` (whose early return and `Rounds`-only `lapsed` must widen), `start_of_turn`, `end_of_turn` (which keys on the bearer, so the new expiry keys on `source` and returns its ended modifiers for `on_end`), and the tactics horizon. Required tests:
  1. A downed source's skipped slot converts and ends the new unit in one pass, next to a `rounds: 1` from the same source.
  2. A self cast (bearer is the source) landed on the caster's own turn lasts through the caster's following turn.
  3. A reaction cast on an enemy's turn ends at the end of the caster's coming turn.
  4. `on_end` effects fire when either new unit ends.
  5. The `started_round + 1` fallback covers both variants, on modifiers and conditions, with both settings false, and when the source leaves the order after conversion.
  6. The tactics horizon names both variants with no catch-all.
  7. `until_end_of_source_turn` landed on the source's own turn ends at that turn's end.
  8. A source downed during its own turn after conversion still ends the effect at that turn's end. The stored form also ends in a later downed pass.
  9. The active creature in `passed` only converts. Its real turn end ends the effect.
  10. A condition with the new unit converts and ends through the same paths as a modifier, the downed pass included.
  11. An encounter state holding both variants survives a serde round trip and a refold, and the spell schema export lists them.

Decided in auto mode by one grilling subagent over two rounds and thirteen questions. It accepted every recommendation. In Q7 it changed the pronoun rule to a referent rule, because in monster text "its" often means the monster. It added the build catches listed above.

Timing: wall 7m, active 6m, user 0s, wait 1m, blocked 0s | grill 4m, audit 2m (1 round) | tools 49 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 133k | cost $2.14 opus-5-5 + $0.01 haiku-5-5 + $0.22 sonnet-5-5
