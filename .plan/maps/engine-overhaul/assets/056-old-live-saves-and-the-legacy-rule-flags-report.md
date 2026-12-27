# 056 Old live saves and the legacy rule flags: decision report

Grilling ticket, auto mode. The main thread wrote the questions with a recommendation for each. A sonnet grilling subagent answered over two rounds. The council ran single-mode (claude seat only, haiku), because the Gemini and GPT seats are out of quota.

## Evidence (main thread, at 8b8a614)

- Flag arrival on `main`, from `git log --first-parent main -S "pub <flag>: bool" -- bench-core/src/encounter.rs` and the root `Cargo.toml` version at that commit. `bench/src/main.rs` set each flag true from that commit. The order: reaction_windows 0.1.5, spell_cast_windows 0.1.28, teleport_near 0.1.34, long_durations 0.1.35, round_durations 0.1.47, flat_save_bonuses 0.1.55, repeat_saves 0.1.57, end_of_turn_repeat_saves 0.1.59, delayed_effects 0.1.60. This is a strict chain.
- Committed saves in `bench-core/tests/data` (true flags read by script): 0.1.4 has none. 0.1.5, 0.1.6 and 0.1.24 have the first one. 0.1.45 has the first four. The three pre-delayed saves (0.1.59) have the first eight. pre-srd-clauses (0.1.60) has all nine. All are prefixes.
- `game_hash` serializes the whole state through `serde_json::Value` (no `preserve_order`), and `store::check` compares it with the last log entry. The settings wire form must therefore stay byte-identical.
- Read sites, from `grep -o "settings\.<flag>\b"` split at each file's `#[cfg(test)]` line: production 29 (engine.rs 20, zone.rs 4, tactics.rs 2, encounter.rs 1, store.rs 1, cast_card.rs 1). The ticket's "live.rs 1, delayed.rs 1" are a test and a doc comment. There are about 45 single-flag test assignments.
- Version checks: `Require` for state, log, spell card and every step. `Ignore` for replay. There are 11 `Require` loads of committed saves in tests. The `compatible` doc comment does not match its code.
- Docs that name the flags: ADRs 0005, 0018 and 0019, and four CONTEXT.md terms. The `reaction_windows` doc comment wrongly says batch leaves it off.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | Old saves | keep and collapse / cut-off / upgrade on load | Keep all saves replayable. Collapse into one ordered value. No cut-off planned; a later one would be named by vintage. | main thread recommended, grilling subagent accepted |
| 2 | Version rule | not-newer semver / same 0.minor / exact | A save loads when its version is not newer than the engine's. No bump refuses anything. A newer save gets `engine_version_mismatch`. Replay keeps `Ignore`. | recommended, accepted |
| 3 | Name | rules vintage / rule stage / rules revision / rules level | rules vintage (`RulesVintage`, `settings.rules_vintage`), variants named after each rule | recommended, accepted |
| 4 | Wire form | bool keys as a prefix / new single field | Keep the bool keys. Refuse a non-prefix key set as `state_tampered`. | recommended, accepted (subagent added a round-trip test over all committed saves) |
| 5 | Single-flag tests | set a vintage / test-only override | Set a vintage. Explain any expected value that moves. | recommended, accepted |
| 6 | Documents | new ADR 0034 plus edits / edit 0002, 0005 and 0007 only | New ADR 0034. Edit 0002, 0005, 0007, 0018 and 0019. 0033 is unchanged. Edit CONTEXT.md. | recommended, accepted |
| 7 | Future rule changes | always add a step / only when needed | Always add a step. Also bump `RULES_EPOCH` when batch outcomes move. | recommended, accepted |
| 8 | Where that rule lives | ADR, CONTEXT.md and an AGENTS.md line / ADR only | Include the AGENTS.md line, and flag it in the 061 report as beyond the listed documents. | recommended, accepted |
| 9 | Pretend-0.2.0 test | pure `loadable(recorded, running)` / env override | Pure function, with extra cases from the subagent | recommended, accepted |
| 10 | Unparsable version | exact-match fallback / tampered | Keep the exact-match fallback and unit-test it | recommended, accepted |

Ticket 061's scope is confirmed, with corrected counts, the wire-form and refusal tests, two stale doc comments, and ADRs 0018 and 0019 added. No new ticket.

## Audit

- Round 1: claude seat APPROVE 8. Gemini and GPT were skipped (single-mode).
- Minor 1 (the chain was not checked by the seat) was rebutted: measured with the `git log -S` command above.
- Minor 2 (the site counts were not checked by the seat) was rebutted: measured with the grep above.
- No problem was declined.
