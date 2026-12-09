---
id: 063
title: Build SRD repeat-save entries
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/srd-repeat-save-entries-auto-mode`, SHA b14c4a8 (all `wip:` commits, pushed). Audit round 0 so far: no council run yet.

**Done.** effects.json: hold-person, hold-monster, slow (4 modifiers) on `until_save {wis, concentration:true}`, sunburst `until_save {con}`; repeat-save clauses deleted from the four and polymorph. Version 0.1.66, CHANGELOG entry written. Tests added and passing: 3 scan/shape tests in `bench-core/src/spell.rs`, 3 cast tests in `bench-core/src/engine.rs` (hold person/monster, slow, sunburst). `data/party/standard/*` regenerated with `python3 -I scripts/generate-party.py` (party blocks embed the clauses, so the party fingerprint moved). Curve, panel and spell-lift regenerated twice at 0.1.66, the second time after the party regen; `bench baseline status` is clean. Full `cargo test --workspace` passes except one test.

**Left, in order.**
1. Fix `live::tests::a_state_saved_before_srd_clause_events_replays_and_only_gains_the_clause_lines` (`bench-core/src/live.rs:~3358`). The fixture `bench-core/tests/data/pre-srd-clauses.json` (engine 0.1.60) casts `hold-person` as its 5th command; the entry changed, so replay no longer matches and `gained` now has one `hold-person` clause line instead of two. Options: replay only the first four commands (truncate in memory and compare game hash at that point), or drop the hold-person assertions and keep the magic-missile ones. Do not edit the fixture JSON by hand (tamper hash).
2. Run the council audit (round 1) on the diff and Done-when.
3. Write the decision report to `assets/063-build-srd-repeat-save-entries-report.md`, record the resolution below, run the Timing close, commit, push, open the PR against `wayfinder/spell-testing-master` and `link_pull_request`.

**Numbers for the resolution** (fights 100 per cell; before to after).
- Curve: 82 of 620 cells moved (CR 4 to 24, party levels 3 to 9), no band changed. Win rate fell in every moved cell, largest drops: CR8 L4 0.348 to 0.288, CR11 L5 0.363 to 0.304, CR7 L3 0.168 to 0.110, CR9 L4 0.188 to 0.134, CR14 L5 down 0.05, CR14 L3/L4 0.017/0.020 to 0.
- Spell-lift headline win_lift mean: hold-person 0.0517 to 0.0367 (casts 167 to 192); slow -0.1283 to -0.1217; sunburst 0.085 to 0.0583; hold-monster and polymorph `never_cast` at every level, unchanged. Hold-person upcast L5 0.010 to 0.0167.
- Panel changed in 4 of 9 levels; 62 of 94 spell-lift entries moved; fireball and lightning-bolt headline +0.162, haste +0.123, hypnotic-pattern +0.082 (panel control rates shifted). Mention this.

**Files to read first.** This ticket, 056 resolution "Build notes", `bench-core/src/live.rs` near line 3358.
