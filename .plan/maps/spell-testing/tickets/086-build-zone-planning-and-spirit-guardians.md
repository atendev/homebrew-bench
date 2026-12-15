---
id: 086
title: Build zone planning and Spirit Guardians
type: task
mode: AFK
status: open
blocked_by: [084]
claimed: true
---

## Question

Build the batch planner valuation for zones from 080 (the `appear` value plus net trigger value per round over the buff horizon, weighted by the chance concentration holds, with the projected aura reading at `near` and zero at `far`), the no-recast and no-stack rule for a caster already concentrating on a zone, and the Spirit Guardians entry with halved Speed as an agent clause. Hand-check its batch value against the aura reading. Bump the policy version.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- 085 is closed; the escape key exists (see [085](085-build-escape-by-action.md)).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-zone-planning-spirit-guardians-2` (new from `30a535a`; the old branch's worktree is still held). Wfm tag `wfm-spell-testing-086-1797223462`. Council rounds so far: 0 (no audit yet). Brief rules from the master: ignore Jev; leave map.md alone; no CI; push without force; PR against `wayfinder/spell-testing-master` and `link_pull_request`; write the decision report to `.plan/maps/spell-testing/assets/086-build-zone-planning-and-spirit-guardians-report.md` (no unslop); timing close before the DONE commit; hand off at about 120k; read in small ranges.

**Done and committed:** `zone_plan`, `top_zone`, no-recast rule, `aura_reading` (policy v15) in `tactics.rs`/`engine/zone.rs`; `spirit-guardians` entry in `data/spells/effects.json`; `spell.rs` scaling-fit test taught zones; 9 zone planner tests in `tactics.rs` (hand check pinned: 13.5 x 0.825 per foe x closing firings); engine 0.1.81 (Cargo.toml, Cargo.lock); ADR 0028; CONTEXT.md term "Zone valuation"; CHANGELOG bullet. `cargo test -p bench-core --lib tactics::tests` and `spell::` pass.

**Left, in order:**
1. Regen ONCE, `nice -n 19`, `--threads 4`: `nice -n 19 cargo build -p bench` (find the bench package name), then `bench baseline panel --threads 4`, `bench baseline generate --threads 4`, `bench baseline generate --spells --threads 4`. Check `bench help`/`git log 47fa5d7` (the 0.1.80 regen) for the exact sequence. Never hand-merge hashes. Run it in the background and wait with t3_background_wait.
2. `nice -n 19 cargo test` (the 3 `spell_baseline` tests failed only for the stale panel; `scripts/check-spell-effects.py` flags `holy-aura` already on main, not ours).
3. Council audit (council-audit skill, up to 5 rounds; judge the ticket's Done-when, map Notes, diff). Gemini seat hanging over 10 min: cancel, go Claude-only.
4. Decision report, timing close (`python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug spell-testing --ticket 086 --name 'Build zone planning and Spirit Guardians' --ticket-file <ticket>`), write Resolution into the ticket (delete this Handoff section), commit, push, PR, link, return DONE with Decisions line and Surfaced list.

Read first: ADR 0028, `zone_plan` in `tactics.rs` (grep it), the new tests at the end of `tactics.rs`.
