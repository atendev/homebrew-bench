# Decision report: Cast card prints an entry's `repeat`

Engine 0.1.108. Council: auto mode, single seat (claude, haiku), APPROVE 8, round 1. Gemini was out of weekly quota and Copilot had 17 credits.

| Question | Options | Choice | Who | Why |
|---|---|---|---|---|
| Card form | text line only; text line and JSON key | both, `repeat` key omitted when absent | implementer | Matches the card's other optional fields. |
| Line content | cost only; cost, command, level, slot | full line after `Targets:` | implementer | Live mode can act from the card alone. |
| Skill text | keep the named list; point to the card | point to the `Repeat:` line, in `live-mode.md` and `spell-summons.md` | ticket | The ticket asks for it. |
| Version | keep 0.1.107; bump | 0.1.108 with a changelog line | implementer | Card output changed. No outcome moves, so no epoch or regen. |

Declined: none. One minor audit point (other copies of the list in the skill) was rebutted: the remaining SRD names are intake examples (`spell-summons.md` lines 8 and 29) and the batch policy's repeating spells (`batch-mode.md` line 68), neither naming an action cost.

Skipped gate: no requirements confirmation (runner override).

Evidence: full `cargo test` exit 0, clippy clean, and `bench spell` on the built binary showed Bonus Action for Spiritual Weapon, Action for Call Lightning, no line for Fireball.
