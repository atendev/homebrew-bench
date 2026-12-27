# 119 Maze Study-action Intelligence escape: decision report

Auto mode. The main thread wrote the questions and recommendations. An opus grilling subagent (GS) decided them. No engine code changed.

## Evidence

- An escape is refused for a creature that cannot act or has `actions: none`: `bench-core/src/engine.rs:558`. Maze's target needs its action, so neither can carry the escape.
- DC 20 success chance, from the `investigation` skill or the raw Intelligence modifier, over the 341 files in `data/fixtures`: mean 5.8%, maximum 40%, zero for 185. CR 10 and up: 55 fixtures, mean 18%, zero for 8. One fixture (Spy) has the skill.
- `holds_by_concentration` (`bench-core/src/engine/concentration.rs:38`) reads conditions, modifiers, delayed effects and zones. It does not read summons, and seals do not exist yet.
- `breaks_own_concentration` (`bench-core/src/tactics/threat.rs:132`) reads modifiers and opponents' conditions only. `concentration_keep` (`threat.rs:83`) loops over every able opponent.
- Seals are unbuilt (098 and 099 open), so every statement about seal behaviour is a design, not a test result.

## Decisions

| # | Question | Options | Choice | Decided by |
| --- | --- | --- | --- | --- |
| 1 | Worth adding? | yes; agent clause; leave Maze out | yes | GS, as recommended |
| 2 | Check value | `intelligence_investigation`; general ability and skill pair; `study` effect | `intelligence_investigation`, `best` unchanged | GS, as recommended |
| 3 | Where it hangs | `seal.escape`; Incapacitated; `actions: none` | `seal.escape` | GS, as recommended |
| 4 | What success does | end seal and spell; end seal only | end that seal; end concentration only when the cast holds nothing else | GS, amended |
| 5 | DC | `fixed: 20`, `spell` under a save | as on a condition | GS, as recommended |
| 6 | Win by seal | keep 082; exempt while escape chance is above 0; never count | exempt while the chance is above 0, from modifier and DC only; 082's rule at the cap | GS, tightened |
| 7 | Escaper policy | through `choose_escape` | yes, with an engine-style release in the scratch state | GS, amended |
| 8 | Caster policy | `(1-p)^(i-1)` per round | yes, kept out of `weighted_rounds`' `keep` | GS, amended |
| 9 | Live | no new flag, seal first; a new flag | no new flag, seal first | GS, as recommended |
| 10 | Banishment | seal in place of Incapacitated (082); both | both, no escape | GS, as recommended |
| 11 | Maze entry | as in the resolution | yes | GS, as recommended |
| 12 | Phantasmal Force | own ticket; with Maze; ignore | own grilling ticket | GS, as recommended |
| 13 | Build split and records | engine, then entries; no new ADR | yes, with version bumps and no parallel regen | GS, amended |
| 14 | Chance helper | one for all; special case for Incapacitated | one, from modifier and DC | GS, as recommended |
| 15 | Three planner gaps GS found | note in 099; all in build 1 | note in 099, tests in build 1 | GS, as recommended |
| 16 | Rounds with the only foe sealed | policy as today; a pass rule | policy as today | GS, as recommended |
| 17 | Draw | wait for the cap while any seal is escapable | yes | GS, as recommended |
| 18 | Fast-forward idle rounds | yes; no | no: ticks still matter, and the draw order would change | GS, as recommended |

## Two settled rules this amends

- 082's win by seal gains the escapable exemption (6, 17).
- 082's note on Banishment, "in place of Incapacitated", becomes "with Incapacitated" (10).

## Known limits

- A result decided at the round cap depends on `--max-rounds`.
- Sealing the last unsealed foe is overvalued when its escape chance is high.
- A homebrew cast with an escapable seal and its own Incapacitated can never be escaped, but the helper reads a chance above 0. The fight runs to the cap and still ends as a seal win.

## Skipped gates

User interview (auto mode), Jev audit (parent ran it), `unslop` on this report, CI and merge (master).

## Audit

Council in auto mode, two seats (gpt skipped: Copilot credits 17, at or under the 20 limit). APPROVE at round 2: claude 9, gemini 9.

Round 1 was claude 8, gemini 9. The claude seat raised two minor problems and both were fixed: what the win rule does in a live fight with no round cap, and the unconditional "no regen" in the first build ticket. Declined: none.
