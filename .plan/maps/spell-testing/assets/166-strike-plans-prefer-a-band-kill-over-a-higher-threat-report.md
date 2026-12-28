# 166 decision report: kill or hurt

Documents only. No code, data or baseline changed. A temporary probe test measured the numbers and was removed.

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Kill a lower threat or hurt a higher one? | weigh the two; always take the kill; keep today's rule | Weigh the two | user, as recommended |
| Which uses weigh? | only Hit Point kills; every single-target use; every Hit Point band | Only Hit Point kills | user, as recommended |
| A kill that can fail | weigh by the chance; only certain kills | Weigh by the chance | user, as recommended |
| Does `drop_to_zero` in a band count as a kill? | yes; only `dies` | Yes. It also takes the target out of the fight, and homebrew often words a kill that way | main thread |
| Control in the comparison | add it; ignore it | Add it. The planner already prices control in threat | main thread |
| Several killable targets | most danger removed; highest threat | Most danger removed, then threat order | main thread |
| Today's pick is killable too | keep it; compare all | Keep it. The question was only about a top threat above the band | main thread |
| A Multiattack that kills without the band | switch; do not | Do not. The user limited the rule to Hit Point kills | main thread |
| Score of a switched plan | its own; the higher of its own and today's pick's | The higher, so switching target never makes the actor drop the use | main thread, after the gemini seat's finding |
| Staleness | feature epoch; policy version | A `kill_bands` feature epoch, since only fights with such an ability can move | main thread |

## Evidence

- Probe output (`choose`, ogre with the miniature Slaying Bow at DC 30, targets at 250 and 90 HP): threat A 29.2, expected damage 54.0; threat B 1.9, 4.9, 9.8 and 19.5 for 1d4, 1d12, 2d12 and 4d12. A was picked every time.
- Kill bands in shipped data: `power-word-kill` in `data/spells/effects.json` and `slaying-bow` in `data/fixtures/solar.json`. `divine-word` has them too but is an area, which `strike_plan` does not plan.

## Audit

council-audit, auto (two-seat; gpt skipped: Copilot credits 17 <= 20).

- Round 1: claude APPROVE 8, gemini DISAPPROVE 6. Fixed: the ward and picked-parts checks now cover today's pick too; the switched plan's score; danger capped at threat; missing tests; the Multiattack known limit; "Kill band" added to `CONTEXT.md`.
- Round 2: claude APPROVE 9, gemini APPROVE 10. Result: APPROVE. Nothing declined.
