# 156 Creatures that leave the fight: decision report

Auto mode. The main thread wrote the questions and recommendations. A sonnet grilling subagent (no code changes) decided them over two rounds. It accepted every recommendation and raised five follow-ups after round 1 (state left behind, target selection, band order, revival, status text), which became round 2.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | One mechanism or two | one; split by "can it come back" | Split: `seal` or `vanishes` |
| 2 | State for never back | new `Departed`; widen `Vanished`; Dead; endless seal | Widen `Vanished` |
| 3 | Effect shape | `vanishes {creature_types?}`; `leaves_fight`; second save gated by type | `vanishes`, type list on the effect |
| 4 | Concentration on leaving | ends; holds | Ends, a judgement against the strict rule |
| 5 | Placement | as `dies`; also `on_hit` and saveless | As `dies` |
| 6 | Fight on the home plane | assume not; encounter setting; clause only | Assume not, stated in a clause |
| 7 | Banishment's full minute | clause; `after: vanishes` on the seal | Clause |
| 8 | Win and casualties | ordinary win; `won_by_banish` flag | Ordinary win, no casualty |
| 9 | Planner value | sum; terminal effect alone | Terminal effect alone, for `dies` too |
| 10 | Short seals and the win rule | win at once; fight goes on | Goes on (amends 082 and 119) |
| 11 | Gold dragons' Banish | build; clause | Build after seal escapes |
| 12 | Legendary Resistance | solve here; own ticket | Own ticket, known bias meanwhile |
| 13 | Plane Shift, Blink, Etherealness, Dismissal, swallow | model; clause | Clauses; swallow out of scope |
| 14 | Effects left behind | as `dies`; end every condition it caused | As `dies`, plus the `prune` fix |
| 15 | Coming back | heal or revive; never | Never, except by the DM |
| 16 | Status text | as dead; its own | Its own: "is sent away" |
| 17 | Order in Divine Word | bands first; trip first | Bands first |
| 18 | Who builds the effect | own ticket before 153; inside 153 | Own ticket, blocking 153 |
| 19 | Who builds the short-seal rule | 163; the 098 draft | 163 |
| 20 | Versions | bump; none, checked by verify | None for the effect. A vintage step for the `prune` fix (council, round 1) |
| 21 | Records | new ADR; bullets in 0005 and 0026 | Bullets, when built |

Main thread refinement after round 2: in live, a creature already on its home plane is put back by override alone. `bench undo` then recasting would send it away again.

## Evidence

- Vanished is skipped in initiative (`bench-core/src/engine/turn.rs:225`), is not Active in the win check (`bench-core/src/batch/fight.rs:168`) and is not in the casualty filter (`fight.rs:154`).
- `prune` tests only `Dead` (`bench-core/src/engine/zone.rs:347`), so a vanished aura bearer keeps its aura.
- `dies` in shipped data: Power Word Kill (`data/spells/effects.json:2877`) and Solar (`data/fixtures/solar.json:103`), each alone in its band.
- `legendary-resistance` and `magic-resistance` are `unmodeled` with `default_resolution: skipped` (`data/fixtures/balor.json`), and no source file under `bench-core/src` or `bench/src` mentions `legendary_resistance`.
- The seal lines come from tickets 082 and 119 and the ADR draft on branch `t3/build-sealed-off-enclosures-4`, which is not merged.

- No `summon` effect exists in `data/spells`, `data/fixtures` or `data/party` (searched as JSON keys), so no baseline row has a vanished creature.

## Audit

Claude seat only (haiku), since Gemini and GPT have no quota.

- Round 1: DISAPPROVE, 6. Blocking: the `prune` fix can change a live fight, so `AGENTS.md` asks for a vintage step. Fixed. Minor: the decisions are not marked as unconfirmed by the user. Rebutted: the Resolution's second paragraph says a sonnet subagent decided them in auto mode, which the user chose for this ticket.

- Round 2: APPROVE, 8, no problems. None declined.

## Gates

- Wayfinder user interview: replaced by the grilling subagent (auto mode).
- Commit gate: committed without a question, as the master's brief says. CI skipped. No engine code, no regen, so no tests were run and there was no code to deslop.
