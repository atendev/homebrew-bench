# Target caps on counted spells with no effects: decision report

Ticket type: grilling, resolved in auto mode. The main thread wrote one round of six questions. The grilling subagent (sonnet) accepted every recommendation and flagged none as false.

Council (auto, full): APPROVE at round 2. Seats: claude (haiku) 8, gemini 9, gpt 9. Round 1 had gpt 9 and gemini 8 approve and claude 6 disapprove.

Gates: the runner's commit gate was replaced by the master's rule (commit, no question). CI was skipped; the master runs it on the merged batch. The Jev audit was run by the parent session. No code changed; the build is surfaced as a ticket.

## Evidence gathered

- 34 SRD entries have no effects. Every counted one except fly, teleport and etherealness already has a fixed cap and no target upcast (aid 3, death-ward 1, foresight 1, heroes-feast 12, mass-suggestion 12, and others).
- A scaling rule must name exactly one of `effect_index` or `delayed_index` (spell.rs:192-195), so an entry with no effects cannot hold an `extra_targets` rule today. `engine::target_cap` (engine.rs:1476) sums only open-effect rules.
- An SRD upcast row with an `upcast_clause` is `not_measured` (spell_lift.rs:127-130). fly's base row is `never_cast` and its upcast rows are `not_measured`.
- Live pre-cast already lets an effectless `long` entry take 0 ids (pre_cast.rs:117-138). fly is not `long`.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Should fly carry a cap? | no, agent enforces; cap 1 with an upcast; cap 1 with no scaling | cap 1 with an upcast, so a legal upcast is never refused | main thread recommended, grilling subagent accepted |
| How does an upcast raise a cap with no effects? | scaling rule with no index; new entry field; `target_count` as an object; placeholder effect | a scaling rule with no index, which names the cast; no new field, no type change, no new vocabulary | main thread recommended, grilling subagent accepted |
| Where is the index-free rule allowed? | only on entries with no effects and no delayed effects; any entry; any entry with no open effect | only with `extra_targets` on an entry with empty `effects` and `delayed`; needs `target_count`; counts toward the one-rule limit | main thread recommended, grilling subagent accepted |
| fly's `upcast_clause` | remove; keep as documentation | remove, as bless and hold-person carry none; agent clause reads "Each target gains ..."; upcast rows are measured and expected to read `never_cast` | main thread recommended, grilling subagent accepted |
| teleport and etherealness | both uncapped; cap teleport at 8; cap etherealness | both uncapped: teleport's caster-only cast passes 0 ids and a cap's floor is 1; etherealness passes 0 ids at level 7 and scales 0, 2, 5, which is not linear | main thread recommended, grilling subagent accepted |
| Build scope | one build ticket; engine and skill split | one build ticket with the parse rule, `target_cap`, card, schema, fly entry, `spell-intake.md`, ADR 0023 amendment, engine bump and spell baseline regeneration | main thread recommended, grilling subagent accepted |

The grilling subagent added two notes, both taken into the resolution: every other index-free rule needs a clear parse message, and the build tests fly on the live, batch and stat block paths (1 id at level 3, 2 at level 4, 0 refused, over the cap refused).

## Audit findings

| Finding | Seat | Outcome |
| --- | --- | --- |
| Dropping fly's `upcast_clause` "because the engine now applies it" is false today (blocking) | claude | fixed: a paragraph says nothing changes until the build lands and the rest describes the built state |
| The reversal of 031's "fly stays uncapped" is only implied (blocking) | claude | fixed: the resolution names the reversal |
| fly's level ranges read badly | claude | fixed |
| The etherealness reason is loose | claude | fixed: it now names the floor of 1 at level 7 and the caster counted in the upcast |
| The ADR 0023 claim has no citation | claude | fixed: quoted with docs/adr/0023-spell-level-target-caps.md:7 |
| "every other counted spell" overstates scope | gemini | fixed: "every counted spell whose count a cap can express" |

## Declined minor problems (2)

1. claude (round 2): etherealness's 2 and 5 others rest on SRD text not in the diff. The text is quoted in the evidence above and in `data/srd/2024/5e-SRD-Spells.json`.
2. claude (round 2): "bless and hold-person carry no `upcast_clause`" has no evidence in the diff. `data/spells/effects.json` shows both with a scaling rule and no clause; the main thread checked it.

## Surfaced

- Build target caps on spells with no effects (build, blocked by none).
