# Decision report: a corrupt fixture file returns an error

Ticket 121, type task, auto mode. No grilling; the implementer made every decision.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| D1 | How to cache the embedded hash and curve when the parse can fail | cache only success and reparse on error; cache the `Result` and clone the error | Cache the `Result` in the `OnceLock` and clone the `BatchError` out. A corrupt build then fails the same way each call, with no reparse. | implementer |
| D2 | How `compare` gets the curve without its own `Result` | make `compare` return `Result`; add a `now` field to `RunReading` | `RunReading.now`. The caller, `batch::run`, takes the error with `?`. `compare` and its verdict logic stay unchanged. | implementer |
| D3 | How `fingerprints_for` reports the error | `Result<Fingerprints, BatchError>`; panic | `Result`. Callers in `batch.rs`, `spell_panel.rs`, `spell_lift.rs`, `reference_cmd.rs` and `generate.rs` propagate it. `spell_panel::journal_digest` also returns `Result`. | implementer |
| D4 | How to test a corrupt fixture | corrupt the embedded data; split out the parser | Split `parse_fixtures` out of `embedded_fixtures` and test it with a broken file. The embedded data stays untouched. | implementer |
| D5 | `embedded_spells` also has an `expect` | convert it too; leave it | Left alone. It is a different embedded file, the ticket names fixtures only, and it has more callers. Surfaced as a new ticket. | implementer |

## Changes

`bench-core/src/baseline.rs` (both fixture `expect` calls gone, `standard_party` error propagated as well), `batch.rs`, `spell_panel.rs`, `spell_lift.rs`, `bench/src/generate.rs`, `bench/src/reference_cmd.rs`. `tests/calibration.rs` gets `.unwrap()` on two calls. No fight outcome, fingerprint input or data file changed, so no regen and no `RULES_EPOCH` bump.

## Audit

Round 1, two seats (GPT out of quota): claude 8 APPROVE, gemini 9 APPROVE.
Declined minor: the new test covers `parse_fixtures` only, not the cached path through `current_curve` (claude seat alone). The cached path is plain `Result` cloning and the embedded data cannot be corrupted in a test.

## Evidence

`cargo check --workspace --tests` clean. `cargo test --workspace`: all pass (1183 bench-core lib tests).
