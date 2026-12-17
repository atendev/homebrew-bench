---
id: 016
title: Incremental generation with a full rebuild option
type: task
mode: AFK
status: open
blocked_by: [010, 014, 083]
claimed: true
---

## Question

Give the reference data one generation interface in bench-core: plan the rows, compare fingerprints, run only the stale rows, and assemble the table from committed, journaled and fresh rows. `--full` re-runs everything, for a real rule change.

## Done when

- [ ] On an unchanged repo, `baseline generate`, `generate --spells` and `baseline panel` run zero fights and leave the files byte-identical.
- [ ] A test edits one fixture in a scratch data set: exactly that fixture's rows re-run, and the merged table's pooled cells equal `build_cells(fixtures)`.
- [ ] A test shows a row generated alone equals the same row from a full run, and that output is identical across thread counts.
- [ ] `--full --fights 1` gives rows byte-identical to the pass taken before this change (all three tables).
- [ ] The progress output says how many rows were reused and how many ran.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A1 (`regenerate(set, selector, mode)`), Q1, Q2, missing tests (a), (b) and (d) in the architecture audit. Conflict C5 in [merge notes](../assets/merge-notes.md).
- Files: `baseline.rs:400-513` (`run_fixture`, `generate`, `run_parallel`), `spell_panel.rs:297-334`, `spell_baseline.rs:103-151`, `bench/src/main.rs:1220-1287` (three generate arms that repeat spec building and progress closures).
- Change: one generator loop over row jobs for all three tables. Mode is incremental by default, or full. The selector is in the interface now; its CLI flags come in [Generator CLI: selectors, dry run and one job pool](017-generator-cli-selectors-dry-run-and-one-job-pool.md).
- The journal from ticket 009 is the crash safety. A killed full run resumes from it.
- Aggregates such as `CrCell` are always rebuilt from rows, never merged.
- Keep assembly in id order.
- From [Stale reasons stay in the file, per row](083-stale-reasons-stay-in-the-file-per-row.md): a partial per-cell regeneration must restamp the row's fixture hash together with its cells.
- Baseline: moves no numbers. No regen. The first real incremental run is ticket 018.

## Scope change from ADR 0033 (ticket 001)

`--full` is the response to an epoch or policy bump. A partial regen never repairs a canary failure caused by changed code.

## Resolution


## Handoff

Branch `t3/incremental-generation-full-rebuild`, base 2027cdb. The work is committed as `wip:`; the SHA is on the branch head. Audit round so far: 0 (no council run yet).

**Done (all verified):**
- New `bench-core/src/regen.rs`: `Mode`, `Selector` (All or Only(ids)), `Regen {mode, selector, prior}`, `Committed`, `Fate`, `Generated {table, reused, ran}`, with unit tests.
- `generate_journaled(spec, &Regen, progress, journal) -> Generated<T>` in `baseline.rs` (unit: fixture, 20 rows), `spell_panel.rs` (unit: party level) and `spell_baseline.rs` (unit: spell). `generate()` still returns the table and runs full. `run_fixture` stays callable alone.
- `bench/src/main.rs`: `--full` on `generate` and `panel`. `read_prior` reads `--out` as the prior. Each run prints `<table>: N rows reused from the committed table, M ran` and adds `committed {reused, ran}` to the JSON.
- Curve keeps the prior file-level `inputs` when no row ran (the committed file says 0.1.85 with `adopted_from`).
- Tests added and passing: edited fixture reruns only its rows, pooled cells equal `build_cells`, row alone equals full run, thread counts 1/2/3 equal, panel and lift reruns only the stale unit.
- Proof: unchanged repo gives zero fights and byte-identical curve and panel. The lift table did too, after `stamp-spells` on a scratch copy, because the committed lift rows carry no fingerprints (main is red on purpose until ticket 018). `--full --fights 1 --threads 4` rows are byte-identical to the 2027cdb binary for all three tables.
- `cargo test --workspace`: only the two known-red lift tests fail.
- Doc line added in `.agents/skills/verify-homebrew-bench/features/baselines.md`.

**Left, in order:**
1. Run `deslop` on the diff against 2027cdb. It was invoked, but no edits were made.
2. Run the `council-audit` loop (rounds 1 to 5) against the Done-when list.
3. Write the decision report at `assets/016-...-report.md` (skip unslop), commit it.
4. Run the Timing close, fill `## Resolution`, delete this section, commit, push without forcing, return DONE. No PR, no CI.

**Surfaced ticket to report:** "Panel level currency ignores non-member fixtures | task | blocked-by 016". A new or edited fixture outside a panel level's members can change the selection, but the level fingerprint covers members only, so an incremental panel run keeps the level. A fix needs fixture hashes stored in the panel. Also note: a partial regen runs a whole fixture (20 rows) at once, so the fixture hash is restamped with its cells.

**Read first:** `bench-core/src/regen.rs`, `committed_fixture` and `generate_journaled` in `baseline.rs`, `committed_level` in `spell_panel.rs`, `committed_spell` in `spell_baseline.rs`, `read_prior` in `bench/src/main.rs`.
