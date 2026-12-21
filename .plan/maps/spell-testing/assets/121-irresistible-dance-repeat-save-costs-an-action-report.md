# Report: Irresistible Dance repeat save costs an action

Auto mode. The main thread wrote the questions and recommendations; an opus grilling subagent decided. Status: approved by the council in round 2.

| # | Question | Options | Decision | Maker |
| --- | --- | --- | --- | --- |
| 1 | Worth adding? | yes; keep the free save | Yes | recommendation, accepted |
| 2 | Expression | (a) `{save: wis}` as an `escape` check; (b) a flag on `until_save`; (c) a new effect | (a), only for saves that end a condition; legal on `seal.escape`; works with `repeat_saves` off | accepted, scope added by the subagent |
| 3 | The roll | saving throw; flat check | Saving throw, with the roll split from the `repeat_save` event; an automatic failure spends the action | accepted, corrected by the subagent |
| 4 | Several conditions in one save | end one; end the group | End one; refuse a second `save` escape, and a `save` escape on `until_save` | accepted, second refusal added by the subagent |
| 5 | `while` tied by name and source only | leave; tie to the ability | Tie to the ability, recorded on both sides (the recommendation as written would have dropped every `while` modifier) | corrected by the subagent |
| 6 | Caster value | ignore `while`; value it; discount by escape chance | Value it, add the `attacks_against` Advantage term, no discount, because the target seldom tries in batch (row 7) | accepted, reason corrected after audit round 1 |
| 7 | Target's batch rule | keep; longer horizon | Keep, bias recorded: close to inert unless Speed 0 leaves the target nothing useful in reach | accepted, bias restated after audit round 1 |
| 8 | Passed first save | agent clause; an `on_success` list | Agent clause | accepted |
| 9 | Speed 0 for the dance | keep; drop | Keep, noted in the clause | accepted |
| 10 | Records | ADR; bullet | Bullet in ADR 0005 and CONTEXT, at build time | accepted |
| 11 | Build tickets | one; split | One. The recommended single spell-baseline regen was wrong: a policy bump stales every row (ADR 0033) | corrected by the subagent |
| 12 | Order against Build seal escapes | block; free | No block, never in parallel | raised by the subagent |
| 13 | Concentration after the escape | end; leave | End when nothing else is held, through 163's helper if it exists | raised by the subagent |
| 14 | Existing test | rewrite; keep | Rewrite in the build | raised by the subagent |

## Evidence

- Counted from `data/srd/2024/5e-SRD-Monsters.json`: 49 of 341 monsters are immune to Charmed, 14 of 55 at CR 10 and up. The non-immune CR 10+ monsters pass a Wisdom save against DC 17 55% of the time on average.
- `data/baseline/spell-lift.json`: the spell's one row (party level 11) is `never_cast`.
- `data/spells/effects.json`: `stinking-cloud` is the only entry with `while`.
- No code was written or run for this ticket.

## Skipped gates

No interview with the user (auto mode). No CI (the master runs it).

## Audit

Single-seat council (Claude, opus). Gemini had 3% of its 5-hour window left and Copilot 17 credits, both under the council's limits, so both seats were skipped.

- Round 1: APPROVE, 8, three minor problems, all fixed. The batch bias was understated (the escape is close to inert for a target with a usable plan), the reason for no caster discount was wrong, and three line citations were off by 2 to 5.
- Round 2: APPROVE, 9, no problems.
- Declined problems: none.
