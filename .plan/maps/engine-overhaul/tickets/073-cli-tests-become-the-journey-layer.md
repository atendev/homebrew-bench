---
id: 073
title: CLI tests become the journey layer
type: task
mode: AFK
status: open
blocked_by: [054]
claimed: true
---

## Question

The 40 CLI tests run the debug binary about 230 times, and many re-test rules that core tests already cover. Make `bench/tests/cli.rs` the journey layer: one test per user journey, plus checks of the envelope and exit codes. Keep each rule asserted at one level only.

## Done when

- [ ] `cli.rs` has one test per journey (monster report, determinism, spell lift, live encounter, baseline doctor and incremental regen), plus envelope and exit-code checks.
- [ ] Each duplicate pair below is reduced: the core test keeps the rule, and the CLI test keeps the envelope and the exit code. The report lists what was cut.
- [ ] The count of binary runs is recorded before and after.
- [ ] `store.rs:258` tests what its name says, or is renamed.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "redundant" lists of both audits, missing test (f).
- CLI test and the core test it duplicates (lines at 1177f6e): `cli.rs:384` and `batch.rs:1875`; `:408` and `batch.rs:2051`; `:971` and `batch.rs:2075`; `:497` and `spell_lift.rs:980`; `:769` and `stat_block.rs:613`; `:746` and `stat_block.rs:754`; `:950` and `live.rs:1519`; `:283` and `engine.rs:6348`; `:686` and `embedded.rs:65`.
- Live rules re-tested through the binary: `cli.rs:103, 119, 133, 164, 229, 252, 300, 352, 950`. Keep the envelope and exit code only.
- "Replay reproduces the log" is tested six times: `batch.rs:1875` and `cli.rs:384, 451, 553, 595, 619`. Merge `cli.rs:451, 553, 595`.
- The journeys mirror the verification skill's. The skill drives the release binary by hand; these tests are the same paths in `cargo test`.
- Earlier tickets already changed `cli.rs:646, 712, 726, 740`.
- Baseline: none.

## Resolution


## Handoff

Branch: `t3/cli-tests-journey-layer` (base wayfinder/engine-overhaul-master fad13e5). Last audit round: 0 (no council yet). Tag `wfm-engine-overhaul-073-1797830906`.

**Done (WIP commit, uncommitted-before: all of it):**
- Binary runs BEFORE: 237 across 50 tests (52 incl. 2 ignored). Per-test: `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-ecc8b9a3-1fa198e142d7979f/4472c4d4-bdc5-4958-985a-eda3ff1246c4/scratchpad/runs-before.by-test.txt`. Counter script `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-ecc8b9a3-1fa198e142d7979f/4472c4d4-bdc5-4958-985a-eda3ff1246c4/scratchpad/count.sh <label>` instruments cli.rs temporarily (restores it), runs the cli tests, writes `runs-<label>.log`.
- cli.rs: live journey test `a_live_encounter_runs_from_start_to_a_log_that_replays` replaces 7 live tests (start, undo/reissue, nimble, escape, override, standing, public log). Trimmed respond_take, legendary, lighting, cast-below-level, modeled-assume, live cast cap. Merged: monster report (384+710), homebrew monster (408+451), homebrew spell batch (497+553+595), baseline check+curve dry-run+fixture selector. Deleted lich cooldown test. Trimmed fixture_and_party.
- Core: store.rs `pre_one_versions_need_matching_minor` now tests its name. Added engine/tests/opportunity_and_legendary.rs lich cooldown test (replaces CLI lich test). Added batch/tests/assumptions.rs `homebrew_spell_clauses_refuse_until_each_is_assumed_and_a_stray_path_is_invalid` (CLI was sole copy).
- Pairs (CLI cut, core keeps rule): 384/batch reproducible; 408/unresolved_abilities; 971/an_assumption_on_an_ability_with_nothing_to_resolve; 497/spell_lift 980 + new batch test; 769/stat_block multiattack cast; 746/stat_block roll modifier; 950/live casts fly "refused spends nothing"; 283/engine legendary_actions_spend_their_own_usage + new lich test; 686/embedded tables.

**Left, in order:**
1. Run `nice -n 19 cargo test -q -p bench --test cli` under the flock; last full run had 1 failure, now fixed (journey needed an end-turn after escape). Rerun and check all pass. Also run `cargo test -p bench-core --lib`.
2. Run `/tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-ecc8b9a3-1fa198e142d7979f/4472c4d4-bdc5-4958-985a-eda3ff1246c4/scratchpad/count.sh after` for the AFTER run count.
3. `scripts/slow-tests.sh`; name new entries in the report.
4. Rename check: store test done. Run deslop (base wayfinder/engine-overhaul-master), then council-audit (round 1), loop to APPROVE, max 5.
5. Write report `.plan/maps/engine-overhaul/assets/073-cli-tests-become-the-journey-layer-report.md` (decisions, pairs, counts; unslop), commit with the work.
6. Record resolution in ticket (Resolution body, status closed, delete `claimed:`, remove this Handoff), run wf-time.py close, push (no force, no PR), return DONE.

**Notes:** 2 ignored tests untouched (killed-generate resume, panel full build). Dropped 1d6 fingerprint-edit pair from homebrew spell test (fingerprint-on-edit still asserted via pasted_source edit). Files: bench/tests/cli.rs, bench-core/src/{store.rs,batch/tests/assumptions.rs,engine/tests/opportunity_and_legendary.rs}.
