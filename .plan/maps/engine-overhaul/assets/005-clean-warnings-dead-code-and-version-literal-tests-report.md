# 005 Clean build warnings, dead code and version-literal tests: decision report

Audit: COUNCIL APPROVE, round 1, auto (two-seat) | claude 8 | gemini 10 | gpt skipped (Copilot credits 17 <= 20).
Declined: claude minor, keep the `assert_ne!(fingerprint, v3)` guard from the deleted test. The ticket orders that test deleted, and a fingerprint-differs-from-v3 check guards nothing real.

## Stale premises (ticket written at 1177f6e)
- `shape` warning: already gone (ticket 008). Release build printed only the `thiserror` warning.
- `engine.rs` orphaned doc comment and `live.rs` reaction_windows comment: not found in the current tree. Nothing to do.
- `tactics.rs` stub moved (now near line 253). Zones are modeled now, so the comment was corrected to say the stub always passes until spell testing wires it.
- Version literals: `batch.rs:1898` is now `batch/tests/fights.rs`; `tactics.rs:4377` is now `tactics/tests/forced_moves.rs`.
- "Two known red tests": gone; all tests pass.
- AGENTS.md already forbade hand-editing `data/baseline/*.json`; the rule was widened to stamps, fingerprints and the regen-ticket remedy.

## Decisions
1. Remove `thiserror` from `bench-core/Cargo.toml` and workspace `Cargo.toml`: no source uses it. Cargo.lock still holds it for other crates.
2. `fights.rs` builds the expected `Policy: {POLICY_ID} v{POLICY_VERSION} (` text from the constants.
3. Delete `the_fingerprint_carries_policy_version_17` (named 17, asserted 18). Lib tests: 1148 to 1147.
4. Two test-only warnings that `cargo test --no-run` showed (unused import `AbilityEntry` in `party.rs`; unused `state` in `engine/tests/streams.rs`) fixed. Both builds now print zero warnings.
5. No production logic touched. `bench baseline status` current, `verify --sample 5` ok (15 verified). No regen.
