# 219 decision report: build the can't-approach rule

The design came from 212. Build choices, all by the implementer:

| Question | Choice |
|---|---|
| Where the shared check lives | `engine::fear_bars` and `engine::band_between`; the planner's band reading now calls the latter |
| move-then-attack refused before anything is spent | Check in `action_refusal` (now takes target ids), and again at resolve time for nested and legendary paths |
| Planner and move-then-attack | A move-then-attack ability skips a barred target, like a melee plan |
| ASSUMPTION line for move-then-attack | Logged too, since it is a move |
| Fallback reason when every opponent is barred | "it can't approach any opponent it fears" |

Evidence: `cargo test` 1535 pass, 6 ignored (before the last test-only commit; the 14 fear tests rerun and pass). Before the regen, `baseline status --spells` named 5 stale spell-lift rows, all Fear and Conjure Fey; the curve and panel were current. After it, `baseline check` passed and `verify --sample 40` verified 120 rows. No new simulation test, so `slow-tests.sh` was not run.

## Audit (two seats; gpt skipped, Copilot credits 17)

Round 1: claude 7, gemini 7, both DISAPPROVE: the verify run was unfinished, the replay test only showed determinism, and the untargeted case had one source. All fixed.

Round 2: APPROVE, claude 8, gemini 9. Declined three minor points from claude: the test clears `conditions` before hashing because the two states differ there by construction; the round 2 diff held only the test commit because the engine code was judged in round 1; saved-state replay is covered by `tests/saved_states.rs`, which passed.
