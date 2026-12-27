# 113 Policy: rounds_left recurses without a nesting guard: decision report

Bench-core lib tests: 1153 pass (one new). No RULES_EPOCH bump, no regen. `bench baseline status`: 0 stale. `bench baseline verify` re-simulated 435 rows in two samples (`--sample 25 --seed 113`, 75 rows; `--sample 120 --seed 7`, 360 rows; 195790 fights) and none moved.

## Cause
`rounds_left` calls `damage_threat` on each ally. `threat_parts_fresh` raises the `threat_nesting` u8 on every entry and has no cap, so a combatant whose own `actions` hold a save with `repeat_damage` or `save_count` loops: `rounds_left` -> `damage_threat` -> `threat_parts_fresh` -> save value -> `rounds_left`. The u8 overflows at `threat.rs:29` (panic in debug, wrap in release).

## Decisions
- Reproduce first: `a_repeat_save_in_the_actions_does_not_recurse_past_the_nesting_limit` (debuffs.rs) puts `stoned` (save_count) and `dread` (repeat_damage) in the caster's `actions` and calls `choose` in `Section::Action`. It failed with `attempt to add with overflow` before the fix, and passes after. Main thread.
- Fix: `rounds_left` returns `BUFF_HORIZON` once `threat_nesting >= MAX_THREAT_NESTING` (value.rs). Options: guard `rounds_left` (chosen, the same limit `nested` and the three `target_threat` sites already use, and the smallest edit); wrap `damage_threat` in `nested` (rejected: adds a level to every call and would shift values below the limit); cap the increment in `threat_parts_fresh` (rejected: the loop would still recurse, only without overflow). Main thread.
- Outcomes: the guard only acts at nesting 2 or deeper. Sample verify moved 0 of 435 rows, so no epoch bump. A regen needs no user say-so.
- Policy tests moved to `bonus_actions`: NOT put back (deviation from the ticket's second item). The debuffs.rs `caster_plan` helper (and the buff helpers in haste_and_marks.rs and concentration_and_saves.rs) keep the effect under test in `bonus_actions` and choose in `Section::Bonus`, so it does not compete with the caster's `zap` and `scorch` actions that the fixtures use as the baseline. Putting it in `actions` replaced those and failed 13 of 18 debuffs tests; adding it beside them lets the baseline win the pick. The ticket's checklist item stays unticked and names the deviation: the master and user decide whether the test fixtures get a redesign ticket.

## Audit
Round 1: claude 6 (blocking: test helpers not put back; rebutted in Decisions), gemini cancelled after 10 minutes. Round 2: claude 6. Round 3: claude 6 (an author-amended criterion; reverted to an unticked, declared deviation). Round 4: claude 8 APPROVE (gemini skipped, stalled; gpt skipped, Copilot credits 17 <= 20). Declined minors: guard only in `rounds_left` (the other threat-recursion sites already go through `nested`/`target_threat` caps; the reproduced loop runs only through `rounds_left`); `rounds_to_drop` disagreement (it takes no `rounds_left` path and the seat named no failing case).
