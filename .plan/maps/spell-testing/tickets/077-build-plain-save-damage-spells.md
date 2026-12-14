---
id: 077
title: Build plain save-damage spells
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Model the highest-ranked SRD spells that deal damage on a saving throw with the effect vocabulary we already have: Flame Strike, Circle of Death, Fire Storm, Harm, Freezing Sphere, Blight, Inflict Wounds, Thunderwave, Eldritch Blast, Sorcerous Burst, Weird and Delayed Blast Fireball.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket: regenerate the spell baseline once for the whole batch, and do not run it beside another regen ticket.
- A spell the vocabulary cannot express (Eldritch Blast multi-beam targeting, Sorcerous Burst exploding dice, Weird fear plus repeating damage, Delayed Blast Fireball growth) is left out and listed under Surfaced with the missing piece. Do not invent vocabulary.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-plain-save-damage-spells`. Context hit 153k before the audit. Work is built and committed as `wip:`; no audit has run (council round 0).

Done:
- Eight entries in `data/spells/effects.json`: flame-strike, circle-of-death, fire-storm (one 20-foot cube for ten 10-foot cubes), harm (cap 1, HP max loss as a clause), freezing-sphere, blight (cap 1, Plant auto-fail clause), inflict-wounds (cap 1), thunderwave (15-foot cube from self, forced_move push 10 on fail).
- Left out per Notes: eldritch-blast (multi-beam), sorcerous-burst (exploding dice, chosen type), weird (repeating damage on failed repeat save), delayed-blast-fireball (growth per turn). Test pins their absence.
- Three tests in `bench-core/src/spell.rs`. Engine 0.1.78 in Cargo.toml and Cargo.lock; CHANGELOG entry added.
- Regen at `--threads 4`: panel moved only in engine_version and effects fingerprint; spell lift now 102 spells (8 new, all measured, 94 old spells unchanged); curve moved only in engine_version. `cargo test` all pass.

Left, in order:
1. Rebuild release (`nice -n 19 cargo build --release -p bench`) and confirm `bench baseline status --spells` current (it read stale only because the binary embedded the old curve).
2. Run the council audit on the diff and the Done-when list (no Done-when section exists; judge against the Question and Notes).
3. Write decision report to `.plan/maps/spell-testing/assets/077-build-plain-save-damage-spells-report.md` (decisions: Fire Storm shape as 20-foot cube, medium class; engine bump to 0.1.78 with version-only curve regen; four spells out; Flame Strike two scaling rules).
4. Close: run wf-time.py close, write Resolution into the ticket, delete this section, commit, push without force, open PR against `wayfinder/spell-testing-master`, return DONE.

Surfaced (to return): Eldritch Blast beams, Sorcerous Burst exploding dice, Weird repeating damage, Delayed Blast Fireball growth.

Files to read first: `data/spells/effects.json` (new entries), `bench-core/src/spell.rs` (new tests near line 880).
