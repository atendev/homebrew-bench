# Decision report: ticket 168

Council: APPROVE, round 1, single mode (claude haiku) 8/10; gemini and gpt skipped for quota.

| Question | Options | Choice | Maker |
| --- | --- | --- | --- |
| Which marks drop the first round? | every cast-landed mark; only a mark that is the whole effect of an Action cast | the second. The spec says `rider_value` scores as before, so Bestow Curse's mark, which lands on a failed save, is unchanged | main thread |
| Does an attack's `on_hit` damage count as a second carry? | part of the hit; other spell damage | other spell damage, read literally. No shipped entry has `on_hit` damage | main thread |
| Where does a resolution start? | per action; per cast, zone moment, delayed effect, tick | the second (`in_resolution`) | main thread |
| `modifier_plan` filter for opponents | damage + control; add survival | add survival, or `attack_rolls_against_source` could never be planned | implementer |
| `advantage` on `attack_rolls_against_source` | value it; value 0 | 0; the spec prices only the disadvantage | implementer |
| Version bump and changelog | here; master | master | main thread |

Baseline: `baseline status` names no stale row; `verify --sample 20` passed (60 rows). No epoch or policy bump.

Declined audit problems:
- The attack-hit test counts rider events, not Hit Points: the attack path never reaches `spell_mark_damage`.

Rebutted:
- "First term unverified": `weighted_rounds(h.min(1.0), ..)` is exactly the i = 1 term (tactics/read.rs:6).
- "Nested resolutions reset the marked list": each zone moment or cast is its own resolution by design.

Guard: the shell guard held one re-indent script; the user chose Run it.
