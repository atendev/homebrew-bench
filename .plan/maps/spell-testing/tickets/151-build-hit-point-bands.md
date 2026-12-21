---
id: 151
title: Build Hit Point bands
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `hit_point_bands` effect, the `dies` effect, the refusal of a written `hp_gate`, the planner arm, the ADR 0005 bullet and the intake text, with the Power Word Kill, Solar's Slaying Bow and Nightmare entries. Follow 118's Resolution, ticket item 1.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale spell-baseline rows once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/hit-point-bands-auto-mode`, wip commit `83b2432`. No audit round run yet (rounds used: 0).

**Done (builds with `cargo build --profile fast -p bench`; no tests run):** `Effect::HitPointBands`/`Dies`, `HitPointBands::applying`, `children`/`children_mut`/`child_lists` over several lists, `Effect::check_bands` (wired in `spell.rs` and `stat_block.rs`), `hp_gate` refusal, scaling-row refusal, resolve arms, `die_outright` in `engine/damage.rs`, `effect_value` arm, cast card `rolls`/`has_damage`.

**Left, in order:**
1. Tests (tdd): loader refusals, `children`/`children_mut` visit the same nodes, resolve by band (temp HP ignored, 0 HP party member, dead skipped, `dies` on summon and concentrator), planner value, `strike_plan` with a high-HP top target and a second enemy under 100 (surface a ticket if the pick is plainly bad).
2. Entries: `power-word-kill` in `data/spells/effects.json` (max 100 `dies`, otherwise 12d12 psychic; it has `target_count: 1`; keep or drop its agent clause); `data/fixtures/solar.json` `slaying-bow` (max 100 dies; damage moves into `otherwise`); `data/fixtures/incubus.json` bonus action `nightmare` (max **20**: Unconscious 1 hour, `ends_on_damage`; damage into `otherwise`; waking action stays a clause). Bands go in `on_failure`, save `damage` empty.
3. ADR 0005 bullet (resolve order, no policy or `RULES_EPOCH` bump), intake text in `.agents/skills/homebrew-bench/` ("fewer than N" is `max: N-1`; "N or more" goes in `otherwise`).
4. Bare `until_save` in a band stays DC-required; the DC binding is ticket 152.
5. Full tests, `scripts/slow-tests.sh`, regen only stale rows (`scripts/regen.sh`), deslop, council audit, report, PR.

**Read first:** ticket 118's Resolution, `git show` of the wip commit.
