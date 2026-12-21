---
id: 118
title: Divine Word hit point bands
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Are Hit Point bands, as Divine Word applies them (`hp_gate` is never read by the engine), worth adding to the closed effect vocabulary, and how would the effect express them?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). The piece is missing from the vocabulary; Divine Word was left out of the six modelled spells and a test pins its absence.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/118-divine-word-hit-point-bands`; the work is in the `wip:` commit that adds this section (parent `5049e33`). No engine code, none planned.

**Done.** Ticket, map Notes, ADR 0005 and the engine and planner code read. Facts and a drafted round 1 with recommendations are in [118 grilling notes](../assets/118-grilling-notes.md).

**Not done.** No grilling subagent was started, so no question is decided. No council ran: last audit round 0, no verdicts, no open problems.

**Left, in order.**
1. Start one `opus` grilling subagent with the drafted round 1, then the later rounds in the notes, until no question is left.
2. Settle two facts: whether the SRD 5.2.1 text has the 31-40 row, and how batch treats allies for "each creature of your choice" (`pick_area`, `bench-core/src/tactics/area.rs`).
3. Fill in the Resolution. Add the glossary term to `CONTEXT.md` if the decision is yes.
4. Write `../assets/118-divine-word-hit-point-bands-report.md`, council audit from round 1, fix, commit.
5. Delete this section and the notes file, run the Timing close, set status closed and `claimed: false`, commit, push, return DONE with the Decisions line and surfaced tickets. Leave `map.md` alone.

**Read first.** The notes file, then `effect.rs:270-345` and `:1005-1055` only if a question needs them. Read the map by section; it is 62 KB, and whole-file reads of `resolve.rs` and `value.rs` used up this thread.
