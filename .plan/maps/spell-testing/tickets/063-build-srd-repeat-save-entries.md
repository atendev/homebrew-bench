---
id: 063
title: Build SRD repeat-save entries
type: task
mode: AFK
status: open
blocked_by: [058]
claimed: false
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
