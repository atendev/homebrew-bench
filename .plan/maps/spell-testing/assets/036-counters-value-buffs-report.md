# 036 Counters value buffs: decision report

Ticket: [Counters value buffs](../tickets/036-counters-value-buffs.md). Task ticket, built in auto mode as a child of wayfinder-master. Gate: wayfinder-runner (the repo's AGENTS.md defines no ticket loop). The commit gate question and CI were skipped, both per the master's brief.

Branch `t3/counters-value-buffs-auto-mode-2`, implementation commit `e478fd0`.

## What was built

`cast_value` (bench-core/src/tactics.rs) now adds `cast_buff_value`: the held cast's timed modifiers, valued as the caster's own planner values them. The planner and the counter share `buff_score`. Policy v8, engine 0.1.61, ADR 0019 "Counters value buffs, as built" bullet, CHANGELOG, CONTEXT.md, baselines regenerated with 4 threads.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | Which modifiers a held cast counts | every modifier on every target / follow the branches of `plan_for` | follow `plan_for`: a cast of only modifiers counts target-borne ones on each standing target and caster-borne ones once; a cast with an attack or save counts only caster-borne ones; a heal or area counts none. "As the caster's planner values it" is the ticket's wording | implementer |
| 2 | Subtract the resource cost from the denied value | yes (as a plan's score does) / no | no. The counter denies what the cast would deliver; the cost side of the test is the counter's own (Counter pricing) | implementer |
| 3 | Casts the planner scores zero | give them a value / leave uncountered | leave them: no effects, `temp_hp`, roll modifiers and self-teleport stay uncountered, recorded as a known limit in ADR 0019. Roll modifiers already have an open ticket (Roll modifiers in spell entries do nothing when cast) | implementer |
| 4 | The old "a cast worth nothing" test used Haste | keep and change the expectation / pick another worthless cast | it now uses Misty Step; a new test checks that a limited counter denies Haste | implementer |
| 5 | Why the Mage and Archmage numbers did not move | a gap in the new code / the party never gives them a buff to deny | the second. See Evidence | main thread |

## Evidence

- `cargo test --no-fail-fast`: 766 pass, 0 fail (run by the building thread).
- Curve: only the Lich fixture's cells moved (levels 9 to 20, wins by 0 to 2 of 100), which shows up in the CR 21 and 22 pooled cells. The Mage and Archmage fixture cells are identical to v7 at every level.
- Spell panel and spell lift: only version and fingerprint fields changed.
- Replays at the curve's base seed with `bench batch <monster> --fight <n>`, 60 fights per level: no line mentions Haste in 240 Mage fights (levels 5 to 8) or 360 Archmage fights (levels 11 to 16). In 360 Lich fights (levels 15 to 20) the Lich counters Haste, for example `lich: Protective Magic (Counterspell) on standard-caster-15's haste (expected 70.8 = 83.3 × 0.85 > reserve 30.6 + cost 0.0)`. Haste is the one action spell in the Standard party's list that is purely a buff (Shield is a reaction, Hypnotic Pattern is control).

## Audit

Council audit (auto mode, full: all three seats). APPROVE in round 1 of 5. Scores: claude 8, gemini 10, gpt 9.

Declined, 1 minor:

1. claude: the Mage and Archmage also carry a limited Counterspell, so their pools should have moved; the seat could not check the baseline files. Declined: the per-fixture cells are identical, and the replays above show the party casts no Haste against them, so there is nothing new to deny.

## Surfaced tickets

None.
