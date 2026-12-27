# 184 decision report

## Decisions

1. How to keep the hand edits. Options: record them in `data/srd/corrections.json`; teach the importer to derive hit point bands and `plus` from prose; merge the committed fixture into the new output. Chosen: corrections (main thread). It is the importer's existing override, it covers two abilities, and it keeps the fixtures generated. Prose parsing would be new code for two cases, and merging would keep stale output alive.
2. Empty `agent_clauses`. The Slaying Bow has no clause left after the correction, so `classify` now drops the empty list and marks it `modeled` (main thread).
3. Guard against the next hand edit. Added `srd_importer_reproduces_the_committed_fixtures` in `bench-core/tests/fixtures.rs`: it runs the importer on a copy of its inputs and compares every fixture and both review files (main thread). It failed on the Solar and Incubus before the fix. It needs `python3`.
4. Key order. The importer writes sorted keys, so both fixtures were rewritten in that order. They parse equal to the old files. No engine version bump, epoch or regen; `bench baseline status` reports no stale row.

## Audit

Council, auto mode (single): round 1, claude APPROVE 8. gemini skipped (weekly quota used up), gpt skipped (17 Copilot credits left).

Declined minor problems:
- The test depends on `python3`: the repo's importer and scripts already require it.
- Each `agent_clauses` correction repeats its `effects` sibling's reason: every correction entry has to carry its own.

## Checks

`cargo test --workspace`: 1405 passed. Slow-test list not run: the new test is not a simulation test and takes under 1 s.
