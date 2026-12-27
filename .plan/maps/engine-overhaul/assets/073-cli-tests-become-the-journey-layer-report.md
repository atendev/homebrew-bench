# 073 CLI tests become the journey layer: decision report

## Result

- Binary runs across `cargo test -p bench --test cli`: **237 before (50 tests incl. 2 ignored), 176 after (39 tests, 37 run, 2 ignored)**. Counted by wrapping `Command::new(CARGO_BIN_EXE_bench)` and logging each call per test thread.
- `cargo test -p bench-core --lib`: 1126 pass, 2 ignored. `cargo test -p bench --test cli`: 37 pass, 2 ignored.
- `scripts/slow-tests.sh`: no test over 10 s, no new entry.
- Audit: council, two seats (Gemini and Claude; GPT skipped, Copilot credits 17 <= 20). Round 1 Gemini 8 / Claude 5 (4 blocking). Fixes, then round 2 Claude 7 (one blocking), round 3 Claude 8 approve, round 4 Gemini 9 approve. Final: APPROVE, claude 8, gemini 9.

## Decisions

1. **Merge the seven live tests into one journey test** (`a_live_encounter_runs_from_start_to_a_log_that_replays`: start, nimble escape, override and its invalid paths, `--clear`, standing assumption, undo and same dice, public log, replay, second encounter in workspace output). Options: keep seven tests, or one journey. Chose one (implementer): the ticket asks for one test per journey. The rules stay in core live tests.
2. **Pairs cut at the CLI, rule kept in core** (the CLI keeps envelope and exit code):
   - `cli:384` reproducible batch, core `batch.rs:1875`
   - `cli:408` unresolved abilities, core `unresolved_abilities`
   - `cli:971` assumption on an ability with nothing to resolve, core test of the same name
   - `cli:497` spell lift, core `spell_lift.rs:980` plus a new batch test
   - `cli:769` multiattack cast, core `stat_block.rs:613`
   - `cli:746` roll modifier, core `stat_block.rs:754`
   - `cli:950` live cast fly "refused spends nothing", core `live/tests/casts.rs:73`
   - `cli:283` legendary usage, core `legendary_actions_spend_their_own_usage` plus a new lich cooldown test
   - `cli:686` embedded tables, core `embedded.rs:178`
3. **Merged tests**: monster report (384+710), homebrew monster (408+451), homebrew spell batch (497+553+595), baseline check plus curve dry-run plus fixture selector. "Replay reproduces the log" now sits in `batch.rs:1875`, the monster report and the live journey.
4. **Trimmed to envelope and exit code**: respond_take, legendary, lighting, cast below level, modeled assume, live cast cap, fixture and party.
5. **Deleted** the lich cooldown CLI test. Its rule moved to `engine/tests/opportunity_and_legendary.rs` (`an_imported_cooldown_legendary_action_is_refused_a_second_time_in_one_round`).
6. **Rules with no other copy, moved to core**: homebrew spell clauses refuse until each is assumed, and a stray path is invalid (`batch/tests/assumptions.rs`). The public log hides an override value while the full log shows it (`live/tests/initiative_assumptions.rs`, added after audit round 1).
7. **store.rs**: `pre_one_versions_need_matching_minor` now asserts a differing patch is compatible and a differing minor is not, for a pre-1.0 engine version.

## Council problems

| Problem | Seat | Outcome |
| --- | --- | --- |
| `[standing assumption]` tag dropped from CLI | Claude, blocking | Rebutted: `initiative_assumptions.rs:192, 201` |
| Public state and log value hiding dropped | Claude, blocking | Fixed: core assertion added; CLI keeps `override --clear` and the invalid-path envelope. Round 2 Claude objected to a CLI copy, so the CLI check was removed. |
| "Spends no slot" dropped | Claude, blocking | Rebutted: `casts.rs:73` compares the whole state after a refusal |
| Fixture count floor weakened | Claude, blocking | Fixed: `count > 0` and equals list length; the floor is `embedded.rs:178` |
| Exact event and refusal text weakened to non-empty | Claude, minor | Declined: text is asserted in core; the CLI keeps envelope and exit code by design |
| `STANDING ASSUMPTIONS` log check dropped | Claude, minor | Declined: `lighting.rs:46`, `fights.rs:87` |
| store.rs block under `if major == "0"` | Claude, minor | Declined: engine version is 0.x |
| Report and run counts not in diff | Claude, minor | Declined: in this report |
| Dice 1d4 to 1d6 fingerprint edit pair dropped | Gemini, minor | Declined: fingerprint-on-edit still asserted through `pasted_source` |
| `--clear` wiring | Gemini, minor | Fixed: the journey calls `override ... --clear` |
| `party show` without `--level` shape dropped | Gemini, minor | Declined |
| `bonus_action_used` for nimble-escape dropped | Gemini, minor | Declined: the next `escape` call proves the action economy |
| store test compares patch only | Gemini, minor | Declined |

Minor problems declined: 9 (counting round-3 notes).

## Left alone

The two ignored tests (killed generate resume, panel full build). No engine non-test code touched.
