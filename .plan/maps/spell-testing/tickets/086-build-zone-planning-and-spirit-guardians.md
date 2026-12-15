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

Branch `t3/build-zone-planning-spirit-guardians`, wip commit "zone planner valuation, no-recast rule, policy v15" (see `git log -1`). Council round count so far: 0 (no audit yet). Wfm tag: `wfm-spell-testing-086-1797223462`.

**Done (compiles, no tests yet):**
- `engine/zone.rs`: `aura_reading(state, source, &ZoneEffect)` is now `pub(crate)` (re-exported in `engine.rs`); `read_aura` delegates to it.
- `tactics.rs`: `top_zone` helper (ally-only `spares: opponents` zones fall through to the old zero value), `Ctx::zone_plan` (appear value + net per-round trigger value over `BUFF_HORIZON`, weighted by `concentration_keep`; placed zone reuses `area_plan` pick; aura reads engagement, else projects size class at `near` with horizon-1 and a `k` closing lag, zero at `far`), no-recast rule (same spell id held by the caster, or a concentration zone while holding a concentration zone, plans nothing), dispatched in `plan_for_inner` after `breaks_own_concentration`. `POLICY_VERSION` 14 -> 15 and its pin test renamed.

**Left, in order:**
1. Tests (tdd) in `tactics.rs` tests, with `filler`/`cast_plan` helpers (homebrew spell with a zone effect via `state.homebrew_spells`, as `summon_spell` does): aura at far = 0; at near = projected (size-class count capped by living opponents, horizon-1); engaged = reading; placed zone uses area pick; ally harm netted; concentration keep weighting; no-recast with a live zone in `state.zones`. Hand check: compute Spirit Guardians' batch value by hand against the aura reading and pin it in a test.
2. Spirit Guardians entry in `data/spells/effects.json` (shape in ticket 080 Resolution: `zone` area emanation 15, origin `self_`, on `["enter","end_turn"]`, `spares: chosen`, Wis save 3d8 radiant half on success, concentration, upcast `extra_dice` 1d8; agent clause "Speed halved in the Emanation"). Check `scripts/check-spell-effects.py`, spell.rs guard tests (entries that need clauses), and `bench help`/schema tests.
3. Engine 0.1.81 (Cargo.toml + Cargo.lock), ADR 0028 (zone planning; link ADR 0025), CONTEXT.md (own section only), CHANGELOG entry (own bullet at top of Unreleased).
4. Regen ONCE, `nice -n 19`, `--threads 4`: rebuild `bench`, then `bench baseline panel`, `bench baseline generate`, `bench baseline generate --spells` (see CHANGELOG lines 17-19 for the sequence). Do not hand-merge hashes.
5. `nice -n 19 cargo test`, council audit (up to 5 rounds), decision report to `.plan/maps/spell-testing/assets/086-build-zone-planning-and-spirit-guardians-report.md`, timing close, resolution in ticket (delete this section), push, PR against `wayfinder/spell-testing-master`, link it.

Read first: the `zone_plan` fn and `top_zone` in `bench-core/src/tactics.rs` (grep them), `bench-core/src/engine/zone.rs` lines 44-110, ticket 080 Resolution "Batch planner" bullet.
