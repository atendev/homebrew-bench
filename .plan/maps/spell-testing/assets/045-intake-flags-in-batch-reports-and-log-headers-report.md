# Decision report: Intake flags in batch reports and log headers

Built as [Intake flags on spell entries](../tickets/027-intake-flags-on-spell-entries.md) decided. Engine 0.1.54.

## Audit

Council round 1: APPROVE. Claude (haiku) 8, Gemini 10, GPT 9. All three seats sat (auto mode).

## Decisions made while building

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| Count suffix for exactly one flag | literal `1 intake flags`; `1 intake flag` | `, 1 intake flag`; the ticket's `N intake flags` covers the rest | implementer |
| Where the suffix is built | format it in batch.rs and live.rs; one method | `SpellEffect::log_stamp`, used by both headers | implementer |
| `report.txt` layout | count only; one line per flag | `  Flag: <path>: <note>` under the entry, the cast card's wording | implementer |
| HTML layout | extra table rows; list in the entry's cell | `<ul>` of `Intake flag <path>: <note>` in the entry's cell, escaped, absent without flags | implementer |
| `serde(default)` on a serialize-only row | leave out; include | included, as the ticket says | implementer |
| ADR 0021 | leave; extend the "Where flags live" bullet | extended with reports and header counts | implementer |

## Minor problems declined

- Claude: the CHANGELOG entry shows no version heading above it. The file has one `Unreleased` section and each entry names its engine version.

Claude's other minor problem (the temporary `audit-045.diff` in the worktree) is fixed: the file is deleted and was never committed.

## Checks

- `cargo test`: 686 passed, 0 failed, 1 ignored. The three new tests failed before the change.
- `bench baseline generate`, `panel` and `generate --spells` at `--threads 4`: only the `engine_version` lines moved. `panel` needs a rebuild before `generate --spells`, since the binary embeds the panel.

## For the master

Other tickets in this batch may also bump to 0.1.54. After a merge, one version number and one baseline regeneration cover both.

## Gates

Gates run: wayfinder-runner under wayfinder-master (council audit; commit without asking; no CI, no PR).
