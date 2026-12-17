# Map: homebrew-bench engine overhaul

## Destination

Every fix from the two engine audits has landed on `main`, fight outcomes are unchanged unless a ticket says otherwise, and a build, a test run and a baseline regeneration each take far less time than today. The before and after times are measured and written to `assets/timings.md`.

## Notes

- **This map carries the work itself.** Wayfinder maps normally plan and stop. This one holds build tickets (`type: task`, `mode: AFK`) that change code, next to the grilling tickets that settle decisions. One ticket per session.
- **Sources.** Two audits of `main` at 1177f6e (engine 0.1.86, policy v18): [code quality](assets/audit-code-quality.md), findings Q1 to Q16, and [architecture](assets/audit-architecture.md), candidates A1 to A12. [Merge notes](assets/merge-notes.md) map every Q and A id to its ticket, list each conflict between the reports and how it was settled, and give the time estimates per phase.
- **Domain.** Vocabulary lives in `CONTEXT.md`. Decisions live in `docs/adr/`. The ones this map touches most: 0011 (baseline curve and staleness), 0020 (spell lift, spell panel, spell baseline), 0013 (embedded reference data), 0012 (batch tactics policy), 0007 (seeds and replay), 0002 and 0005 (saves and settings).
- **Skills every session uses.**
  - `verify-homebrew-bench`: prove a change through the real release binary, and pick the test tier. It lives at `.agents/skills/verify-homebrew-bench/`.
  - `homebrew-bench`: how a user drives `bench`. Keep its docs true when a command changes (`cargo test -p bench --test skill` checks them).
  - `tdd` for every build ticket. `deslop` after the code is written and before the audit. Its base is `wayfinder/engine-overhaul-master`.
  - `domain-modeling` for any ADR or `CONTEXT.md` change. Grilling tickets use `grilling` and `domain-modeling`.
- **CPU rules. No exceptions.**
  - Prefix every cargo command with `nice -n 19`. Build jobs stay at 6 and test threads at 4 (`.cargo/config.toml`). Pass `--threads 4` or lower to `bench`.
  - One heavy job at a time on the machine. Wrap every cargo build, cargo test and bench run over a few seconds in `flock "$(git rev-parse --git-common-dir)/heavy-job.lock"` (`vb run --heavy` does it). That lock is shared by every worktree since [Skills and docs for the new regen workflow](tickets/026-skills-and-docs-for-the-new-regen-workflow.md). Children whose worktree predates it still lock `target/.heavy-job.lock`, so also check `uptime` and wait while the 1-minute load is above 20.
  - Drive the release binary only: `target/release/bench`. Never `cargo run` and never `target/debug/bench`. Debug simulation is about 9x slower.
  - Detach anything long with `nohup`. The harness kills background commands at 2 hours. Never start a full regen to check something.
  - The master runs at most one ticket that regenerates data at a time.
- **Branches and batches.** The master works on `wayfinder/engine-overhaul-master`, cut from `main`. Children work in worktrees cut from its latest commit, up to three per batch. Only the master merges, once per batch. Every build ticket runs the audit loop from the user's rules (up to five rounds). The old map `spell-testing` set these conventions.
- **Batch rule for shared files.** Before picking a batch, read each candidate's Files line. Two tickets that edit the same file do not share a batch, unless both only add code in different functions. A pure-move ticket never shares a batch with a ticket that edits the file it moves. Where the overlap is known, `blocked_by` already forces the order.
- **Main was red on purpose (green since ticket 018).** Two tests fail because `data/baseline/spell-lift.json` is stale (engine stamp 0.1.85, holy-aura effects fingerprint): `committed_spell_baseline_is_current_and_covers_every_srd_spell_row` and `baseline_check_with_spells_compares_the_embedded_spell_table`. Every other failure is real. [First incremental regen turns main green](tickets/018-first-incremental-regen-turns-main-green.md) is the ticket that fixes them, by regenerating only the stale rows. No ticket runs a full regen to fix them, and no ticket weakens them.
- **Never hand-edit stamps or fingerprints** in `data/baseline/`. A stale row is fixed by regenerating it.
- **Version hold.** Today the crate version is the engine stamp, so a version bump stales all three tables. The hold ended when [First incremental regen turns main green](tickets/018-first-incremental-regen-turns-main-green.md) closed: the version is out of every fingerprint and a bump is free. The master decides on a bump at each batch merge that changes the CLI or shipped behavior.
- **Outcomes do not move.** No ticket in this map changes fight outcomes on purpose. The standard proof is the **equality pass**: generate the tables at `--fights 1 --threads 4` into a scratch folder with the release binary before and after the change, and compare the rows byte for byte. At the audit the three passes cost 19 s (curve), 28 s (panel) and 68 s (spells) of one core. A ticket says which tables to compare. If a row moves, stop. Either fix the change, or surface a new ticket that names the rule change, bumps the rules epoch and budgets the regen.
- **Canary.** After [Canary: bench baseline verify](tickets/015-canary-bench-baseline-verify.md) lands, `bench baseline verify --sample N` re-simulates committed rows and demands bit equality. Tickets that say "canary" run it on a small sample.
- **Line numbers.** Every `file:line` in a ticket is from commit 1177f6e. Files drift as tickets land. Resolve a range to function names first: `git show 1177f6e:bench-core/src/engine.rs | sed -n '767,1058p' | grep -n 'fn '`.
- **Small reads.** `engine.rs` has 9,978 lines and `tactics.rs` has 6,503. Never read a giant file whole. Read the ranges a ticket names, and find the rest with `grep -n`.
- **Pure moves.** Decomposition tickets copy the `engine/zone.rs` pattern: a root `foo.rs` plus children `foo/x.rs` that start with `use super::*;`. Moved functions become `pub(super)` and the root re-imports them. `pub use` keeps outside paths. Move text with a script that cuts line ranges. Do not retype it. A move commit holds no other edit, so `git diff --color-moved=zebra` shows only moved blocks, `mod` lines and visibility words.
- **Target cleanup.** Once `scripts/clean-target.sh` exists ([Dev and test build profiles](tickets/024-dev-and-test-build-profiles.md)), the master runs `scripts/clean-target.sh --all-worktrees --yes` at each batch merge. It never runs while a child is building.
- **Reports and timings.** Each child writes `assets/<ticket-file>-report.md`. Any ticket that measures time appends its numbers, with the command and conditions, to `assets/timings.md`.
- **Surfaced tickets.** The master tells the user about every new ticket a child surfaces before adding it.
- **Relation to the `spell-testing` map.** That map has about 35 open tickets and each one triggers a regen. Do not edit it from here. Run one master at a time in this repo, and have the other map's master merge `main` before its next batch.
  - Phase 1 lands before any of them. After it, each of those tickets regenerates only its own spell's rows.
  - Phase 2 (cheaper fights) may interleave with them, batch by batch.
  - Phase 3 (pure moves of the giant files) needs quiet windows. No spell-testing child may be in flight while a file it edits is being moved. Run one file's move tickets back to back. The five old worktree branches (`t3/build-sealed-off-enclosures*`, `t3/zone-damage-healing-spell-credit`) must be rebased or restarted after their files move.
  - Phase 4 (seams) may interleave, batch by batch. Land [One effect-tree walker](tickets/057-one-effect-tree-walker.md) before spell-testing tickets that add effect variants, because it cuts that work from eleven edits to one.
  - Phase 5 (hooks and crates) needs quiet windows again.
  - Phase 6 (tests) may interleave freely.

## Decisions so far

<!-- one line per closed ticket, linking the ticket -->

- [Regeneration policy for reference data (ADR 0033)](tickets/001-regeneration-policy-adr-0033.md): one rules epoch replaces the crate version in per-row fingerprints. Spell edits stale rows whose spell closure holds the spell. Committed rows are adopted only on bit-for-bit differential evidence. A report is stale only by the rows it reads. Recorded in ADR 0033.
- [Incremental compile cache](tickets/002-incremental-compile-cache.md): incremental on for dev, test and a new `fast` profile, off for `release` and `dist`. Stale per-hash unit folders cause the `target/` growth, so `scripts/clean-target.sh` caps each profile at 4 GB and removes idle worktrees. No ADR.
- [Shrink the slow simulation tests](tickets/006-shrink-the-slow-simulation-tests.md): lib tests 122.7 s to 15.2 s and cli tests 61.0 s to 3.6 s in debug at 4 threads. No test runs more than 20 fights. Numbers in `assets/timings.md`.
- [Checkpoint journal and atomic writes](tickets/009-checkpoint-journal-and-atomic-writes.md): a generator run keeps a journal at `<out>.journal.jsonl` and writes its output by atomic rename. `--discard-journal` starts clean. `--threads` defaults to `min(cores, 4)`.
- [Dev and test build profiles](tickets/024-dev-and-test-build-profiles.md): incremental stays on for dev and test (edit build 22 s to 5.5 s) and `line-tables-only` is kept. Dependency opt-level 2 is rejected. A new `fast` profile builds an edit in about 5 s with curve rows byte-identical to `release`. `scripts/clean-target.sh` and `vb` default to `fast`. Numbers in `assets/timings.md`.
- [Row keys, spell closure and row fingerprints](tickets/012-row-keys-spell-closure-and-row-fingerprints.md): `row_fingerprint.rs` gives each row a fingerprint over its fixture, party, spell closure (followed through summons, delayed effects and grants), policy, rules epoch (`RULES_EPOCH` = 1), knobs and panel members. The crate version is not an input. No data file or number changed, and a knob-enumeration test guards the inputs.
- [Batch fight setup without live bookkeeping](tickets/007-batch-fight-setup-without-live-bookkeeping.md): a batch fight calls `encounter::build` (`setup` plus a direct initiative step) instead of `live::start`. All three tables are byte-identical. User CPU for `baseline generate --fights 1 --threads 1` fell from 19.3 s to 13.2 s. Numbers in `assets/timings.md`.
- [Run each control once per generator run](tickets/008-run-each-control-once-per-generator-run.md): a lazy `ControlCache`, shared across spells, computes each control once per run, and `run_shared` skips discarded sample replays. Spell rows are byte-identical. User CPU for the spells pass fell from 71.7 s to 43.3 s. Numbers in `assets/timings.md`.
- [Curve cells carry fingerprints and status names stale rows](tickets/013-curve-cells-carry-fingerprints.md): each `curve.json` cell carries a row fingerprint, adopted from 7b0bfff on differential evidence (6,820 rows, none exposed). A row is stale when its fingerprint differs from its inputs, and a version bump stales nothing. `baseline status` is typed, with `rows {total, stale}` and `stale_rows`. `baseline check` now takes about 127 ms, up from 60 ms.
- [Stale reasons stay in the file, per row](tickets/083-stale-reasons-stay-in-the-file-per-row.md): each curve cell carries `inputs` (`CellInputs`: rules epoch, policy, party hash at its level, seed, max rounds). With the cell's `fights` and the row's fixture hash they name the moved input per row. The file-level `inputs` block stays as provenance and decides no row's reason. `stamp-curve` moved `curve.json` with an empty `jq` diff ignoring `inputs`. No number moved.
- [Lift rows and control runs carry fingerprints](tickets/014-lift-rows-and-control-runs-carry-fingerprints.md): lift rows carry `fingerprint` and `provenance`, and the spell table is version 2 with no table-level `fingerprints`. Staleness is per row, the panel is stamped per level, and `generate` leaves a stale level out instead of refusing the table. Control runs are keyed `RowKey::Control` rows. Hidden `bench baseline stamp-spells` stamps without fighting and prints each stamp. All 453 lift rows stay unstamped, so the two spell freshness tests stay red until 018.
- [Test tiers: what leaves cargo test](tickets/003-test-tiers.md): the drift checks move to `bench baseline verify --rows`, and the whole-table freshness asserts leave `cargo test`. Structural checks, one ogre level 2 canary cell (skipped and printed when its row is stale) and the `missing_spells` check on current rows stay. `bench baseline check` exits non-zero on stale rows and blocks batch merges. Difficulty bands become an `#[ignore]` slow tier. No ADR. [Drift checks move from cargo test to the canary](tickets/025-drift-checks-move-to-the-canary.md) has the corrected scope.
- [User-facing batch speed defaults](tickets/004-user-facing-batch-speed-defaults.md): `bench batch` honors `--threads` for monsters (default `min(cores, 4)`, thread count kept out of every output), and spell tests reuse stored control rows from a `controls` section of `spell-lift.json` when the fingerprint, the stored fight count and the assumptions allow it, else the control runs live with one summary line. Hidden `--live-control` forces live runs. Confirms 021 and 020. ADR 0020 as-built wording agreed for 020.
- [Generators read their inputs from disk](tickets/010-generators-read-their-inputs-from-disk.md): `generate --spells --panel <path>` reads the panel from disk, so a fresh panel needs no rebuild. Default input and output paths are found by walking up from the current directory to a checkout (`data/baseline`). Outside one, the generators fail naming the path they expected and write nothing. `status` and `check` take `--tables <dir>`, and shipped commands keep reading the embedded tables (ADR 0013). No number moved.
- [Release-only regen entry point](tickets/011-release-only-regen-entry-point.md): `refuse_debug_build(allow_debug, fights)` stops a debug-build regen above 5 fights unless `--allow-debug` is set, and names the release binary. `scripts/regen.sh <generate|panel> [args]` is the only way to start a regen: it builds release under the heavy-job lock, detaches the job, timestamps every progress line, refuses a second job and caps `--threads` at 4. `AGENTS.md` and the verify skill name it. No number moved.
- [Baseline check hashes only the rows asked for](tickets/084-baseline-check-hashes-only-the-rows-asked-for.md): closed as moot. `baseline check` is an alias of `status` and reads all 6,820 rows by design (146 ms on `fast`). The subset path (`compare`) already filters by level before it hashes, and a new test pins that. No speed change and no code change outside the test.
- [Incremental generation with a full rebuild option](tickets/016-incremental-generation-with-a-full-rebuild-option.md): `bench-core/src/regen.rs` is the one generation interface (`Regen {mode, selector, prior}`, `Fate`, `Generated {table, reused, ran}`). The curve, panel and lift generators reuse current rows from the table at `--out`, run only missing or stale units (fixture, panel level, spell), rebuild aggregates from rows, and print how many rows were reused and how many ran. `--full` reruns everything, and its rows are byte-identical to the old binary at `--fights 1`. An unchanged repo runs zero fights. The lift table needs `stamp-spells` first until ticket 018. No number moved.
- [Canary: bench baseline verify](tickets/015-canary-bench-baseline-verify.md): `bench baseline verify` re-simulates committed curve, panel and lift rows at their stored fight counts and demands bit equality. It exits with code 3 naming every moved row. Flags: `--sample N`, `--seed`, `--table`, `--rows`, `--dry-run`, `--threads`, `--tables`, `--allow-debug`. Logic is in `bench-core/src/verify.rs`, the CLI in `bench/src/verify.rs`. Reads only, no number moved. Timings are in `assets/timings.md`.
- [Generator CLI: selectors, dry run and one job pool](tickets/017-generator-cli-selectors-dry-run-and-one-job-pool.md): `--fixture`, `--spell` and `--level` select units, one flag per table (a flag for another table is `invalid_argument`). A selected unit reruns and merges into the table at `--out`. `--dry-run` prints `would_run`, `reused`, `fights` and a note, writes nothing and skips the debug-build refusal. The baseline arms live in `bench/src/generate.rs`. One pool runs every spell's panel-member jobs: bane at 5 fights takes 7.0 s on 4 threads against 25.9 s on 1, with byte-identical output. No number moved.
- [First incremental regen turns main green](tickets/018-first-incremental-regen-turns-main-green.md): 445 lift rows (114 spells) adopted on a 2-fight differential probe plus a mechanical exposure walk, 8 re-run (holy-aura 1, spirit-guardians 7), `bench baseline status` shows zero stale rows in all three tables, canaries clean, no `--full`. Main is green. Version hold lifted: the crate version is in no fingerprint, so a bump stales nothing. Audit ran single-mode (claude 8); gemini's round-1 DISAPPROVE 6 was never re-checked.
- [Skills and docs for the new regen workflow](tickets/026-skills-and-docs-for-the-new-regen-workflow.md): the verification skill (sections 6 and 7, `features/baselines.md`, the doctor) and `AGENTS.md` cover per-row staleness, incremental regen, `RULES_EPOCH`, the canary and `scripts/regen.sh`. The doctor prints stale rows per table. The heavy-job lock is `<git-common-dir>/heavy-job.lock` in `vb` and `clean-target.sh`, shared by every worktree. A selector run needs a copy of the committed table in `--out`, or every other row runs. The spell journal saves finished spells only (surfaced as 086).
- [Panel level currency ignores non-member fixtures](tickets/085-panel-level-currency-ignores-non-member-fixtures.md): each `PanelLevel` stores a `pool` hash of every rated fixture's panel-cell fingerprint, and a level is current only when both `fingerprint` and `pool` match. An empty `pool` reads as stale. Lift and control rows hash members only, so none move. The committed `spell-panel.json` is stamped without fighting.
- [Monster batch honors --threads](tickets/021-monster-batch-honors-threads.md): `bench batch <monster>` honors `--threads` (default `min(cores, 4)`, thread count in no output). Fights go through the ticket 017 pool (`baseline::run_parallel`), one job per fight, in `bench-core/src/batch.rs`. `--test-spell` shares the flag and default. Output is byte-identical at 4 threads and 1. Ogre at 100 fights per level, `fast` build: 0.82 s at 4 threads, 2.6 s at 1 (in `assets/timings.md`).
- [Journal and fingerprint review cleanup](tickets/082-journal-and-fingerprint-review-cleanup.md): the panel journal digest now includes `RULES_EPOCH`, so a journal written by another engine is discarded (a test changes the epoch). `BatchError::Io(String)` is the one disk-error variant, mapped to `Internal` in `batch_error`, and `Journal::open`, `Journal::record`, `finish_journal` and `write_reference` use it. `generate` takes `regen` and `Option<&Journal>`; the wrappers and the `generate_journaled` functions are gone. The three CLI arms in `bench/src/generate.rs` share one helper, `journaled`, which writes the table before it deletes the journal. Curve, panel and spell tables are byte-identical at `--fights 1 --threads 4 --full`.
- [Lookahead clones in the engine and the policy](tickets/032-lookahead-clones-in-the-engine-and-the-policy.md): the opportunity-attack check uses a pure `can_spend`, `choose_escape` reuses one scratch state, and `summon_round_damage` and `commanded_damage_of` cache per `Ctx` (a miss still clones once per distinct key). The two legendary clones stay: they are the rollback copy and are taken only when legendary uses are passed. Equality byte-identical on all three tables. Measured speedup: none (summon batch 0.696 s to 0.676 s, ogre batch 0.253 s to 0.256 s, both inside noise).
- [Batch-loop waste: lazy log lines, clones and parses](tickets/030-batch-loop-waste.md): log lines are built lazily (`Log::line_with`) and `LiftSpec::fixture` parses each fixture once per process. The equality pass, sample logs and a replay are byte-identical. The curve pass at 1 fight on 1 thread went from 21.1 s to 21.2 s (median of three), so no measurable change. The per-fight monster and party block clones stay and moved to [Remove the per-fight monster and party block clones](tickets/087-remove-the-per-fight-block-clones.md).
- [Measure an LTO regen profile](tickets/033-measure-an-lto-regen-profile.md): no `[profile.regen]` added; `release` stays the regen profile. Fat LTO with one codegen unit cuts the sum of the three 1-fight passes by 8.0% (thin by 5.4%), under the 10% bar, and builds in 176 s against 47 s. Medians: 73.4 s plain, 69.4 s thin, 67.6 s fat. Rows are byte-identical across all three. The panel pass alone swings 45 to 54 s on one binary, more than the gap between profiles.
- [Panel cells as stored rows](tickets/019-panel-cells-as-stored-rows.md): all 5,604 panel cells (3,069 single, 2,535 group) are stored in `PanelLevel.cells` with wins, fights, deaths and fingerprint, and the members are chosen from them in `spell_panel.rs`; they equal the committed panel exactly. A regen fights only the missing or stale cells (a test edits one fixture and sees only its cells re-run). The level `fingerprint` and `pool` stamps are gone. After the pass `bench baseline status --spells` reports 0 stale of 6,820 rows and 0 of 453 lift rows. `spell-panel.json` grew from 16.7 KB to 2.0 MB; the panel pass took 10 min 19 s wall.
- [Prepared encounter template per matchup](tickets/031-prepared-encounter-template-per-matchup.md): `encounter::prepare` builds the pre-initiative state once per party level, and `Template::start` clones it, sets the id and seed, and rolls initiative as before. Nothing draws RNG until `start` (a unit test proves it). All three tables, the ogre logs, one replay and a `--test-spell` run are byte-identical. At 1 fight per cell nothing sped up; at 1,000 fights per level the ogre batch went from 2.04 s to 1.70 s.
- [Remove the per-fight monster and party block clones](tickets/087-remove-the-per-fight-block-clones.md): closed by ticket 031. Both clone sites it names run once per level now. One block copy per fight remains inside `Template::start`; cutting it needs `Arc`-shared snapshots and is not worth a ticket.
- [Early stopping for panel cells and the curve](tickets/028-early-stopping-for-panel-cells-and-the-curve.md): yes to panel early rejection (two-sided 99.9% Wilson interval, checked every 10 fights, nominal-count seeds, the rule is an input to the panel cell fingerprint, the canary replays the k fights a cell ran). The saving is about 23 of 43 CPU-min (a proxy figure), so [Panel early rejection](tickets/034-panel-early-rejection.md) runs a value floor on 019's stored cells first and closes if it saves under 15 CPU-min or 35%. No to curve early stopping: it moves to Out of scope. The ADR 0020 note wording is agreed in the ticket; ADR 0011 stays as written.
- [Old live saves and the legacy rule flags](tickets/056-old-live-saves-and-the-legacy-rule-flags.md): every old save stays replayable, with no cut-off. The nine legacy rule booleans become one ordered `RulesVintage` (`settings.rules_vintage`) that keeps the same bool keys on disk, so nothing is lost. A save loads when its engine is not newer than the running one (`loadable(recorded, running)`); a minor or major bump refuses nothing, and a newer engine gives `engine_version_mismatch`. New ADR 0034, plus edits to ADRs 0002, 0005, 0007, 0018 and 0019, `CONTEXT.md` and one `AGENTS.md` line, all owned by [Retire the legacy rule branches](tickets/061-retire-the-legacy-rule-branches.md) (29 production read sites, 11 save loads). No new ticket. Report: `assets/056-old-live-saves-and-the-legacy-rule-flags-report.md`.
- [Panel early rejection](tickets/034-panel-early-rejection.md): the value floor passed. The rule keeps 51% of panel fights (286,210 of 560,400) and saves about 20 of the 41 to 43 CPU-min; one panel pass takes 5 min 33 s wall against 10 min 19 s for ticket 019's pass. The 99.9% Wilson check runs every 10 fights. The rule is an input to the panel cell fingerprint, so there is no `RULES_EPOCH` bump; ADR 0020 has a note. The canary now samples every stored cell, not just the members. Members and lift rows are byte-identical, and `verify --table panel --sample 150` reproduces every row. Report: `assets/034-panel-early-rejection-report.md`.
- [Drift checks move from cargo test to the canary](tickets/025-drift-checks-move-to-the-canary.md): `bench baseline check` is its own gate (exit 2, `stale_baseline`, on any stale row); `status` stays exit 0. The drift re-simulations moved to `verify --rows` (22 rows pass in 2.1 s). One ogre level 2 canary stays in `cargo test`, and the band test is `#[ignore]`d as a slow tier (5.4 s alone). The calibration binary fell from 15.85 s to 1.7 s. The ticket's target of about 22 s for the whole `cargo test` is NOT met: lib (about 105 s) and cli (about 101 s) are unchanged by this ticket, so [Why cargo test lib and cli run far slower than ticket 006 measured](tickets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md) was surfaced. The Dryad test runs 1 fight per level (was 2). No engine version bump. Report: `assets/025-drift-checks-move-to-the-canary-report.md`.
- [A sampling profiler for the policy hot path](tickets/029-a-sampling-profiler-for-the-policy-hot-path.md): option 1. `samply` 0.13.1 is installed in `~/.cargo/bin` with `cargo install --locked`, with the user's okay. `perf_event_paranoid` is 2 here, so the first profiling child checks that `samply record` works and asks the user before changing any kernel setting. [Profile the policy and pre-parse dice](tickets/035-profile-the-policy-and-pre-parse-dice.md) now waits only on 049.
- [engine.rs: move the inline tests into topic files](tickets/037-engine-move-the-inline-tests-into-topic-files.md): done as a pure move. `engine.rs` goes from 10,004 to 4,215 lines. 302 tests moved into 13 topic files under `engine/tests/` (the largest 644 lines); `engine/tests.rs` (1,209 lines) holds the `mod` and `use` lines and the shared helpers. The sorted test names and the pass count (1,056) are identical before and after, and `git diff --color-moved=zebra` shows only moved blocks, `mod` lines and `use` lines. Report: `assets/037-engine-move-the-inline-tests-into-topic-files-report.md`.
- [Why cargo test lib and cli run far slower than ticket 006 measured](tickets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md): two tests added after ticket 006 hold the time, not a profile change. The lib takes 106 s because `spell_lift::tests::a_row_computed_with_a_shared_control_equals_the_row_with_its_own` runs 80.7 s alone (ticket 008); the cli takes 88 s because `a_panel_run_with_no_prior_table_builds_every_level` runs 88 s (ticket 017). Debug cost multiplies it: `--profile fast` gives lib 12.7 s and cli 42.3 s. Skipping those four tests gives lib 38.3 s and cli 19.5 s. New tickets [089](tickets/089-shrink-the-shared-control-lib-test.md), [090](tickets/090-cut-the-heavy-cli-panel-tests.md), [091](tickets/091-shrink-or-tier-the-slow-spell-baseline-and-row-fingerprint-tests.md), [092](tickets/092-a-test-time-guard.md) and [093](tickets/093-research-a-bench-core-test-opt-level.md) carry the fixes. The estimate after 089 to 091 is about 50 s for the whole `cargo test`, and ticket 025's 22 s target also needs 093. Report: `assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`.
- [Stored control outcomes for spell tests](tickets/020-stored-control-outcomes-for-spell-tests.md): built, because ticket 004 said yes. 78 control rows in `spell-lift.json` (a win bit and a casualty bit per fight, ADR 0033 fingerprints) serve a run only when the fingerprint, the stored fight count and the spell-clause-only assumptions match; otherwise the control runs live and prints a warning. `bench batch --test-spell sleep --fights 100 --threads 1` takes 0.96 s stored against 1.44 to 1.61 s with `--live-control`, byte-identical output (about 36% less, not the half the ticket expected). `stamp_rows` leaves controls alone on purpose: a stale control is refreshed by regenerating its 78 rows (about a minute). ADR 0020 has the "as built" note. Report: `assets/020-stored-control-outcomes-for-spell-tests-report.md`.
- [Shrink the shared-control lib test](tickets/089-shrink-the-shared-control-lib-test.md): the test now cuts the embedded panel to one level and one single member (no group members) at 2 fights, and runs in 3.4 s instead of 80.1 s. It still proves a row computed with a shared control equals the row with its own. The whole lib did not fall to about 38 s: it still takes about 300 s, because two tests added by ticket 020 run the full panel (270 s and 137 s). Ticket 094 cuts those. Report: `assets/089-shrink-the-shared-control-lib-test-report.md`.
- [Cut the heavy cli panel tests](tickets/090-cut-the-heavy-cli-panel-tests.md): the full-panel build test (88 s) is `#[ignore]`d into the slow tier with a fast dry-run twin that proves all 9 levels are planned and nothing is written, because `--level N` with no prior table still builds all 9 levels so no cut input exists. The level-selector test now runs the first panel level (17.6 s to 7.7 s), and the status/check test drops one redundant run (15.0 s to 12.2 s). The cli binary fell from 91.9 s to 25.6 s, short of the ~20 s target: the rest is debug-build fingerprinting that only a faster profile fixes (ticket 095). Report: `assets/090-cut-the-heavy-cli-panel-tests-report.md`.
- [Research a test opt-level for bench-core alone](tickets/093-research-a-bench-core-test-opt-level.md): yes, for bench-core alone at opt-level 2 (`[profile.dev.package.bench-core] opt-level = 2`): lib tests 305 s to 44 s, cli tests 90 s to 52 s, clean build 29 s to 79 s, incremental rebuild about 5 s (comment-only edit). Opt-level 1 is not enough (lib 115 s, cli 59 s, clean build 62 s). The machine ran about 2.8x slower than in ticket 088, so only the ratios carry over (scaled, the lib lands near 16 s). Ticket 095 does it. Report: `assets/093-research-a-bench-core-test-opt-level-report.md`.
- [Shrink ticket 020's two stored-control lib tests](tickets/094-shrink-ticket-020s-two-stored-control-lib-tests.md): both tests run on the one-level, one-single-member, no-group panel from ticket 089, as two shared helpers. They take 0.76 s and 1.13 s (were about 137 s and 270 s), with every assertion kept. The lib suite is 1060 tests and takes 6.57 s on the fast profile. Report: `assets/094-shrink-ticket-020s-two-stored-control-lib-tests-report.md`.
- [Add a test-time guard that lists any test over 10 s](tickets/092-a-test-time-guard.md): `scripts/slow-tests.sh [seconds]` lists every lib and cli test over 10 s with its time and always exits 0. A failed build adds an INCOMPLETE header. The `verify-homebrew-bench` skill (section 6) and AGENTS.md say to run it after a ticket that adds or changes a simulation test. Report: `assets/092-a-test-time-guard-report.md`.
- [live.rs: tests, log lines, roster and command types out](tickets/050-live-tests-log-lines-roster-and-command-types-out.md): `live.rs` went from 3,667 to 864 lines. It is split into `live/command.rs`, `lines.rs`, `roster.rs` and `tests.rs`, plus 14 topic files in `live/tests/`. `Applied` and `Held` stay in the root, and `pub use` keeps `live::Command`. 1060 tests pass. Report: `assets/050-live-tests-log-lines-roster-and-command-types-out-report.md`.
- [tactics.rs: tests, constants and read helpers out](tickets/045-tactics-tests-constants-and-read-helpers-out.md): `tactics.rs` went from 6,528 to 2,588 lines. It is a pure move into `tactics/constants.rs`, `tactics/read.rs`, `tactics/tests.rs` and 13 topic files in `tactics/tests/`. The root is 88 lines over the ticket's 2,500 target, because the ticket names only three clusters. `bench baseline status` and `--spells` both report 0 stale rows. Report: `assets/045-tactics-tests-constants-and-read-helpers-out-report.md`.
- [live.rs: prompt, history, override and start modules](tickets/051-live-prompt-history-override-and-start-modules.md): `live.rs` is the root only, at 324 lines. Four module moves went in as their own commits. `Applied::push_events` replaces four copies of the event-to-log-line loop, and `run_engine` calls `step_events`. The module is `overrides.rs`, because `override` is a reserved word. Log text and state hashes match, and the replay tests pass. Report: `assets/051-live-prompt-history-override-and-start-modules-report.md`.
- [batch.rs: tests, HTML report, SRD tables and party loading out](tickets/052-batch-tests-html-report-srd-tables-and-party-loading-out.md): `batch.rs` went from 3,256 to 1,515 lines. Tests, party loading, SRD tables and the HTML report each moved in their own commit, and `render_html` split into 9 section functions. `report.html` is byte-identical and the 66 test names are unchanged. `parse_levels` moved to `party.rs`. Report: `assets/052-batch-tests-html-report-srd-tables-and-party-loading-out-report.md`.

## Not yet specified

- Per-worktree `target/` folders. Every child pays a clean build (about 70 s) and, with incremental on, about 456 MB. Sharing dependency artifacts across worktrees is unexamined. Sharpen after [Dev and test build profiles](tickets/024-dev-and-test-build-profiles.md) measures real disk use.
- A faster linker for the test and CLI links. Neither audit measured link time, and installing one is a system change.
- Where the batch-only side channels on `EncounterState` (`player_dice.picks`, `retarget_downed`, `encounter.rs:542-544`) should live. The architecture audit names them and proposes no fix. Sharpen after [batch.rs: fight loop, log and assumptions behind three interfaces](tickets/053-batch-fight-loop-log-and-assumptions-behind-three-interfaces.md).
- The long tail of tests that call private helpers such as `index_of` (72 call sites). Which become test-support lookups and which stay is unclear until [One test-support module and one data helper](tickets/072-one-test-support-module-and-one-data-helper.md) lands.
- Exact float equality on policy scores (31 tests). Whether to assert the choice, an ordering or a tolerance is unclear until [Policy tests go through choose](tickets/077-policy-tests-go-through-choose.md) starts.
- Where the full canary runs before a release. The release workflow is cargo-dist on GitHub, and a run of 25 minutes or more there is a cost decision.

## Out of scope

- New spells, new effect vocabulary and new rules. The `spell-testing` map owns them.
- Changing fight outcomes on purpose, including the difficulty band thresholds and the spell panel's 40 to 80% band.
- The behavior of the `zone_pass_chance` stub (`tactics.rs:310-312`). Spell-testing ticket 108 wires it. This map only corrects its comment.
- Making every `Stream::from_state` site commit the RNG the way `on_stream` does. It can shift fight results, so it is a rules change, not cleanup.
- Optimized builds (opt-level 1) for the whole test suite. Measured: the run drops to 23 s but every edit build takes 3.4x longer.
- Rewriting the Python import and scaffold scripts in `scripts/`. They only have to keep parsing the data files.
- Release packaging beyond keeping the reference data embedded in the shipped binary (ADR 0013).
- Fewer curve fights (early stopping for curve cells). Unequal fight counts re-weight the pooled rates (`baseline.rs:533-537`) and move the difficulty bands, and ADR 0011 fixes 100 fights per cell. About 45% of curve fight-rounds would be saved, but no one has defined the calibration bar. Decided no in ticket 028.

## Frontier

Open, unblocked, unclaimed tickets, in pick order.

- [Baseline tables leave bench-core](tickets/022-baseline-tables-leave-bench-core.md)
- [Spell journal saves the spell in flight](tickets/086-spell-journal-saves-the-spell-in-flight.md)
- [Clean build warnings, dead code and version-literal tests](tickets/005-clean-warnings-dead-code-and-version-literal-tests.md)
- [engine.rs: scaling, rolls and damage modules](tickets/038-engine-scaling-rolls-and-damage-modules.md)
- [tactics.rs: value, threat and reaction modules](tickets/046-tactics-value-threat-and-reaction-modules.md)
- [batch.rs: fight loop, log and assumptions behind three interfaces](tickets/053-batch-fight-loop-log-and-assumptions-behind-three-interfaces.md)
- [spell.rs and spell_lift.rs: tests out and duplicates removed](tickets/055-spell-and-spell-lift-tests-out-and-duplicates-removed.md)
- [Shrink or tier the slow spell_baseline and row_fingerprint tests](tickets/091-shrink-or-tier-the-slow-spell-baseline-and-row-fingerprint-tests.md)
- [Set bench-core opt-level 2 in the dev and test profiles](tickets/095-set-bench-core-opt-level-2-in-the-dev-and-test-profiles.md)
- [Cut the two slow cli tests the guard found](tickets/096-cut-the-slow-cli-tests-the-guard-found.md)

## Build tickets

Blocking in brackets. Grilling tickets are marked and listed again at the end.

### Phase 1: fast loop (build, test, regen)

- [Regeneration policy for reference data (ADR 0033)](tickets/001-regeneration-policy-adr-0033.md) (grilling)
- [Incremental compile cache](tickets/002-incremental-compile-cache.md) (grilling)
- [Test tiers: what leaves cargo test](tickets/003-test-tiers.md) (grilling)
- [User-facing batch speed defaults](tickets/004-user-facing-batch-speed-defaults.md) (grilling)
- [Clean build warnings, dead code and version-literal tests](tickets/005-clean-warnings-dead-code-and-version-literal-tests.md)
- [Shrink the slow simulation tests](tickets/006-shrink-the-slow-simulation-tests.md)
- [Checkpoint journal and atomic writes](tickets/009-checkpoint-journal-and-atomic-writes.md)
- [Generators read their inputs from disk](tickets/010-generators-read-their-inputs-from-disk.md) (blocked by 009)
- [Release-only regen entry point](tickets/011-release-only-regen-entry-point.md) (blocked by 010)
- [Row keys, spell closure and row fingerprints](tickets/012-row-keys-spell-closure-and-row-fingerprints.md) (blocked by 001)
- [Curve cells carry fingerprints and status names stale rows](tickets/013-curve-cells-carry-fingerprints.md) (blocked by 009, 012)
- [Lift rows and control runs carry fingerprints](tickets/014-lift-rows-and-control-runs-carry-fingerprints.md) (blocked by 008, 013)
- [Canary: bench baseline verify](tickets/015-canary-bench-baseline-verify.md) (blocked by 010, 014)
- [Incremental generation with a full rebuild option](tickets/016-incremental-generation-with-a-full-rebuild-option.md) (blocked by 010, 014, 083)
- [Generator CLI: selectors, dry run and one job pool](tickets/017-generator-cli-selectors-dry-run-and-one-job-pool.md) (blocked by 016)
- [First incremental regen turns main green](tickets/018-first-incremental-regen-turns-main-green.md) (blocked by 011, 015, 017)
- [Panel cells as stored rows](tickets/019-panel-cells-as-stored-rows.md) (blocked by 018)
- [Stored control outcomes for spell tests](tickets/020-stored-control-outcomes-for-spell-tests.md) (blocked by 004, 018)
- [Monster batch honors --threads](tickets/021-monster-batch-honors-threads.md) (blocked by 004, 017)
- [Baseline tables leave bench-core](tickets/022-baseline-tables-leave-bench-core.md) (blocked by 018)
- [Fixtures, party and effects behind a reference-data interface](tickets/023-reference-data-interface-for-fixtures-party-and-effects.md) (blocked by 022)
- [Dev and test build profiles](tickets/024-dev-and-test-build-profiles.md) (blocked by 002)
- [Drift checks move from cargo test to the canary](tickets/025-drift-checks-move-to-the-canary.md) (blocked by 003, 015, 018)
- [Skills and docs for the new regen workflow](tickets/026-skills-and-docs-for-the-new-regen-workflow.md) (blocked by 018)
- [Measure phase 1](tickets/027-measure-phase-1.md) (blocked by 023, 024, 025, 026)
- [Journal and fingerprint review cleanup](tickets/082-journal-and-fingerprint-review-cleanup.md) (blocked by 013)
- [Stale reasons stay in the file, per row](tickets/083-stale-reasons-stay-in-the-file-per-row.md) (blocked by 013)
- [Baseline check hashes only the rows asked for](tickets/084-baseline-check-hashes-only-the-rows-asked-for.md) (blocked by 013)
- [Panel level currency ignores non-member fixtures](tickets/085-panel-level-currency-ignores-non-member-fixtures.md) (blocked by 016)
- [Spell journal saves the spell in flight](tickets/086-spell-journal-saves-the-spell-in-flight.md) (blocked by 082)
- [Remove the per-fight monster and party block clones](tickets/087-remove-the-per-fight-block-clones.md)
- [Why cargo test lib and cli run far slower than ticket 006 measured](tickets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md)
- [Shrink the shared-control lib test](tickets/089-shrink-the-shared-control-lib-test.md) (blocked by 020)
- [Cut the heavy cli panel tests](tickets/090-cut-the-heavy-cli-panel-tests.md)
- [Shrink or tier the slow spell_baseline and row_fingerprint tests](tickets/091-shrink-or-tier-the-slow-spell-baseline-and-row-fingerprint-tests.md) (blocked by 089, 020)
- [Add a test-time guard that lists any test over 10 s](tickets/092-a-test-time-guard.md)
- [Research a test opt-level for bench-core alone](tickets/093-research-a-bench-core-test-opt-level.md)
- [Shrink ticket 020's two stored-control lib tests](tickets/094-shrink-ticket-020s-two-stored-control-lib-tests.md)
- [Set bench-core opt-level 2 in the dev and test profiles](tickets/095-set-bench-core-opt-level-2-in-the-dev-and-test-profiles.md)
- [Cut the two slow cli tests the guard found](tickets/096-cut-the-slow-cli-tests-the-guard-found.md)

### Phase 2: cheaper fights

- [Early stopping for panel cells and the curve](tickets/028-early-stopping-for-panel-cells-and-the-curve.md) (grilling, blocked by 018)
- [A sampling profiler for the policy hot path](tickets/029-a-sampling-profiler-for-the-policy-hot-path.md) (grilling, blocked by 018)
- [Batch-loop waste: lazy log lines, clones and parses](tickets/030-batch-loop-waste.md) (blocked by 007, 018)
- [Prepared encounter template per matchup](tickets/031-prepared-encounter-template-per-matchup.md) (blocked by 030)
- [Lookahead clones in the engine and the policy](tickets/032-lookahead-clones-in-the-engine-and-the-policy.md) (blocked by 018)
- [Measure an LTO regen profile](tickets/033-measure-an-lto-regen-profile.md) (blocked by 011, 018)
- [Panel early rejection](tickets/034-panel-early-rejection.md) (blocked by 019, 028)
- [Profile the policy and pre-parse dice](tickets/035-profile-the-policy-and-pre-parse-dice.md) (blocked by 029, 049)
- [Policy valuation cache and hot maps](tickets/036-policy-valuation-cache-and-hot-maps.md) (blocked by 035)

### Phase 3: decompose the giant files

- [engine.rs: move the inline tests into topic files](tickets/037-engine-move-the-inline-tests-into-topic-files.md) (blocked by 025, 032)
- [engine.rs: scaling, rolls and damage modules](tickets/038-engine-scaling-rolls-and-damage-modules.md) (blocked by 037)
- [engine.rs: concentration, summon, repeat-save and duration modules](tickets/039-engine-concentration-summon-repeat-save-and-duration-modules.md) (blocked by 038)
- [engine.rs: reaction and movement modules](tickets/040-engine-reaction-and-movement-modules.md) (blocked by 039)
- [engine.rs: cast, resolve and attack modules](tickets/041-engine-cast-resolve-and-attack-modules.md) (blocked by 040)
- [engine.rs: action and turn modules](tickets/042-engine-action-and-turn-modules.md) (blocked by 041)
- [Engine: one helper per repeated step](tickets/043-engine-one-helper-per-repeated-step.md) (blocked by 042)
- [Engine: split the long functions](tickets/044-engine-split-the-long-functions.md) (blocked by 043)
- [tactics.rs: tests, constants and read helpers out](tickets/045-tactics-tests-constants-and-read-helpers-out.md) (blocked by 025, 032)
- [tactics.rs: value, threat and reaction modules](tickets/046-tactics-value-threat-and-reaction-modules.md) (blocked by 045)
- [tactics.rs: area, heal and buff modules](tickets/047-tactics-area-heal-and-buff-modules.md) (blocked by 046)
- [tactics.rs: summon, zone and plan modules](tickets/048-tactics-summon-zone-and-plan-modules.md) (blocked by 047)
- [Policy: one score formula, one cast look-through, one area pick](tickets/049-policy-one-score-formula-one-cast-look-through-one-area-pick.md) (blocked by 048)
- [live.rs: tests, log lines, roster and command types out](tickets/050-live-tests-log-lines-roster-and-command-types-out.md) (blocked by 007, 025)
- [live.rs: prompt, history, override and start modules](tickets/051-live-prompt-history-override-and-start-modules.md) (blocked by 050)
- [batch.rs: tests, HTML report, SRD tables and party loading out](tickets/052-batch-tests-html-report-srd-tables-and-party-loading-out.md) (blocked by 025, 031)
- [batch.rs: fight loop, log and assumptions behind three interfaces](tickets/053-batch-fight-loop-log-and-assumptions-behind-three-interfaces.md) (blocked by 052)
- [main.rs: one file per command group](tickets/054-main-one-file-per-command-group.md) (blocked by 021, 022, 025)
- [spell.rs and spell_lift.rs: tests out and duplicates removed](tickets/055-spell-and-spell-lift-tests-out-and-duplicates-removed.md) (blocked by 020, 025)

### Phase 4: seams

- [Old live saves and the legacy rule flags](tickets/056-old-live-saves-and-the-legacy-rule-flags.md) (grilling, blocked by 018)
- [One effect-tree walker](tickets/057-one-effect-tree-walker.md) (blocked by 039)
- [Per-feature rules epochs](tickets/058-per-feature-rules-epochs.md) (optional, blocked by 001, 018, 057)
- [Structured engine events and plan kinds](tickets/059-structured-engine-events-and-plan-kinds.md) (blocked by 042, 048, 053)
- [Encounter settings replace the start flags](tickets/060-encounter-settings-replace-the-start-flags.md) (blocked by 051, 053, 054)
- [Retire the legacy rule branches](tickets/061-retire-the-legacy-rule-branches.md) (blocked by 042, 056, 060)
- [One rules module for math shared by the engine and the policy](tickets/062-one-rules-module-for-shared-math.md) (blocked by 042, 049, 053)
- [Fold spell_baseline into the lift generator and collapse the digest wrappers](tickets/063-fold-spell-baseline-and-collapse-the-digest-wrappers.md) (blocked by 051, 055)
- [Reaction decider behind a rules-owned interface](tickets/064-reaction-decider-behind-a-rules-owned-interface.md) (blocked by 042, 048)
- [Split pre_cast and move the target rules to the rules side](tickets/065-split-pre-cast-and-move-the-target-rules.md) (blocked by 042, 048)
- [An engine query interface for the policy](tickets/066-an-engine-query-interface-for-the-policy.md) (blocked by 062, 064)

### Phase 5: hooks and crates

- [Feature hooks for turn start and turn end](tickets/067-feature-hooks-for-turn-start-and-turn-end.md) (blocked by 044, 057)
- [Feature hooks for casts and damage, and policy feature gates](tickets/068-feature-hooks-for-casts-and-damage.md) (blocked by 049, 067)
- [Split bench-core into crates?](tickets/069-split-bench-core-into-crates.md) (grilling, blocked by 027)
- [Crate split: rules and policy](tickets/070-crate-split-rules-and-policy.md) (blocked by 023, 053, 063, 064, 065, 066, 068, 069)
- [Crate split: sim and live](tickets/071-crate-split-sim-and-live.md) (blocked by 070)

### Phase 6: tests

- [One test-support module and one data helper](tickets/072-one-test-support-module-and-one-data-helper.md) (blocked by 023, 037, 045, 050, 052)
- [CLI tests become the journey layer](tickets/073-cli-tests-become-the-journey-layer.md) (blocked by 054)
- [Determinism checks replace golden outcome strings](tickets/074-determinism-checks-replace-golden-outcome-strings.md) (blocked by 072)
- [Assert structured fields instead of prose](tickets/075-assert-structured-fields-instead-of-prose.md) (blocked by 059, 072)
- [Engine tests go through step](tickets/076-engine-tests-go-through-step.md) (blocked by 044, 072)
- [Policy tests go through choose](tickets/077-policy-tests-go-through-choose.md) (blocked by 049, 072)
- [Batch, live and lift tests go through their interfaces](tickets/078-batch-live-and-lift-tests-go-through-their-interfaces.md) (blocked by 051, 053, 063, 072)
- [Delete or strengthen the shallow and duplicate tests](tickets/079-delete-or-strengthen-shallow-and-duplicate-tests.md) (blocked by 072)
- [Cover the untested branches](tickets/080-cover-the-untested-branches.md) (blocked by 072)
- [Close out: measure again and reconcile the docs](tickets/081-close-out-measure-again-and-reconcile-the-docs.md) (blocked by 027, 031, 033, 034, 036, 058, 061, 071, 073, 074, 075, 076, 077, 078, 079, 080)

### Grilling tickets

- Open: [Split bench-core into crates?](tickets/069-split-bench-core-into-crates.md) (blocked by 027)
- Closed: [A sampling profiler for the policy hot path](tickets/029-a-sampling-profiler-for-the-policy-hot-path.md), [Old live saves and the legacy rule flags](tickets/056-old-live-saves-and-the-legacy-rule-flags.md), [Early stopping for panel cells and the curve](tickets/028-early-stopping-for-panel-cells-and-the-curve.md), [Regeneration policy for reference data (ADR 0033)](tickets/001-regeneration-policy-adr-0033.md), [Incremental compile cache](tickets/002-incremental-compile-cache.md), [Test tiers: what leaves cargo test](tickets/003-test-tiers.md), [User-facing batch speed defaults](tickets/004-user-facing-batch-speed-defaults.md)
