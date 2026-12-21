---
id: 059
title: Structured engine events and plan kinds
type: task
mode: AFK
status: closed
blocked_by: [042, 048, 053]
---

## Question

Batch credits damage and healing to spells by parsing the engine's log text, and the policy sorts plans by the first word of their reason. So rewording a log line silently moves committed spell-lift numbers. Carry the facts as fields instead.

## Done when

- [x] `EngineEvent` carries structured `amount`, `source_spell` and `cast_id`. `Plan` carries a `kind` enum.
- [x] `tally_casts` folds over fields. No batch accounting matches on message text: a grep for `" casts "`, `" repeats "`, `"ZONE "` and `"regains"` in batch production code finds nothing.
- [x] A test rewords a log line and the credit stays the same.
- [x] `bench batch --test-spell` output is identical before and after for spirit-guardians, one summon spell and one repeat spell (5 fights each). The spells equality pass is identical. Log text is unchanged.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q8.
- Sites at 1177f6e (find them by name; the files were split):
  - `batch.rs:1119-1121`: `heal_amount` parses "regains N HP" out of the message built at `engine.rs:967`.
  - `batch.rs:1176-1178`: a hand-kept `ZONE_EFFECT_KINDS` list.
  - `batch.rs:1247-1310`: `tally_casts` matches " casts ", " repeats " and "ZONE ", and repeats its credit match at 1256, 1281 and 1304.
  - `tactics.rs:401-403`: `pick_best` matches the reason prefixes "heals" and "revives".
  - `tactics.rs:1218`: `ability.id == "repeat"`.
- The damage and healing credit is a committed number (ADR 0020 reports it beside the lift). It must not move.
- ADR 0006 (log format) holds: the text stays, the fields are added.
- Baseline: moves no numbers. No regen.

## Resolution

`EngineEvent` now carries `amount`, `source_spell` and `cast_id`, and `Plan` carries `kind: PlanKind`. `tally_casts` folds over the fields; `heal_amount` and `ZONE_EFFECT_KINDS` are gone, and the engine marks a zone firing's events (`credit_firing`). `pick_best` matches on kind. `PlanKind::Fill` keeps multi-target heals and revives outside the heal rules, as the old reason-prefix match did, so no number moves: curve, panel, spells and the three `--test-spell` lifts are byte-identical. Report: `assets/059-structured-engine-events-and-plan-kinds-report.md`. Council round 3 approved (claude 8, gemini 9). The `"repeat"` literal at `action.rs:65` stays for ticket 062.

Timing: wall 41m, active 40m, user 0s, wait 1m, blocked 0s | implement 37m, audit 3m (1 round) | tools 123 (3 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $4.01 sonnet-5-5 + $0.02 haiku-5-5
