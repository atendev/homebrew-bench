# Decision report: Forced Dash of a frightened creature

Ticket: [162](../tickets/162-forced-dash-of-a-frightened-creature.md). Auto mode. The main thread wrote the questions and recommendations; a sonnet grilling subagent decided them in one round.

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Model the lost action? | keep the clause; `while: [actions none]` | `while` in both entries | accepted |
| 2 | Fear's duration | one lost turn; `until_save` wis with concentration; concentration | `until_save` | accepted; subagent: record it as an assumption that the exit is met each turn, since one turn is a reachable outcome |
| 3 | Panicked's duration | `until_end_of_next_turn`; concentration; an invented save | `until_end_of_next_turn` | accepted; subagent added the concentration overhang and the saver bar notes |
| 4 | Share the action, not the duration? | yes; no | Yes | accepted; subagent: it is a cautious estimate, so state the ceiling beside it |
| 5 | Make the creature leave melee? | clause; price `move_away` in a `while`; new `flees` target | Clause | accepted |
| 6 | Batch walks the creature toward its foe | ignore; fix here; own ticket | Own ticket | accepted |
| 7 | `actions none` takes the Bonus Action too | accept; narrower target | Accept and note | accepted; its reason called this an understatement of the effect, but it overstates it, and the ticket says so |
| 8 | Live, where line of sight is known | agent clause; live-only switch | Agent clause | accepted |
| 9 | Intake rule | as in the ticket | Yes, flagged as inferred with its source | accepted, subagent added the source |
| 10 | Builds | one Fear build, a note on Eyebite's | Yes | accepted |

Decided by the main thread after the round: a cornered creature is let act by override in live; no vintage step for an entry edit, as 056 did.

## Evidence

[162-probe.py](162-probe.py) writes each shape as a homebrew entry and runs `bench batch --test-spell` on the level's spell panel. Run at 100 and 500 fights per panel member with `target/fast/bench` 0.1.111. Points, 95% interval. Each entry writes `dc: 0`, as the SRD entries do, and the engine puts in the caster's DC (the logs show "repeat save DC 15").

| Shape, 500 fights | Win lift | Single | Group | Casualties | Casts |
|---|---|---|---|---|---|
| today | -0.4 [-0.7, -0.1] | -1.0 | +0.2 | +0.3 | 128 |
| one-turn | +2.1 [+0.8, +3.4] | +3.4 | +0.8 | -1.4 | 2515 |
| save | +5.4 [+4.1, +6.8] | +6.7 | +4.1 | -4.6 | 2393 |
| save-flee (`move_away`) | -0.1 [-0.4, +0.2] | -0.5 | +0.3 | +0.2 | 142 |
| held | +12.1 [+10.6, +13.6] | +17.1 | +7.1 | -10.5 | 2002 |

Panicked-only (level 6, action repeat), 100 fights for each of six panel members: 0 casts today, 5 casts for one-turn and for held, lift 0.0 in all.

## Audit

APPROVE in round 2, auto mode with two seats (gpt skipped: 17 Copilot credits, below the limit of 20).

| Round | claude | gemini | Outcome |
|---|---|---|---|
| 1 | 8 | 8 | seven minor problems: five fixed (tie wording, clearing Panicked in live, extra action, fight counts, probe DC), two rebutted (movement is already in the limits; one turn is the minimum at any Speed) |
| 2 | 8 | 9 | both rebuttals stood; two new minor problems, declined |

Declined:

- The 0.75 price is not derived in the resolution: it is the `NO_ACTION_FACTOR` constant (`bench-core/src/tactics/read.rs:258`), recorded in ADR 0034.
- The live overrides are not shown to work: the Fear build must check them and write the exact commands, as its ticket says. The Eyebite build should do the same for Panicked.
