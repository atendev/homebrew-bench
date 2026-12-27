# Decision report: Build concentration-tied repeat saves

Ticket: [058](../tickets/058-build-concentration-tied-repeat-saves.md). Build ticket. The design was fixed by [055](../tickets/055-durations-that-end-on-concentration-loss-or-a-repeat-save.md) (report: [055 report](055-durations-end-on-concentration-or-repeat-save-report.md)); this report lists only the choices made while building and auditing.

## Built

- `Duration::UntilSave` gains `concentration: bool` (serde default false, skipped when false) and `Duration::held_by_concentration()`. Every site that asked "does concentration hold this instance" calls it: `end_held`, `holds_by_concentration`, `end_concentration_on_leaving`, the modifier test in tactics `breaks_own_concentration`, the lethargic check. The opponent-condition test in `breaks_own_concentration` is unchanged.
- Load refusal in `spell.rs` for a spell entry with `concentration: false` holding the flag in any nested effect list (including `on_end` and `delayed`). The error names the fix. Stat block actions may carry the flag.
- 15 tests in `engine/tests/concentration_repeat_saves.rs` and `spell.rs`, covering each bullet of the 055 build notes.
- Docs: schema doc comment, CONTEXT.md "Repeat save", ADR 0005 bullet, spell-intake reference, CHANGELOG, engine 0.1.64.
- Baselines (`curve.json`, `spell-panel.json`, `spell-lift.json`) regenerated with `--threads 4`. Each moved only in `engine_version`; no cell moved, as forecast. Full `cargo test`: 788 passed, 0 failed.

## Decisions made while building

| # | Question | Options | Choice | Made by |
| --- | --- | --- | --- | --- |
| 1 | Does the flag need a settings gate | per 055: none | none; a state without the field refolds to the same hash (test) | 055 decision, implementer followed |
| 2 | Where does the load refusal walk | spell `effects` only; or every nested list plus `delayed` | every nested list including `on_end` and `delayed` | implementer, matches the 055 build note |
| 3 | Other `Duration::Concentration` matches | change all; decide each | each match was read; only "held by concentration" questions were moved to the helper | implementer |
| 4 | Branch handling at pickup | reuse old branch; new branch | new branch `t3/concentration-repeat-saves-auto-3` from handoff SHA 26eb21e (old worktree holds the earlier branch); master merged in cleanly, no CHANGELOG conflict | main thread |

## Audit

Council round 1, auto mode, full three seats (all had quota and could run). Verdict APPROVE.

| Seat | Verdict | Score | Problems |
| --- | --- | --- | --- |
| claude (haiku) | APPROVE | 9 | none |
| gemini | APPROVE | 8 | 2 minor |
| gpt | APPROVE | 9 | none |

Declined minor problems (each raised by one seat only):

1. `effect.rs:294` doc comment says "Only an entry with `concentration: true` may use it" where "spell entry" is more exact, since stat block actions may carry the flag. Declined: wording only, the rule is documented exactly in CONTEXT.md and ADR 0005.
2. `spell.rs:708` test asserts only `err.contains("effects[0]")` for every nested path case, not the full path, and has no `on_hit` case. Declined: every case still proves the refusal fires and the on-side is accepted; a tighter path assertion would not change what the engine accepts.

## Gates skipped

Commit-gate question (step 5), CI (steps 6 and 7) and unslop on this report, per the master's brief. The master merges and runs CI.
