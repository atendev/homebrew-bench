# 207 report: summon effects in a monster stat block

## Decisions

1. Apply the loader rules or refuse a direct summon? Options: apply; refuse every direct summon. Chosen: apply (main thread). A direct summon already resolves in the engine and the batch planner reads it (`tactics/read.rs` `top_summons`), so refusing it would remove a working monster ability.
2. May a stat block summon use `{calc}` formulas? Options: allow; refuse. Chosen: refuse (main thread). `resolve_summon` rejects a formula at cast time because no cast supplies numbers, so the loader says so up front.
3. Where does the check run? In `refuse_roll_modifier`, the per-effect check shared by every ability list (implementer). Trait auras already refused a summon in a zone.
4. Signature: `Summon::check` and `Effect::check_summons` take `Option<u8>`; `None` means stat block (implementer).
5. Version: engine 0.1.110, no epoch or vintage bump (implementer). Outcomes of loadable inputs are unchanged, `bench baseline status` shows 0 stale. Same convention as ticket 203.

Read from the code before the change: a stat block summon template that did not parse reached `expect` in `row_fingerprint/features.rs`. Not reproduced by running it. The loader now refuses such a template.

## Gates

- Requirements and implementation-notes confirmations: skipped under the runner's override.
- Commit gate: committed with no question (child of wayfinder-master, auto mode). CI skipped; the master runs it.
- Tests: `cargo test` passes. Clippy warnings shown are outside the changed lines.

## Audit

Council round 1: APPROVE (auto, two-seat; GPT skipped, Copilot credits 17 <= 20). Claude 8, Gemini 9.

Declined:
- "Version bump has no Cargo.lock change": the lock file is updated in the commit; it was left out of the auditors' diff.
- "No row goes stale is not shown in the diff": `target/fast/bench baseline status` reported `stale: 0`.
