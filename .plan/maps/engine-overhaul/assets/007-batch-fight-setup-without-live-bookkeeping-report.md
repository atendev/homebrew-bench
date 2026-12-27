# Report: batch fight setup without live bookkeeping

Branch cut from 8f2df56. Council: round 2 APPROVE (claude 8, gemini 9; gpt skipped, Copilot credits 18).

## Decisions

1. **Where the split sits.** Options: (a) `build` as one function that `live::start` wraps; (b) a shared `setup` that stops before initiative, with `build` and `start` each rolling it. Chose (b), by the implementer. Live needs `run_engine` (trial clone, dice and reaction prompts) and `event_line` for its log, so it cannot share the roll. Batch uses `PcDice::Engine` and no pre-casts, so a direct `engine::step` draws the same values.
2. **Direct `engine::step` in `build`.** `run_engine` clones the whole state for a prompt-safe trial. Batch never prompts, so `build` steps in place and resets `player_dice` and `reactions` to default afterwards, as `run_engine` does. Equality pass proves the RNG order.
3. **`build` refuses `PcDice::Ask`.** Gemini round 1, minor: a prompt-producing spec would silently diverge. Fixed by returning `LiveError::Invalid`. Implementer.
4. **`side` and `farther` moved to `encounter.rs`.** `setup` needs them. `side` is `pub(crate)` because `live` still uses it.
5. **Batch tests keep `live::start`.** They are test setup and want a saved-style state. Non-test batch code has no `live::start` call.
6. **Nine rule flags left in place** at the `StartSpec` literal, per the ticket.
7. **Timing figure.** Wall time was noisy (two siblings building, load 10 to 16), so user CPU is the figure: best of 3, 19.3 s to 13.2 s.

## Audit

- Round 1: claude APPROVE 8, gemini DISAPPROVE 7. Gemini's blocking item (timings.md absent) was a brief error: the diff file covered `bench-core/` only. Rebutted, gemini dropped it in round 2.
- Declined minor: claude, equivalence rests on cmp and journey runs and one unit test fixture. The cmp runs cover every fixture and panel member.
- Fixed minor: blank lines left in `live.rs` imports; `PcDice::Ask` refusal.

## Evidence

- `cmp` identical: curve (threads 1 and 4), panel, spells, `--fights 1`.
- Live journey output identical, replay `matches: true`.
- `cargo test --no-fail-fast -p bench-core -p bench`: 1028 lib tests pass, all other suites pass except the two known stale spell baseline tests.
- New test `live::tests::build_matches_start_without_the_bookkeeping`.

## Surfaced

None.
