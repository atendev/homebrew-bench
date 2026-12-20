# 055 spell.rs and spell_lift.rs: tests out and duplicates removed

Council: single-mode (claude seat only, gemini and gpt out of quota). Round 1 DISAPPROVE 6, round 2 APPROVE 8. Used the repo's flow, not the runner's commit question (the master's brief set commit-always).

## Decisions

1. **Move the tests.** Question: how to move `spell.rs`'s test module. Choice (implementer): cut lines 558-1698 into `spell/tests.rs`, dedent four spaces, `#[cfg(test)] mod tests;` in the root. Own commit f5eaea9. Non-move edit: four `include_str!` paths gain one `../` (the file is one directory deeper). 58 `#[test]` before and after, 58 pass.
2. **`unmeasured_row`.** Option A: share a new `empty_row(plan, status)`. Option B: leave it. Chose A (implementer). `measured_row` and `unmeasured_row` now both build from it; a new `Row` field is set once.
3. **`check_assumptions`.** The ticket calls it a copy of `batch::prepare`. It is not: `prepare` checks counts, ability assumptions, monster unresolved clauses and party levels; lift refuses non-spell paths and has none of those. Merging would change which error fires first. Chose: factor only the shared "names no clause of a loaded homebrew spell" check into `batch::check_spell_clause_paths` (in `batch/assumptions.rs`), used by both. Implementer.
4. **`replay_command`.** Also not a copy: different head, different `--fights` default, and batch interleaves `--party`/`--levels` between the shared flags. Chose: `push_run_flags` and `push_lighting_and_invocation` in `batch.rs`, used by both, flag order kept. Implementer. These are small helper additions in `batch.rs` and `batch/assumptions.rs`, not only visibility edits; no sibling ticket owns those files.
5. **Premise.** Done-when item 2 reads "one implementation" of each function. Met for every piece of duplicated logic; the two outer functions remain because they differ in behaviour. Council round 1 raised this as blocking; rebutted with the source comparison; seat approved in round 2.

## Evidence

- Pre-change binary copied aside before any edit. After each dedupe commit: `bench batch --test-spell sleep --fights 2 --out <scratch>` stdout, `lift.json`, `logs/`, `report.txt` and the replayed fight (`--row 1 --member mummy:single --fight 0`) compared with `diff -r`: identical. A run with `--max-rounds 5 --lighting darkness` also identical.
- Spells equality: `baseline generate --spells --fights 1 --threads 4` into scratch before and after: `cmp` identical.
- `cargo test -p bench-core --lib`: 1059 passed, 2 ignored. `cargo test -p bench`: all pass.

## Audit

Round 1 (claude 6, DISAPPROVE): blocking, the two functions still exist twice. Rebutted (decision 5). Minor, evidence not checkable from the diff: declined, the evidence is above.
Round 2 (claude 8, APPROVE): one minor, "the SPELL_PATH filter is dropped in lift". Declined: the helper keeps the filter, and lift's earlier guard makes it a no-op there. Unchanged behaviour, shown by the identical outputs.
