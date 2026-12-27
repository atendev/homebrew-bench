# Decision report: a corrupt effects file returns an error

Ticket 123, type task, auto mode. No grilling; the implementer made every decision.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| D1 | How `embedded_spells` reports a corrupt file | return `Result<_, BatchError>`; keep the `expect` | `Result`, with the catalog's parse message in `BatchError::Invalid`. `GenerateSpec::journal_digest` (curve) now returns `Result` too. Callers propagate. | implementer |
| D2 | `spell_panel::effects_hash` has the same `expect` on the same file | convert it; leave it and surface a ticket | Converted. Leaving it would keep a panic on the same corrupt file. | implementer |
| D3 | How to test a corrupt file when the data is embedded | corrupt the data; split out the parser | Split `spell::parse_catalog` and `spell_panel::hash_effects`, as ticket 121 did for fixtures. | implementer |

## Changes

`bench-core/src/baseline.rs`, `spell.rs`, `spell_panel.rs`, `spell_lift/table.rs`, `spell_lift/generate.rs`, `tests/spell_row_fingerprints.rs`, `bench/src/generate.rs`, `bench/src/reference_cmd.rs`. No file under `tactics/` changed. No fight outcome, fingerprint input or data file changed: no regen and no `RULES_EPOCH` bump.

## Audit

`APPROVE` in round 1, two seats (GPT out of credits): claude 8, gemini 10.

Declined minor (claude seat alone): the baseline test feeds `srd_spells` a parse error instead of going through `embedded_spells` itself. The embedded data cannot be corrupted in a test, and ticket 121 used the same split.

The claude seat's other minor, the untracked scratch diff, is fixed: the file was deleted before the commit.

## Evidence

`cargo test --workspace` passes (1185 bench-core lib tests). `bench baseline status` and `--spells`: 0 stale of 6,820 rows. `scripts/slow-tests.sh`: nothing over 10 s.

## Gates

The runner's commit gate was skipped on the master's instruction: commit, no question. CI skipped, no PR, no merge.
