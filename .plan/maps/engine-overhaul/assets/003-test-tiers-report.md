# 003 Test tiers: decision report

Ticket: [Test tiers: what leaves cargo test](../tickets/003-test-tiers.md). Grilling ticket, resolved in auto mode as a child of wayfinder-master. The main thread (Opus) wrote the questions, options and recommendations; a grilling subagent (Sonnet) decided them over two rounds; the council audited the Resolution. No code changed.

Facts gathered before the questions (all at 50fe082):
- `bench baseline status` and `check` exit 0 when rows are stale; `check` is an alias (`bench/src/main.rs:1223`).
- `vb doctor` prints a stale table as WARN (`scripts/vb:124`), so the ticket's original idea ("freshness in doctor and the canary") would leave nothing that fails.
- No CI runs `cargo test`; the only workflow is the cargo-dist release.
- `engine::missing_spells` is a pure function (`bench-core/src/engine.rs:1824`).
- The level 5 single-shape panel member is hezrou.
- Test line numbers drifted since 1177f6e; the Resolution uses 50fe082 lines.

## Decisions

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | Drift checks (`:74`, `:122`, `:146`) leave `cargo test`? | (a) yes, to `verify --rows`; (b) `#[ignore]` | (a). 025 gains 015 in `blocked_by` | main thread recommended, grilling subagent accepted |
| 2 | Canary cell inside `cargo test`? | (a) none; (b) one curve cell; (c) fewer fights (impossible, cells must match bit for bit) | (b) ogre level 2; when its row is stale the test skips and prints, it does not fail | recommended, accepted; the subagent added the `:223` stale assert to the moves |
| 3 | Freshness gates? | (a) leave `cargo test`, structural checks stay, `bench baseline check` exits non-zero on stale rows and blocks merges; (b) doctor and canary only; (c) one freshness test per file stays | (a) | recommended, accepted; the subagent flagged the `check == status` alias test. The council (Gemini seat) later moved `committed == computed_now` from verify to `check` |
| 4 | Slow tier | (a) `#[ignore]` plus `-- --ignored`, debug; (b) opt-level 1 profile; (c) `--profile fast` | (a), with (c) as an optional speed-up | recommended, accepted |
| 5 | When the canary runs | (a) sample at every batch merge, full before release; (b) release only | (a); full-run location stays fog | recommended, accepted |
| 6 | ADR? | (a) none, the skill table is the record; (b) new ADR 0034 | (a); 025 adds a pointer line to ADR 0033 | recommended, accepted |
| 7 | `missing_spells` loop (`:204`) | (a) to verify; (b) stays, current rows only; (c) into `check` | (b). This corrects 025's note and the subagent's own round 1 call | round 2, recommended, accepted |
| 8 | The 20 s goal | (a) correct to about 22 s; (b) drop the canary cell; (c) keep 20 s and report the miss | (a) | round 2, recommended, accepted |
| 9 | Test for the canary's skip path | (a) none, `row_status` is already tested; (b) fixture test | (a), unless the helper grows its own logic | round 2, recommended, accepted |
| 10 | When the ADR 0033 pointer lands | (a) in 025; (b) now | (a); today it would be false | round 2, recommended, accepted |
| 11 | Batch-merge order | (a) doctor, check, cargo test, slow tier, sample verify; (b) check, verify, slow tier | (a), stopping at the first failure | round 2, recommended, accepted; the subagent dropped its own round 1 order |

## Audit

Council in auto mode, two seats: Claude (Haiku) and Gemini (`gemini-4-neon`). The GPT seat was skipped because Copilot had 18 credits, at or below the 20-credit floor. The council approved in round 2: claude 8, gemini 8.

Round 1, both seats DISAPPROVE at 7. Everything was fixed:
- Claude, blocking: the skip rule for the `missing_spells` loop was undefined. It now walks the curve's fixture rows and skips a fixture when `row_status` names any of its cells as stale.
- Gemini, blocking: `committed == computed_now` (`cli.rs:735`) compares inputs and runs no simulation, so it is a freshness check. It moved from verify to `check`.
- Gemini, blocking: the `check` exit-code test could put freshness back into `cargo test`. It now asserts that the exit code agrees with the report, and 025 proves the non-zero path without depending on the embedded tables.
- Minor: the 3 s and 22 s figures are now marked as estimates for 025 to measure. The 2-minute sample budget is labeled a choice. The Drift row now says when `--rows`, `--sample` and the full verify run. 025's scope now lists the `#[ignore]` and N.
- Declined: the report link could not be checked in round 1. This file is written at the commit gate.

## Minor problems declined in round 2, for 025 to apply

- `cli.rs:717-718` should read `:718-719`: `:718` is the `reasons` assert and `:719` is the `rows.stale == 0` assert. Both leave `cargo test`, and the `status` call at `:717` stays as behavior.
- `bench/tests/cli.rs:757` is already `#[ignore]`d, so the suite will have two ignored tests, not one. The skill sentence should count both.
- `:223` runs 40 fights (two `batch::run` calls at 20), not 20. The 3 s estimate barely moves.
- The CLI row of the tier table should also drop "1 expected failure".
- The `check --spells` blocker in the merge order applies only once 025 lands, which is after 018. Until then `check` still exits 0.
- The canary cell's 2.4 s is an estimate. 36.5 s over 20 ogre cells averages 1.8 s, so the 3 s and 22 s estimates may come in lower.

Deslop was skipped: the diff is markdown only, with no code. There was no CI step (the master runs CI on the batch), and map.md was not edited (the master adds the Decisions line).
