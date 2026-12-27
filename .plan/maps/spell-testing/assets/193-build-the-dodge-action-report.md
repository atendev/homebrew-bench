# Decision report: Build the Dodge action (193)

Audit: APPROVE, round 1, single mode (claude haiku seat, 8). Gemini skipped (weekly quota used up). GPT skipped (17 Copilot credits left). Gate: the master's brief says commit every time, so no question to the user.

The design is ticket 171's. These are the choices left to the build, all made by the implementer.

- **Where the built-in lives.** `engine/action.rs` `dodge`, next to `disengage`. An uncommanded summon reaches it through the summon intercept hook, which now takes `extra`. Any other creature reaches it when `find_action` finds no ability with id `dodge`. Alternative considered: a second intercept hook, rejected because the stat block lookup belongs with `find_action`.
- **What counts as the creature's own `dodge`.** Anything `find_action` returns: actions, bonus actions, reactions and feature-granted actions.
- **Speed 0 note.** The event reads "<id> takes the Dodge action (no effect while its Speed is 0)".
- **Version.** Engine 0.1.103 with a changelog line, as earlier tickets did. Batch policy stays v19.
- **Vintage-hash test.** Compares against the state the old code produced (only `action_used` set), since the old code path cannot run beside the new one.

Declined minor problems from the seat:

- The vintage test compares a hand-built expected state: that state is exactly what the old branch writes, and the branch is unchanged.
- The ADR 0012 reason for `command` valued against a Dodge worth 0 has no code in the diff: it records ticket 171's decision.
- "No row goes stale" is not shown by the diff: `bench baseline status` reports 0 stale rows.

Checks: `cargo test` 1410 passed; `bench baseline verify --sample 40 --threads 4` ok (120 rows); no test over 10 s; `dodge` driven through the CLI.
