---
id: 094
title: Build repeat spell attacks
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the repeat grant from 081: on its later turns (never the cast turn) while the spell lasts, the caster gets a Bonus Action that repeats the entry's listed effects at the cast level, with the same scaling and target cap, no engagement check, unavailable once the caster is down. Migrate Spiritual Weapon and Arcane Hand (agent clauses today) and add Arcane Sword and Conjure Fey (Frightened rider repeats too). Batch scores the repeat as expected damage and control and takes it when it beats every other Bonus Action plan; casting is valued as cast-turn effects plus the repeat's value over the buff horizon. Repeat damage is credited to the cast.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Include a diff of the moved baseline rows in the resolution. Independent of 091 to 093.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/repeat-spell-attacks-2`, tag `wfm-spell-testing-094-1797223462-h2` (new thread: run `printf 'wfm-%s\n' 'spell-testing-094-<unix>-h2'`). Council round 0 run (none yet). Versions: engine 0.1.83, policy v16, ADR 0030 (0029 and 0.1.82 reserved by 098). Previous thread hit 144k context reading the engine: read in small ranges.

**Done (committed, engine+tactics tests green):**
- `spell.rs` `repeat` flag and `check_repeat`; `encounter.rs` `RepeatGrant`; `engine.rs` `repeat_ability`, `resolve_action` repeat path (armed check, cap check, `repeat` event), grant set in `commit_cast`, armed in `finish_turn` and `pre_cast_spell`, cleared in `break_concentration`.
- `tactics.rs`: POLICY_VERSION 16 (test updated), `repeat_plan`, `repeat_value`, `repeat_rounds`, `repeat_gain` (cast value), `dismissal_cost` counts the repeat; 4 new tests. `batch.rs` `tally_casts` credits `repeat` events to the cast (test added); `digest.rs` shows `repeat`.
- `data/spells/effects.json`: spiritual-weapon and arcane-hand `repeat: true`, repeat agent clause removed; added arcane-sword (L7 4d12 force) and conjure-fey (L6 3d12 psychic, +1d12/level, Frightened `until_end_of_next_turn`, approximates "until the start of your next turn"). `scripts/check-spell-effects.py` passes except holy-aura (pre-existing, untouched).

**Left, in order:**
1. `python3 -I scripts/generate-party.py` (test `party::tests::committed_blocks_match_generator_output` fails until it is rerun; new spells changed the standard caster blocks). Commit the data.
2. Version 0.1.83 (`Cargo.toml`, `Cargo.lock`), ADR `docs/adr/0030-repeat-spell-attacks.md` (note: repeat takes one target in policy; Grasping Hand grapple repeat stays unmodeled; damage modifier not bound, as for Spiritual Weapon today; Conjure Fey fear approximation), `CONTEXT.md` term, `CHANGELOG.md` entry, `.agents/skills/homebrew-bench/references/batch-mode.md` v15 to v16 sentence.
3. Run `nice -n 19 cargo run -p bench-cli -- baseline panel` then `baseline generate --threads 4` once (check `bench baseline --help` for exact commands, see ticket 086 merge `0ff1ba6` for the baseline files: curve.json, spell-lift.json, spell-panel.json). Then `nice -n 19 cargo test` must be green. Put the moved-row diff in the Resolution.
4. Council audit (`council-audit` skill, up to five rounds), decision report to `.plan/maps/spell-testing/assets/094-build-repeat-spell-attacks-report.md`, close timing (`wf-time.py close`), Resolution in ticket (delete this Handoff section), commit, push, PR against `wayfinder/spell-testing-master`, link it.

Last audit round: 0. Read first: this section, `engine.rs` around `repeat_ability`, `tactics.rs` `repeat_plan`.
