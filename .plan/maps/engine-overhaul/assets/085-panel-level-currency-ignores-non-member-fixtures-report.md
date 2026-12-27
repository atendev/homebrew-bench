# 085 Panel level currency ignores non-member fixtures: decision report

## Decisions

1. **What the level stores.** Options: (a) hash of every rated fixture's definition; (b) hash of every rated fixture's panel-cell row fingerprint at the level, both shapes; (c) list of all candidate ids. Chose (b), as a new `PanelLevel.pool` field. Reason: row fingerprints already fold in the fixture, party, control, seed and knobs, so one hash covers a fixture edit, an added or removed fixture and a knob change. Made by the main thread.
2. **Current rule.** A level is current only when both `fingerprint` (members' cells) and `pool` match. An empty `pool` reads stale (same rule as an empty `fingerprint`). Made by the main thread.
3. **Lift rows stay untouched.** `Rows::members` hashes members only, so `pool` is not a lift or control input and no lift row moves. Verified by the existing `spell_row_fingerprints` tests.
4. **One stamping helper.** `stamp_level` sets both stamps; generate, the dev stamp command and test helpers use it, so they cannot drift.
5. **Committed file.** Stamped with `bench baseline stamp-spells --panel` without fighting. `jq -S` diff with `del(.levels[].pool)` against the old file is empty. `baseline panel --dry-run` reports 9 reused, nothing to run; a real run into a copy is byte-identical.
6. **Test shape.** The council's round 1 blocking problem: the test added a fixture that the level did not select. Fixed: the test withholds a fixture the full pool selects, adds it back, and asserts the level reruns and now selects it. A member edit is checked on a fixture actually selected.

## Audit

Single-mode council (claude seat only; gemini and gpt out of quota). Round 1: DISAPPROVE 7, one blocking (test did not show the ticket's case), fixed. Declined minor: any rated fixture marks every panel level stale (conservative by design; it is what the ticket asks). Rebutted minor: `Rows::keys` yields both shapes (`row_fingerprint.rs:322-337`).

## Notes

- Touched `bench-core/src/spell_baseline.rs` (stamp helper and a test helper), `bench-core/src/spell_lift.rs` (a test struct literal), `bench-core/tests/spell_row_fingerprints.rs` (test helper). No edits to `bench/src/main.rs`.
