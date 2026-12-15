---
id: 084
title: Build zones
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the `zone` effect variant from 080: the moments `appear`, `enter`, `start_turn` and `end_turn`, `spares: chosen`, the once-per-turn record keyed on creature, spell and turn, the aura reading (engaged opponents, size-class fill, `enter` rules), the placed roster and its leave rules, endings with the spell, the live `zone` command with its revert rule tested, log lines, loader checks, the JSON schema, CONTEXT.md terms (zone, aura, placed zone, zone member), and the ADR with the known limits and the live and batch split.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- Engine version bump. No shipped entry, so no baseline regen.

## Resolution

Built. A `zone` effect variant: moments `appear`, `enter`, `start_turn`, `end_turn`, `spares: chosen`, an optional `duration`, and the once-per-turn record keyed on creature, spell and turn. An aura (`self_`) reads engaged opponents plus a size-class fill and fires `enter` on a new engagement; a placed zone (`target_point`) keeps its cast roster and drops a member that moves, is force-moved, teleported or dies. Zones end with concentration (always, even with a duration), a round duration, or an aura's bearer. Live `bench zone enter|leave <zone> <creature>` with the revert rule tested; log lines `zone`, `zone_enter`, `zone_leave`, `zone_skip`, `zone_end`. Loader refuses a zone off the top level (including under `on_hit`, `on_failure`, `on_end`), with no moment, holding a zone or Area, or with a non-time duration. Schema is derived, nothing to regenerate. CONTEXT.md terms, ADR 0025 and a CHANGELOG entry added; engine stays 0.1.78 and no baseline moves. Council approved at round 2 (claude 9, gemini 8; gpt out of credits). Decision report: [../assets/084-build-zones-report.md](../assets/084-build-zones-report.md).

Timing: wall 18h46m, active 27m, user 0s, wait 1m, blocked 0s | setup 46s, implement 18m, audit 3m (2 rounds), fix 6m | tools 186 (8 subagent) | limits 0, compactions 0, handoffs 3 | ctx peak 166k | cost $6.85 sonnet-5-5 + $0.02 haiku-5-5
