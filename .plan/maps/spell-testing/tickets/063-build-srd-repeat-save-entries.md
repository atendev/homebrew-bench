---
id: 063
title: Build SRD repeat-save entries
type: task
mode: AFK
status: closed
blocked_by: [058]
claimed: true
---

## Question

Build the decision from [SRD spell entries with repeat saves](056-srd-spell-entries-with-repeat-saves.md): hold-person, hold-monster, slow and sunburst move their repeat save to `until_save`.

## Notes

- Skills: `tdd`, `domain-modeling`, `code-review`. Read the Resolution of 056 ("Build notes" at its end) and its decision report (`../assets/056-srd-spell-entries-with-repeat-saves-report.md`) first; they set the shape.
- Blocked by [Build concentration-tied repeat saves](058-build-concentration-tied-repeat-saves.md): the `concentration` flag must exist before these entries can load.
- Edit hold-person, hold-monster, slow and sunburst, and Polymorph's clauses, in `data/spells/effects.json` as decisions 2, 4 and 6 of 056 say. Keep each entry's `concentration` field: `true` for the three tied spells, `false` for Sunburst.
- Tests: the SRD-text scan test (decision 8), the four entries load and cast (Hold Person binds the caster's DC; ends on a successful end-of-turn WIS save or when concentration ends), a Slow target clears all four modifiers on one successful save, and Sunburst's blindness ends on a successful CON save with nothing tied to concentration.
- Bump `ENGINE_VERSION` first, then regenerate the curve, the spell panel and the spell baseline in that order, with `nice -n 19` and `--threads 4` or lower. Diff every cell. Add a CHANGELOG entry naming the four conversions, the dropped 1-minute cap and the Polymorph clause fix. Record the moved curve cells and the new lift for the four spells in the resolution (Hold Monster is `never_cast` today, so record its status). No policy version, no settings flag, no ADR.
- This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062).

## Resolution

`hold-person`, `hold-monster` and `slow` (all four modifiers) now end on `until_save {wis, concentration: true}`, and `sunburst` on `until_save {con}`; their repeat-save agent clauses and the 1-minute cap are gone, and Polymorph's repeat-save clauses are removed (engine 0.1.66, CHANGELOG entry written).

- Tests: three scan and shape tests in `bench-core/src/spell.rs` (SRD text scan, concentration tie only where the spell has it, no repeat-save agent clause left) and three cast tests in `bench-core/src/engine.rs` (Hold Person and Hold Monster bind the caster's DC and end on a save or when concentration ends; a Slow target clears all four modifiers on one save; Sunburst's blindness ends on a CON save with nothing tied to concentration). `cargo test --workspace` passes.
- The engine-0.1.60 replay fixture casts hold-person, so its test now asserts replay first diverges at the respond after that cast (index 5), folds the first five commands and checks their lines; the fixture JSON is untouched.
- Party blocks embed spell clauses, so the party fingerprint moved and `data/party/standard/*` needed its own regeneration (`python3 -I scripts/generate-party.py`) before the curve, panel and lift were regenerated at 0.1.66. `bench baseline status` is clean.
- Curve: 82 of 620 cells moved (CR 4 to 24, party levels 3 to 9), no band changed, win rate fell in every moved cell. Largest: CR8 L4 0.348 to 0.288, CR11 L5 0.363 to 0.304, CR7 L3 0.168 to 0.110, CR9 L4 0.188 to 0.134, CR14 L5 down 0.05, CR14 L3 and L4 0.017 and 0.020 to 0.
- Spell lift (headline win_lift mean): hold-person 0.0517 to 0.0367 (casts 167 to 192), slow -0.1283 to -0.1217, sunburst 0.085 to 0.0583. Hold Monster and Polymorph are `never_cast` at every level, unchanged.
- The panel moved at 4 of 9 levels (62 of 94 spell-lift entries), so unrelated headlines shifted too: fireball and lightning-bolt +0.162, haste +0.123, hypnotic-pattern +0.082. Read lift changes against the panel shift.
- Council round 2 (auto, three seats): claude 8, gemini 8, gpt 9. Decision report: [../assets/063-build-srd-repeat-save-entries-report.md](../assets/063-build-srd-repeat-save-entries-report.md).

Timing: wall 1h27m, active 1h25m, user 0s, wait 1m, blocked 0s | implement 1h24m, audit 1m (2 rounds) | tools 146 (7 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 142k | cost $3.68 sonnet-5-5 + $0.02 haiku-5-5
