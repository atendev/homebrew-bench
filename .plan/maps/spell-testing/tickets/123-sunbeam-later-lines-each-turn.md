---
id: 123
title: Sunbeam later Lines each turn
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Are later Lines each turn, as Sunbeam lets its caster make, worth adding to the closed effect vocabulary, and how would the effect express them? (078 models the first Line; the later Lines are an agent clause.)

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). Sunbeam is modelled without this piece; the gap is disclosed in its CHANGELOG entry and an agent clause.

## Resolution

Yes, later Lines are worth modelling, and they need no new vocabulary. [090 Actions a spell grants while it lasts](090-actions-a-spell-grants-while-it-lasts.md) already decided them: Sunbeam is an **action repeat**, written as an entry-level key, `"repeat": "action"` beside `"concentration": true` (where ADR 0030 puts `repeat`). The entry's one `area` effect stays as it is. [143 Build action and area repeats](143-build-action-and-area-repeats.md) builds it. Resolved in auto mode: a grilling subagent accepted all four recommendations in one round. Decision report: [../assets/123-sunbeam-later-lines-each-turn-report.md](../assets/123-sunbeam-later-lines-each-turn-report.md).

- **Why it fits.** The text is "Until the spell ends, you can take a Magic action to create a new Line of radiance." The spell needs concentration and its only effect is an `area` around a `saving_throw`, so the entry meets every loader rule 090 set for an area repeat. Rejected: a Sunbeam-specific key, and keeping the spell one-shot (090 rejected that too).
- **What a later Line does.** It costs the caster's action, uses no slot and first comes on the turn after the cast. It picks its targets afresh from the caster's position, so the caster may aim it a new way. Each creature caught makes a new Con save: 6d8 radiant and Blinded on a failure, half damage only on a success.
- **Blinded needs no refresh rule.** The entry's `{"rounds": 1}` Blinded ends when its caster's turn starts: `resolve_condition` (`bench-core/src/engine/resolve.rs:108`) records the caster as the condition's source, and `tick_source_rounds` (`bench-core/src/engine/duration.rs:207`) ends it as that source's turn comes up. That is before the caster can make the next Line, so the two never overlap.
- **Agent clauses.** 143 drops the later-Lines clause, with its "models the first Line only" sentence, and keeps the mote and sunlight clause, because sunlight is not modelled.
- **No new work.** 143 owns the Sunbeam entry, the baseline regen, ADR 0030 and the CONTEXT entry Repeat grant. This ticket edits none of them and surfaces no ticket.

Timing: wall 2m, active 2m, user 0s, wait 0s, blocked 0s | grill 59s, audit 58s (2 rounds) | tools 33 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 101k | cost $1.03 opus-5-6 + $0.01 haiku-5-5 + $0.13 sonnet-5-5
