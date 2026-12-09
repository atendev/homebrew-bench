# Decision report: Build SRD agent clauses on cast (ticket 043)

Task ticket, auto mode, three build threads (two handoffs). The main thread decided and built; a three-seat council audited (claude haiku, gemini-4-neon, Copilot default). The decision itself is ticket 026's; this report covers what the build decided.

## Decisions

1. **Where the gate sits.** The ticket called it `cast_spell`; the code has it in `commit_cast` (`bench-core/src/engine.rs` ~1073), which every cast path shares, including pre-casts. Options: drop the `is_homebrew()` check there; add a second path for SRD. Choice: drop the check, so one loop logs both. Main thread.
2. **Existing tests that asserted "SRD casts log no clauses".** The Shield reaction test and the delayed-effects "unmodeled cast" test. Options: delete the assertions; flip them to the new behaviour. Choice: flip. Shield now asserts its one clause text; the other test is renamed for what it still proves, that an unmodeled spell has none. Main thread.
3. **Pre-change replay test.** Options: hand-built state; a state saved by engine 0.1.60 before the edit. Choice: the saved state, `bench-core/tests/data/pre-srd-clauses.json`, because only a real old state shows replay still matches. The test replays it, then re-folds it and checks the only lines gained are `agent clause` lines for the four SRD casts in it. Main thread. Council round 1 (earlier thread) found the file untracked; committed.
4. **Pre-delayed refold test.** It compares recorded log lines with a re-fold and now sees clause lines the saved states lack. Options: filter `, agent clause: ` lines in the comparison; regenerate those fixtures. Choice: filter, since those fixtures hold only SRD spells and the point of the test is hash and effect lines. A claude seat called it minor in round 1. Declined to change further.
5. **`pre_cast::lasts` stays homebrew-only for clauses** (ADR 0024). Left alone; out of scope. `pre_cast_spell` itself goes through `commit_cast`, so SRD pre-casts do log clauses (a gemini seat noted my brief worded this loosely; no code change).
6. **Version.** Master moved to engine 0.1.61 (policy v8, ticket 036) while this branch also took 0.1.61. Choice: merge master, bump to 0.1.62, move the CHANGELOG line and the ADR's "since engine" to 0.1.62. Curve, spell panel and spell lift regenerated at 0.1.62 (`--threads 4`); against master only the `engine_version` line changed in each. Master's baseline files were taken on conflict, then regenerated.
7. **Docs.** `live-mode.md` line 34 is one rule (log after a cast, cast card before a PC's cast, no `effects.json`). ADR 0022's Log bullet covers SRD and homebrew; its "not yet built" SRD bullet is removed. CHANGELOG line added.

## Tests

- An SRD cast (dominate-person) emits its three clauses in order, then `upcast_clause`, then `save`.
- A countered SRD cast emits no clause or `upcast_clause`.
- The public view hides a monster's SRD clauses and shows a PC's; the private log shows both; replay matches.
- The saved 0.1.60 state replays, and re-folding gains only the clause lines.
- Whole workspace: 770 tests pass (38, 10, 5, 697, 10, 10), 0 failed.

## Audit

- Round 1 (earlier thread): claude APPROVE 8, gemini APPROVE 8, gpt DISAPPROVE 7. Blocking: fixture untracked, fixed.
- Round 2 (this thread, after the merge and bump): claude DISAPPROVE 7, gemini DISAPPROVE 7, gpt APPROVE 8. All three flagged ADR 0022 saying engine 0.1.61 where the change ships in 0.1.62 (two as minor, gemini as blocking). Fixed.
- Round 3, confirming round on the changed hunk: claude APPROVE 9, gemini APPROVE 10, gpt APPROVE 9.
- Verdict: COUNCIL APPROVE, round 3, claude 9, gemini 10, gpt 9.
- Declined minor problems: 1 (gemini, round 2: my brief's loose wording about pre-casts; no code defect). Earlier: the pre-delayed refold filter (claude, round 1).

## Surfaced

None.
