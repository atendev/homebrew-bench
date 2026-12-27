# Decision report: Sunbeam later Lines each turn

Ticket: [123](../tickets/123-sunbeam-later-lines-each-turn.md). Auto mode, design only. No code, data, ADR or CONTEXT change.

## Facts checked

- SRD 2024 Sunbeam (`data/srd/2024/5e-SRD-Spells.json`): concentration up to 1 minute; a Magic action makes a new Line; Blinded lasts until the start of the caster's next turn.
- The entry (`data/spells/effects.json`) is one `area` effect, origin `self_`, around a Con save. Two agent clauses: later Lines, and the mote's sunlight.
- 090 names Sunbeam as an action repeat, and its Build 1 (143) moves the entry. 143 was claimed and in progress, with no commits yet, when this was written.
- `tick_source_rounds` removes a sourced `rounds: 1` condition when its source's turn starts, and `resolve_condition` (`resolve.rs:108`) sets the source to the caster.

## Decisions

The main thread wrote each recommendation; the grilling subagent (sonnet) accepted all four.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Does 090 answer the ticket? | yes, `repeat: "action"`; no, a Sunbeam key | Yes. The text has the action-repeat shape |
| 2 | Blinded across Lines | fresh `rounds: 1` each time; a refresh rule | Fresh. The old one ends before the next Line |
| 3 | Agent clauses | drop the later-Lines one; drop both | Drop one. Sunlight is not modelled |
| 4 | New tickets | none; a Sunbeam build | None. 143 owns the build and its records |

## Gaps the subagent raised

- Does a later Line re-aim? 090 settles it: "Each repeat runs the area pick afresh", from the caster's position at that moment.
- Could a repeat fire on the cast turn? 090 settles it: every grant arms at `finish_turn`.
- Two tickets editing the Sunbeam entry. Only 143 does.

## Audit

APPROVE, round 2, single-mode (haiku): Claude 8, Gemini skipped, GPT skipped (no quota; Gemini has 0.4% of its week left, Copilot 17 credits).

- Round 1 (8): two minor problems, both fixed. The Blinded source is now cited, and the resolution now puts `repeat` on the spell entry. The first draft wrongly put it on the `area` effect.
- Round 2 (8): two minor problems, both declined. "`resolve.rs:108` is off by one": grep puts `source:` on line 108. "ADR 0030 has a boolean": the text cites the ADR only for where the key goes; 090 sets its values.

Skipped gates: no user interview and no commit question (auto mode), no CI (the master runs it), and no deslop, since the diff holds no code.
