# Decision report: Build the Command and Compulsion entries

Ticket: [259](../tickets/259-build-the-command-and-compulsion-entries.md).

## Build decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Command's old clauses (the word list, the upcast sentence) | keep; replace with the "live adds" text | Replaced: the options and `scaling` already say both. Clauses for Drop, Approach and Flee | agent |
| Intake line for `controlled` | write it now; say there is no key yet | No key yet, keep as a clause. 261 updates it | agent |
| Proof that a tie goes to `halt` | any duel; a target immune to Prone | Immune to Prone: elsewhere the planner scores `grovel` above `halt` | agent |
| Held shell command (a stray line) | run it; skip it | Skipped, made the edit with the file editor | user |

## Audit

COUNCIL APPROVE, round 1. claude (claude-opus-5-6) 8, gpt (Copilot `default`, model unknown) 8. gemini skipped: weekly quota used up. `gpt-6.1-sol` is no longer advertised, so the seat ran on Copilot's `default`.

| # | Seat | Problem | Outcome |
|---|---|---|---|
| 1 | claude | Compulsion note still said Charmed is priced at 0.5 | Fixed, row regenerated |
| 2 | claude | A spell action with id `command` is taken as the built-in summon order when the caster holds `bonus_action` summons (`bench-core/src/engine/summoned.rs`) | Declined: older than this ticket and needs engine code; surfaced as a ticket |
| 3 | gpt | The note quotes party level 7, but 206 says level 4 | Rebutted: 206 means spell level 4; its report table lists the same numbers at party level 7 |
