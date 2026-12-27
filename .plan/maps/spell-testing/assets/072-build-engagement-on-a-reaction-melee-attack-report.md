# Decision report: 072 Build engagement on a reaction melee attack

Build ticket, auto mode, one implementer (main thread, sonnet). Council audit: claude (haiku), gemini, gpt seats. Used the runner's gate, not the repo's own ticket loop.

## Decisions

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | Where does the check sit? | (a) a helper `reaction_melee_cannot_reach` filtered beside `spell_cast_in_range` in `spell_cast_windows`; (b) inside `reaction_refusal` | (a), as 071 decided: the policy never sees the option and live mode already refuses unlisted answers | implementer |
| 2 | What counts as melee? | (a) top-level `attack` with no range, or the same among the top-level effects of a `cast`'s bound spell (via `bound_cast_effects`); (b) recurse into riders | (a), as 071 decided; `move_then_attack` and thrown attacks fall out because they are other variants or carry a range | implementer |
| 3 | Engagement test | (a) `within_5_feet` (either list holds the other); (b) a new predicate | (a): the one reading ADR 0017 already uses for `within_feet` | implementer |
| 4 | Failed spell-book load inside the check | (a) read as "no melee", option stays listed; (b) propagate an error | (a): the SRD book is embedded at compile time and a failing book makes every cast error first; the function returns a bool and `spell_cast_windows` has no error path | implementer; claude seat raised it as minor, declined |
| 5 | Existing test that pinned the old behavior (`a_melee_reaction_attack_on_a_caster_it_is_not_engaged_with_still_resolves`) | (a) rewrite to pin the new rule; (b) delete | (a): renamed `..._resolves_when_engaged_and_is_not_offered_when_not`. Unengaged, a `Take("smite")` answer errors as an unlisted option and the window lists only `counterspell`; engaged, the attack resolves | implementer; gemini seat's minor problem fixed (assertion added) |
| 6 | Version | engine 0.1.71 to 0.1.72 in `Cargo.toml` and `Cargo.lock`; policy stays v10 | as 071 decided | implementer |
| 7 | Baseline regeneration | panel, then curve, then `--spells`, release binary, `nice -n 19`, `--threads 4`, one at a time, not batched with other regen tickets | `git diff -U0 data` shows exactly three changed lines, all `engine_version` 0.1.71 to 0.1.72 in `curve.json`, `spell-lift.json`, `spell-panel.json`. No cell or win count moved | implementer |
| 8 | Records | ADR 0019 as-built bullet (replaces the known limit, lists the six limits), ADR 0017 Consequences line, CONTEXT.md Reaction trigger entry, live-mode docs line, CHANGELOG entry | all five written; gemini seat caught a stale "surfaced apart" sentence left in the v10 bullet, deleted | implementer |

## Tests

Nine new tests plus one rewritten: engaged lists the option; unengaged drops it; reach 10 unengaged dropped (engaged kept); thrown kept; ranged kept; `move_then_attack` kept; bound Shocking Grasp dropped unengaged and kept engaged; counter plus melee mixed option dropped whole unengaged; one dropped option leaves the other options listed; a save-only reaction and a no-melee reaction unchanged unengaged. `cargo test --workspace`: all pass (783 in `bench-core`).

## Audit

Round 1: claude 8 APPROVE, gemini 8 APPROVE, gpt 10 APPROVE, no blocking problems.
- claude, minor: `book_of(state).ok()` fails open on a book load error. Declined (decision 4). The claude seat re-read the reason in round 2 and accepted it.
- gemini, minor: stale ADR sentence. Fixed.
- gemini, minor: test name said "no window" while the counterspell still opens one. Fixed.

Round 2 (confirming the two fixes): claude 9 APPROVE, gpt 10 APPROVE. The gemini seat failed on its quota (resets in about 68 hours), and the retry would fail the same way, so it sat out as skipped; its two round 1 problems were fixed and the claude and gpt seats re-read the fixes. Final: `COUNCIL APPROVE | round 2 | claude 9 | gemini skipped (8 in round 1) | gpt 10`.

Declined minor problems: one (decision 4).

Skipped gates: the commit question to the user (the master's brief says commit without asking); CI (the master runs it on the merged batch).
