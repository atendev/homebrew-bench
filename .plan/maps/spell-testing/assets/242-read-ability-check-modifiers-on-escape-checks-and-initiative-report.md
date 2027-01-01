# Decision report: ability check modifiers on escape checks and Initiative

All choices were made by the agent running the ticket.

| Question | Options | Choice |
| --- | --- | --- |
| Which sources count? | modifiers only; also Poisoned and lighting traits; also other conditions | Modifiers, Poisoned (ticket 233) and lighting traits on `ability_checks`. Frightened, Invisible and Incapacitated are surfaced as a new ticket. |
| How does a pre-cast reach Initiative? | cast before the roll; roll again afterwards | Roll the second d20 afterwards and move the creature. Summons need the order to exist when they are pre-cast. |
| What does `best` pick? | higher modifier; higher chance | Higher chance, then higher modifier. |
| Epoch | raise `RULES_EPOCH`; new feature | New `CheckModifiers` feature, so only rows with Poisoned or an `ability_checks` entry reran. |
| `bench add --face` with Advantage | second die; entered face stands | The entered face is the player's kept die. |

## Audit

Council, claude seat only (`claude-opus-5-6`). Gemini skipped: weekly quota used up. GPT skipped: Copilot credits 17 <= 20.

- Round 1: DISAPPROVE 7. Fixed: `bench add` did not read the sources; ADR 0005 was out of date; test gaps.
- Round 2: APPROVE 9, no problems.

Declined: a rerolled creature goes after others with an equal total. `bench add` already places a late roll that way, and the state does not store how ties are grouped.

## Proof

- `cargo test`: 1,838 passed.
- `bench baseline status --spells`: no stale rows. Rows run: panel 169, spell table 490, curve 200.
- `bench baseline verify --sample 40`: 120 rows matched (run before the `bench add` fix, which batch fights never reach).
- `scripts/slow-tests.sh`: no test over 10 s.
