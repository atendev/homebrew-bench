---
id: 131
title: Credit zone damage and healing to the casting spell in batch stats
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: true
---

## Question

Make `tally_casts` in `bench-core/src/batch.rs` credit a zone's damage and healing to the spell that cast the zone. Today it credits only a summon's spell or the caster's current cast, so `damage_per_cast` is 0.0 on all 7 spirit-guardians spell-lift rows.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [086 Build zone planning and Spirit Guardians](086-build-zone-planning-and-spirit-guardians.md) (report: ../assets/086-build-zone-planning-and-spirit-guardians-report.md).
- Check whether the fix moves the spell-lift baseline rows; if it does, it is a regen ticket and never runs beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/zone-damage-healing-spell-credit`, wfm tag `wfm-spell-testing-131-1797386584`. Audit rounds used: 2 (two-seat: claude + gemini; GPT skipped, Copilot credits 18).

**Done (committed):** `tally_casts` in `bench-core/src/batch.rs` opens a credit span at a party `zone` event (spell parsed from `ZONE <spell> (`), credits following same-actor events in `ZONE_EFFECT_KINDS`, ends at any other event or a second `save`. Engine 0.1.86 (Cargo.toml + Cargo.lock), CHANGELOG entry, ADR 0020 per-cast note. Tests: 4 in batch.rs (`a_zone*`, `a_second_save*`), engine pin `a_zone_event_names_its_spell_first...` in `engine/tests/zones.rs`, e2e `a_real_zone_cast_is_credited_with_its_damage_per_cast` in `spell_baseline.rs` (NOT yet run: needs regenerated panel). Draft report: `assets/131-...-report.md` (audit column says "pending audit"; fill in).

**Regen running in background** (nohup, started 03:50Z, one run only, do NOT start another): script `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-8a5a8c98-316eb56623162a95/294dd9f4-fb3b-4c6a-aa7a-b0f38ffb46cc/scratchpad/regen.sh`, log `.../scratchpad/regen.log` (same dir). Steps: curve, rebuild, panel, rebuild, spells; ends with `REGEN DONE`. It writes `data/baseline/*.json` in this checkout. Check `pgrep -f scratchpad/regen.sh`; if it died, run the steps by hand from the script.

**Left, in order:** 1) wait for REGEN DONE; 2) `nice -n 19 cargo test --no-fail-fast`, all must pass, including the e2e test; confirm spirit-guardians rows now have damage_per_cast > 0 and list which other spell-lift rows moved; 3) audit round 3: gemini (dissenter) and claude on the changed hunks since 9f5b17b plus the e2e result. Gemini round 2: DISAPPROVE 7, blocking = e2e test unrun (fix by running it), minor = forced-move `enter` span (fixed by the second-save end). Claude round 2: APPROVE 8, minor unrun test. Round 1 claude minor (CHANGELOG says regenerated) declined: true once baselines commit. 4) commit baselines, fill the report's audit column, record resolution + Decisions line (do not touch map.md), run the timing close, remove this Handoff section, push without force, open PR against `wayfinder/spell-testing-master` and link it, return DONE.

**Read first:** `bench-core/src/batch.rs` lines 1175-1300 (`tally_casts`), `bench-core/src/spell_baseline.rs` ~line 223.
