---
id: 131
title: Credit zone damage and healing to the casting spell in batch stats
type: task
mode: AFK
status: closed
blocked_by: [086]
claimed: false
---

## Question

Make `tally_casts` in `bench-core/src/batch.rs` credit a zone's damage and healing to the spell that cast the zone. Today it credits only a summon's spell or the caster's current cast, so `damage_per_cast` is 0.0 on all 7 spirit-guardians spell-lift rows.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [086 Build zone planning and Spirit Guardians](086-build-zone-planning-and-spirit-guardians.md) (report: ../assets/086-build-zone-planning-and-spirit-guardians-report.md).
- Check whether the fix moves the spell-lift baseline rows; if it does, it is a regen ticket and never runs beside another regen ticket.

## Resolution

Done. `tally_casts` (`bench-core/src/batch.rs`) now credits a party zone's damage and healing to the spell that cast it. A `zone` event (message `ZONE <spell> (`) opens a credit span; following same-actor events in `ZONE_EFFECT_KINDS` credit that spell; the span ends at any other event or at a second `save` (a firing resolves against one creature, so a second save is another spell's, e.g. a forced-move push). `casts` still counts real casts, so `damage_per_cast` divides all firings by casts. A monster-borne zone credits nothing. Engine 0.1.86, no policy bump; CHANGELOG and ADR 0020's per-cast note updated. Tests: 4 in `batch.rs`, an engine pin in `engine/tests/zones.rs`, and an e2e in `spell_baseline.rs`. Baseline regenerated once: the 7 spirit-guardians spell-lift rows moved `damage_per_cast` 0.0 to 27.72, 32.36, 109.58, 35.98, 38.33, 112.64, 97.55; no other row moved; curve and panel moved only `engine_version`. Full `cargo test --no-fail-fast`: 1069 pass. Council: 3 rounds, claude 8, gemini 9, GPT skipped (Copilot credits 18); 1 minor declined. Report: ../assets/131-credit-zone-damage-and-healing-to-the-casting-spell-in-batch-stats-report.md.

Timing: wall 3h01m, active 2h58m, user 0s, wait 2m, blocked 0s | implement 2h42m, audit 15m (3 rounds), fix 2m | tools 122 (10 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $3.48 sonnet-5-5 + $0.02 haiku-5-5
