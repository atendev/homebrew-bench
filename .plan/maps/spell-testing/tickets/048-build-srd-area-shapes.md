---
id: 048
title: Build SRD area shapes
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the shapes decided in [SRD area spells without an area shape](033-srd-area-spells-without-an-area-shape.md): fireball, lightning-bolt, shatter and burning-hands get Area effects.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The shapes, guard tests, regeneration steps and doc line are in that ticket's Resolution. Follow it.
- Decision report: [../assets/033-srd-area-spells-without-an-area-shape-report.md](../assets/033-srd-area-spells-without-an-area-shape-report.md).

## Resolution

Built as decided in 033, engine 0.1.74.

- **Shapes.** `data/spells/effects.json`: fireball sphere 20 and shatter sphere 10 from `target_point`, burning-hands cone 15 and lightning-bolt line 100 by 5 from `self_`. Each save is the Area's inner effect, `target_count` is unset and `scaling` keeps `effect_index: 0`.
- **Guard tests** in `spell.rs`: a scan of the SRD text for "each creature in a/the ... <shape noun>" (whole-word match) that fails on an entry with effects and no Area at any depth, caught by five entries today (the four plus cone-of-cold); and a pin of the four shapes and origins. Two engine tests that read fireball as a plain save now look through the Area.
- **Regeneration** (`--threads 4`): curve, then panel, then spell lift. Curve: 91 of the cells changed win count (19 up, 72 down, +7 to -12 of 100), no cell crossed 50 wins, so no direction-of-win change. Panel members changed at 10 level/shape slots, following the curve. Headline lift now: burning-hands P1 +0.072 to +0.138, shatter P3 -0.003 to +0.093, fireball P5 -0.060 to +0.042, lightning-bolt P5 -0.110 to +0.088; group columns rose by 0.13 to 0.40. Full tables in the report.
- **Records.** CHANGELOG entry, one line in `spell-intake.md`. No ADR, no policy change.

Council audit: single mode (Gemini and Copilot out of quota), claude seat APPROVE 8 in round 1 and again in round 2 after a fix. Two minor problems declined. Decision report: [../assets/048-build-srd-area-shapes-report.md](../assets/048-build-srd-area-shapes-report.md).

Timing: wall 49m, active 49m, user 0s, wait 0s, blocked 0s | implement 46m, audit 2m (2 rounds) | tools 78 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 134k | cost $1.96 sonnet-5-5 + $0.01 haiku-5-5
