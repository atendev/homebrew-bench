---
id: 086
title: Build zone planning and Spirit Guardians
type: task
mode: AFK
status: closed
blocked_by: [084]
claimed: false
---

## Question

Build the batch planner valuation for zones from 080 (the `appear` value plus net trigger value per round over the buff horizon, weighted by the chance concentration holds, with the projected aura reading at `near` and zero at `far`), the no-recast and no-stack rule for a caster already concentrating on a zone, and the Spirit Guardians entry with halved Speed as an agent clause. Hand-check its batch value against the aura reading. Bump the policy version.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- 085 is closed; the escape key exists (see [085](085-build-escape-by-action.md)).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

Built in `bench-core/src/tactics.rs` (`zone_plan`, `top_zone`, `aura_reading`) and `engine/zone.rs`; policy v15, engine 0.1.81, ADR 0028, CONTEXT term "Zone valuation", CHANGELOG, batch-mode reference, `spirit-guardians` in `data/spells/effects.json`.

- **Value** (`zone_plan`): `appear` value plus the net of the other moments (opponent members minus ally members, each capped at the creature's HP), one firing per member per round over the buff horizon cut to the rounds left, weighted by the chance concentration holds. `start_turn`/`end_turn` moments have no safe first round; `source_*` moments keep it.
- **Auras** (`aura_reading`): melee formed -> members from engagement, full horizon, `enter` not refired; an opponent `near` -> size-class count capped by living opponents, horizon less one round of closing, one `enter` firing at the keep chance; every opponent `far` -> no members, worth 0. The policy never moves the bearer. Placed zones reuse the area pick for every firing. Ally-only zones (`spares: opponents`) keep the old zero value (pinned by a test).
- **No recast, no stack**: a caster holding the zone plans nothing for it; a caster concentrating on one zone plans nothing for a second concentration zone.
- **Spirit Guardians**: `self_` 15 ft Emanation, `enter` + `end_turn`, `spares: chosen`, Wis save 3d8 radiant half on success, +1d8 per slot above 3; halved Speed is an agent clause. Hand check pinned: 13.5 x (0.65 + 0.35/2) = 11.14 per foe per firing.
- **Baselines** regenerated once (`--threads 4`): curve and panel moved only in version, policy-hash and effects-fingerprint fields; the spell lift gained `spirit-guardians` (7 rows, headline win lift +0.027). Full suite 1021 tests pass.
- **Surfaced**: `holy-aura` fails `scripts/check-spell-effects.py` (timed modifiers bear on `target`, SRD range is Self; from 079, on main); zone damage is not credited to the cast, so `damage_per_cast` is 0.0 on every `spirit-guardians` row.
- Council: Gemini seat hung past 10 minutes and was cancelled, GPT out of quota. Claude seat round 1 APPROVE 8 (2 minor: test for ally-only fall-through fixed; hand-check restating the firing count declined), round 2 APPROVE 8 (1 minor: test name, renamed).
- Report: `assets/086-build-zone-planning-and-spirit-guardians-report.md`.

Timing: wall 1h15m, active 1h12m, user 0s, wait 1m, blocked 0s | setup 31s, implement 1h08m, audit 4m (2 rounds) | tools 146 (8 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 132k | cost $4.39 sonnet-5-5 + $0.02 haiku-5-5
