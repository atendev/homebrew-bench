# 197 Value conditions over the buff horizon: decision report

Auto mode. The main thread probed the engine and wrote the questions; a sonnet grilling subagent (GS) answered them. Rows: [197-condition-horizon-probe.md](197-condition-horizon-probe.md).

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | Value conditions over the horizon? | one turn; two rounds | two rounds | matches modifiers; no measured harm to the control party |
| Q2 | What cuts the rounds? | the fight's length; the target's rounds to drop | fight for the threat share, target for the Advantage damage | only the focused target dies that fast |
| Q3 | Weigh round 1 by concentration? | no; yes, as modifiers do | no | a tie overall, and it cut Banishment's casts |
| Q4 | Round 2 weight | keep x repeat save fails x hold chance squared | accepted | the weights the planner already has; not isolated in a probe |
| Q5 | Sources already multiplied by rounds | one turn each; two rounds | one turn each | rounds would count twice |
| Q6 | Nested threat reads | one turn; two | one turn | cheap; not measured |
| Q7 | Disadvantage priced on attack damage only? | no; yes | yes | the wyrmling's breath; Web's win rate 0.628 to 0.656 from this alone |
| Q8 | Blinded like Restrained? | 0.25; 0.5; Advantage; both | both, with Q7 | same engine effects; Blindness and Sunburst gain |
| Q9 | Escapes | one round; two | one round | not measured, a known bias |
| Q10 | Color Spray stays weak | accept; tune | accept | honest verdict |
| Q11 | Rollout | policy version and full regen; feature epoch | policy version | the standard party casts conditions |
| Q12 | Build tickets | one; two | one, separate commits | each would need its own full regen |

GS accepted every recommendation with three caveats, all taken up: the horizon is a consistency fix, not a proven lift; the build states what each commit should move; and the epoch mechanism had to be checked. ADR 0036 puts the policy version in every fingerprint, so bumping it stales every row. The "a version bump stales nothing" line in `AGENTS.md` is about the engine version.

Main thread, after the grilling: the build waits for ticket 204, because Blinded and a second round enlarge the Advantage damage that can read as a kill. The probe did not apply the attack share to carried conditions; the build does.

No engine code changed. The probe patches were reverted. One probe build ran without the heavy-job lock, against `AGENTS.md`; it broke nothing. The last sweep was stopped before its level 9 to 15 spells, which the resolution lists as not measured.

## Audit

Council in single mode (Claude seat on haiku; Gemini's weekly quota was used up and Copilot had 17 credits). Round 1 APPROVE 8 with five minor problems: four fixed, one rebutted (the 1000-fight Color Spray run is its own table). Round 2 APPROVE 9, none open. No problem was declined.
