# 109 Reject zero-valued zone durations at load: decision report

| Decision | Options | Choice | By |
| --- | --- | --- | --- |
| Where to refuse | `check_zones` in `effect.rs`, or the serde parse of `Duration` | `check_zones`, beside the other zone checks, so only zones are affected and the message names the zone | implementer |
| Which values | `Rounds`, `Minutes`, `Hours`, `Days` at 0 | All four; other variants carry no count | implementer |
| Version bump | Bump engine, or none | None: load-time only, no baseline moves, and sibling children in the batch bump versions (merge clean) | implementer |
| Test | One test per unit, or one loop | One test looping the four units, also loading a value of 1 | implementer |

Audit: APPROVE round 1 (auto, two-seat). claude 8, gemini 8, gpt skipped (Copilot credits 18 <= 20).
Declined minor (both seats): sibling tickets 086 and 098 `claimed: true` flips appear in a diff against main. They are not in this branch's commit (3 files: CHANGELOG, effect.rs, spell.rs).
Tests: full `cargo test` passes (937 core tests).
