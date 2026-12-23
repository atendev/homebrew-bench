# Ticket 120 decision report

## Decisions

1. Where does the recursion go unbounded?
   - Finding: `threat` -> save valuation -> `concentration_keep` -> `ranked_opponents(foe)` -> `threat`. Nothing on that path checks the nesting limit. Untied effects go through `rounds_left`, which ticket 113 already guards, so only concentration-tied ones still overflowed.
   - Reproduced by pushing the effect into `actions` in the test helper `effect_plan`: the three tests the ticket names panicked at `threat.rs:29`. The helper was then restored, since ticket 119 keeps it standalone on purpose. Main thread.

2. How to bound it?
   - Options: (a) `concentration_keep` returns a default at the nesting limit; (b) a hard depth cap in `threat_parts_fresh`; (c) `threat_parts` writes zero into its cache slot before computing, so a re-entry reads zero.
   - Choice: (c). Main thread. (a) changes values that terminate today. (b) can cut long chains that do not cycle, and a cycle could branch at every level up to the cap.
   - Why no outcome moves: every level from `MAX_THREAT_NESTING` up behaves the same, so re-entering that slot for the same combatant would repeat forever. Only computations that crash today can read the zero. No `RULES_EPOCH` bump, no rules vintage step, no regen.

3. Could a release build have terminated these cycles through `u8` wrap-around? (council claude seat, round 1, blocking)
   - Rebutted by running the unfixed code under `cargo test --release`: stack overflow, SIGABRT. Accepted by the seat in round 2.

## Evidence

- The extended test `a_repeat_save_in_the_actions_does_not_recurse_past_the_nesting_limit` overflowed before the fix and passes after. It covers tied and untied effects, held by one side and by both.
- `cargo test -p bench-core --lib`: 1183 passed, 2 ignored. Slow calibration test: passed.
- Release `bench baseline check --spells`: ok. `bench baseline verify --sample 15`: 45 rows, 20,290 fights, all reproduce.
- Skipped: the CLI and full test tiers (no CLI change), `scripts/slow-tests.sh` (the test is a tactics unit test that runs in milliseconds), and the equality pass (the argument in decision 2 plus the canary).

## Audit

Two seats, auto mode (GPT out of credits). Round 1: claude 6 (decision 3), gemini 8 APPROVE. Round 2: claude 8 APPROVE. gemini's round 1 approval stands because the code did not change.

Declined minor problems:
- gemini: a chain of about 254 distinct combatants with no cycle could still overflow the `u8`. No encounter is near that, and `saturating_add` would hide a broken invariant.
- claude: inside a cycle, a cached value depends on which member was asked first. It is deterministic within one decision, and these cycles crashed before.

## Gates

Commit gate: the master's brief says commit every time, so no question was asked. CI skipped on the same brief.
