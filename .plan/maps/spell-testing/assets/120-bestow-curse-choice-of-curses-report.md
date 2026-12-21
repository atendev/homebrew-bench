# Decision report: Bestow Curse choice among four curses

Auto mode. The main thread asked, an `opus` grilling subagent answered in two rounds. "Amended" means the subagent changed the recommendation; the main thread took every amendment.

| # | Question | Options | Choice | Maker |
| --- | --- | --- | --- | --- |
| 1 | Worth it? | all four curses; curse 1 only; leave out | all four | recommended, accepted |
| 2 | Curse 1 (ability) | six flat options; one fixed ability; nested choice | six flat options, SRD order fixed for ties | recommended, accepted |
| 3 | Curse 2 (attacks against you) | new unit target; filter on `attack_rolls`; `attacks_against` with an attacker filter | `attack_rolls_against_source` | recommended, accepted |
| 4 | Curse 2's worth | full value always; only when the caster is the bearer's top target | only when top target | subagent, amended |
| 5 | Curse 4 (extra damage) | `spell_damage` key; attack rolls only; new target | `spell_damage: true`, once per target per resolution | recommended, accepted |
| 6 | When spell damage counts | rolled above 0; dealt above 0 after halving and resistance | dealt above 0 | subagent, amended |
| 7 | Curse 3's shape | effects inside the target; one special target; `actions: none`; agent clause | unit target `turn_start` plus sibling `on_turn_start` | subagent, amended (`Effect` has no `Eq`) |
| 8 | What a forced Dodge does | action loss only; action loss plus the Dodge's benefit | both | recommended, accepted with clarifications |
| 9 | Curse 3's worth | none; action loss; action loss minus the benefit | action loss minus the benefit, floored at 0 | subagent |
| 10 | `spell_damage`'s worth | attack hits only; add the best Action's spell damage | add it | subagent |
| 11 | Turn-start order | before or after the economy reset | after the reset and death saves, before zone moments | subagent |
| 12 | First round of an Action-cast mark | count it; drop it | drop it, Hex and Hunter's Mark unchanged | recommended, accepted |
| 13 | `on_turn_start` contents | refusal list; allowlist | allowlist, with `heal` and `temp_hp` | subagent, amended |
| 14 | Worth of a general turn-start effect | `forced_dodge` only; every listed effect | every listed effect; lasting ones count once, damage capped at Hit Points | recommended, amended |
| 15 | Upcast without concentration | clause text; `concentration_until_slot` | clause text | recommended, accepted |
| 16 | Records | new ADR; amend | amend 0005, 0012 and 0031 | recommended, amended (0012 added) |
| 17 | Builds | one; three | three, all blocked by 158 | subagent |
| 18 | A summon's Dodge | change here; separate ticket | separate grilling ticket, widened to any creature | subagent |
| 19 | Does a turn-start firing count for `spell_damage`? | leave to the builds; count it as one resolution | count it, and block build 2 by build 1 | council seat raised it, main thread chose |
| 20 | Turn-start modifier whose source is down or gone | stop firing; keep firing while the modifier stands | keep firing, as a placed zone does | council seat raised it, main thread chose |
| 21 | Order against start-of-turn repeat saves | before; after | after | main thread |

Skipped gates: the user interview (auto mode) and the commit question (master's brief).

## Audit

Approved in round 2, by the Claude seat alone. Auto mode left out Gemini (4% of its 5-hour window left) and GPT (17 Copilot credits left).

| Round | Claude | Gemini | GPT | Problems |
| --- | --- | --- | --- | --- |
| 1 | APPROVE 8 | skipped | skipped | two minor, both fixed (rows 19 and 20) |
| 2 | APPROVE 9 | skipped | skipped | none |

Declined problems: none.
