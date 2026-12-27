# Decision report: Build Fear's lost turns

Ticket: [211](../tickets/211-build-fears-lost-turns.md). Build ticket, no grilling; the design came from [162](../tickets/162-forced-dash-of-a-frightened-creature.md).

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Where do the tests go? | new file; `no_actions.rs` | `no_actions.rs`, casting the shipped SRD `fear` entry under current live settings | implementer |
| 2 | How to word the two agent clauses, now the engine takes the action | keep them; rewrite | rewritten: movement and dropped items, the cornered exception, the line-of-sight limit on the save | implementer |
| 3 | Do the two live overrides work? | - | yes, driven with the real binary. A restore takes two commands, because overriding the condition does not bring back its `actions` block | implementer |
| 4 | A cornered creature: re-add the block when? | at every turn end; once it can move | once it can move | audit, claude seat |
| 5 | Are 162's +5.4 and +12.1 still true on 0.1.113? | quote them as old; re-measure | re-measured at 500 fights a member: identical. The note says 500 fights and 0.1.113 | implementer |

Skipped gate: the runner's confirmation gates (none needed for this build). No epoch, policy or vintage step, as 162 decided.

## Evidence

- `cargo test`: all pass (bench-core lib 1410). The two turn-end tests failed before the entry edit; the concentration and immunity tests also pass without it, and guard behaviour.
- `bench baseline status --spells` named one stale row, Fear's. After `scripts/regen.sh generate --spells`: 0 of 593 stale.
- The row: win lift -0.5 to +1.5 [-1.5, +4.5], casualties +0.2 to -3.2, casts 38 to 487. At 100 fights the interval spans zero; the 500-fight probe of the same shape gives +5.4 [+4.1, +6.8], and at 100 fights the probe reproduces the row exactly.

## Audit

APPROVE in round 2, auto mode with two seats (gpt skipped: 17 Copilot credits, below the limit of 20). Round 1: claude 8, gemini 8. Round 2 (claude only, on the fixed hunk): 8. Gemini read the fixed text in round 1, since it was committed while that seat was running.

Fixed: the cornered-creature timing sentence. Gemini's one note was only that the saved diff file predated that fix.

Declined:

- The clear command does not say to read the index first: the same Fear bullet says `active_modifiers` is read from the encounter's state file.
- Re-adding the entry could drop others: the same bullet says each override replaces a whole list, so keep the entries already there.
