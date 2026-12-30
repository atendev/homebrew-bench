# Decision report: Caster-directed control spells

Ticket: [206](../tickets/206-caster-directed-control-spells.md). Auto mode. The main thread wrote the questions and recommendations; an opus grilling subagent decided them in two rounds. Nothing was marked "needs the user".

## Round one

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | One mechanism or three? | a per-turn order menu for all; each by its text | Each by its text | accepted |
| 2 | Command | Grovel only; Halt and Grovel; all five words | All five, `halt` first | accepted; subagent reordered them so a tie never picks Approach |
| 3 | Flee's Opportunity Attacks | engine work; agent clause | Agent clause | accepted |
| 4 | Dominate in batch | no effect; lost turns; `controlled`; change `side_id` | `controlled` | accepted; subagent found the other side comparisons |
| 5 | A controlled creature's reactions | `reactions: none`; batch policy rule | Policy rule | subagent, against the recommendation: live must allow the paid Reaction |
| 6 | Planner worth | 1.0 threat; threat prevented plus damage dealt | Both terms | accepted; subagent: only against a former ally in reach |
| 7 | What it may do in batch | everything; attacks only | Attacks, saves and areas | accepted; subagent added no legendary actions and no Opportunity Attacks on it |
| 8 | Type limits, Dominate Beast, save Advantage | clause; a field | Limits and entry yes; a field | subagent, against the recommendation: the ignored Advantage inflates every Dominate |
| 9 | Compulsion | no entry; Charmed and clauses; Speed 0; lost turns | Charmed and clauses | accepted; subagent added the two notes |
| 10 | Who runs the bearer in live | see ticket | Caster's controller orders | accepted; subagent: no order means its usual controller |
| 11 | Intake rules | see ticket | Yes, flagged as inferred | accepted; subagent narrowed `controlled` and menus |
| 12 | Build split | one to three tickets | Command and Compulsion together, Dominate alone | accepted; the save field became its own ticket |
| 13 | Records | ADR 0034 bullet; new ADR | New ADR and a glossary term | subagent, against the recommendation |

## Round two

| # | Question | Choice | Who |
|---|---|---|---|
| R1 | Shape of the save field | `advantage: "fighting"`, first save only | accepted, details added |
| R2 | Leftover engagements | cleared when the last control ends | accepted, details added |
| R3 | Scope of the acting side | the acting path only | accepted; subagent added the mid-turn rule and `behavior.rs` |
| R4 | Price | hold chance x (threat + damage next turn) | accepted, "this turn" corrected |
| R5 | No former ally standing | does nothing | accepted; subagent: walks if one stands out of reach |
| R6 | Two controllers | newest wins | accepted |
| R7 | Bias notes | see ticket | accepted, three added |
| R8 | Charmed and the charmer; legendary Command | a ticket; a note | accepted |
| R9 | Versions | no vintage step, no policy bump, feature epochs at 0 | subagent, against a policy bump |
| R10 | Gate on the new rows | compare intervals; casts over fights with a legal target | accepted, threshold corrected |

## Evidence

[206-probe.py](206-probe.py) writes each shape as a homebrew entry and runs `bench batch --test-spell`. Binary: `target/fast/bench` 0.1.135. Points, 95% interval.

| Shape | Fights per member | Party level | Win lift | Single | Group | Casts |
|---|---|---|---|---|---|---|
| command-today | 300 | 1 | never cast | | | 0 |
| command-halt | 300 | 1 | +5.1 [+3.6, +6.7] | +10.3 | +0.0 | 3574 |
| command-grovel | 300 | 1 | +6.2 [+4.7, +7.8] | +12.4 | +0.1 | 3704 |
| command-grovel-long (Prone a turn longer) | 300 | 1 | +7.8 [+6.3, +9.3] | +15.0 | +0.7 | 3705 |
| command-five | 300 | 1 | +6.1 [+4.6, +7.7] | +12.2 | +0.1 | 3704 |
| dominate-4-today | 100 | 7 | -0.5 [-1.1, +0.1] | -1.0 | +0.0 | 70 |
| dominate-4-lost-turns | 100 | 7 | +0.3 [-0.5, +1.2] | +0.7 | +0.0 | 97 |
| dominate-5-lost-turns | 100 | 9 | +0.0 | +0.0 | +0.0 | 6 |
| dominate-8-lost-turns | 100 | 15 | never cast | | | 0 |
| compulsion-charm | 100 | 7 | -0.5 [-1.3, +0.3] | -1.0 | +0.0 | 110 |
| compulsion-pinned | 100 | 7 | -0.3 [-1.1, +0.4] | -0.7 | +0.0 | 110 |
| compulsion-lost-turns | 100 | 7 | +1.1 [-0.0, +2.2] | +2.3 | -0.2 | 193 |

Command by party level, 300 fights per member, win lift (single / group), casts:

| Party level | Today | Halt | Five options |
|---|---|---|---|
| 1 | never cast | +5.1 (+10.3 / +0.0), 3574 | +6.1 (+12.2 / +0.1), 3704 |
| 3 | +0.7 (+0.4 / +1.0), 509 | +3.6 (+3.2 / +3.9), 3930 | +3.6 (+4.6 / +2.6), 4487 |
| 5 | -0.1 (-0.4 / +0.3), 131 | +2.4 (+2.1 / +2.6), 2557 | +5.4 (+7.0 / +3.7), 4663 |
| 7 | +0.1 (+0.1 / +0.0), 135 | +1.3 (+2.7 / -0.1), 749 | +1.1 (+2.2 / -0.1), 1219 |
| 9 | +0.0, 3 | -0.3 (-0.7 / +0.1), 140 | +0.7 (+0.2 / +1.2), 817 |
| 11 | +0.0, 1 | +0.1 (+0.1 / +0.1), 323 | +0.7 (+1.1 / +0.3), 899 |
| 13 | +0.0, 7 | -0.2 (-0.2 / -0.3), 176 | +0.3 (+0.2 / +0.4), 933 |
| 15 | +0.0, 3 | -0.2 (-0.2 / -0.2), 272 | +0.4 (-1.0 / +1.8), 863 |
| 17 | never cast | -0.0 (+0.0 / -0.1), 81 | +0.1 (-0.2 / +0.3), 287 |

The dominate shapes carry no creature type limit. `controlled` itself is not measured: no engine code was written.

Live check, isolated home, `bench start ogre ogre party=knight`: `move ogre-1 engaged --target ogre-2`, then `action ogre-1 greatclub ogre-2` hit for 14 damage.

## Audit

APPROVE in round 1, two seats (gpt skipped: 17 Copilot credits, at or below the limit of 20).

| Round | claude (claude-opus-5-6) | gemini (gemini-4-neon) | Outcome |
|---|---|---|---|
| 1 | 8 | 8 | four minor problems, all fixed: Command rows by party level added above; the reaction window and `turn_start.rs` added to the acting side; `advantage: "fighting"` named for `dominate-beast` |

Declined: none. Decided by the main thread while fixing: the spell-cast reaction window reads the acting side.
