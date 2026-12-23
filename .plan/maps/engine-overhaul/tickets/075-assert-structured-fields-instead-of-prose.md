---
id: 075
title: Assert structured fields instead of prose
type: task
mode: AFK
status: open
blocked_by: [059, 072]
claimed: true
---

## Question

About 300 tests assert text of 30 characters or more, and 167 of them by exact equality. Most of that prose is incidental: the test cares about a fact, and the wording is only where the fact was readable. Now that events and plans carry fields (ticket 059), assert the fields.

## Done when

- [ ] The count of exact-equality assertions on text of 30 characters or more drops from 167 by at least half. The report states the grep used and both counts.
- [ ] Exact text stays only where the wording is the contract: the skill docs, error codes, and the log format of ADR 0006. The report lists what stayed and why.
- [ ] `tactics.rs:4397-4415` reads the constant it tests instead of hard-coding `0.25`.
- [ ] The test count is unchanged. Everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "golden text" item of the quality audit.
- Examples at 1177f6e (find by name; the tests moved): `batch.rs:1892, 1901-1904` (four sentences of policy prose in the HTML report); `spell_report.rs:565, 586` (14 exact phrases); `cli.rs:746, 769, 839` (error prefixes).
- Work one test file at a time. If the half-way mark does not fit one session, finish whole files, commit, and surface a follow-up ticket that names the files left.
- Baseline: none.

## Resolution


## Handoff

Branch `t3/assert-structured-fields-auto-mode`, wip commit on top of a43bcc89. Council rounds used: 2 (claude + gemini seats only).

Done: ~55 long-text exact asserts converted to field asserts (kind/actor_id/target_id) plus short `contains` of the tested fact; helper `assert_sole_reason` in `bench-core/src/engine/tests.rs`; debuffs/escapes tests read `condition_factor` and `NO_ACTION_FACTOR`. Count script `assets/075-count-long-text-asserts.py` (run from repo root; `REV=HEAD` for baseline): 101 at HEAD -> 46 now (the audit's 167 used another grep; the report states both). Full `cargo test` passed before the round-2 fixes; lib re-run after them passes (1182).

Left on purpose: live log lines (ADR 0006: live/tests/*, cli.rs REMOVE line), cast_card `Targets:` lines (skill doc), replay_command strings, error strings (effect.rs, modifiers_and_haste), install.rs file contents, spell/tests.rs Debug format, summon/log/testing false positives.

Council: round 1 claude 6 DISAPPROVE, gemini 7 DISAPPROVE (all fixed). Round 2: claude 6 DISAPPROVE (lighting facts dropped; fixed after), gemini round-2 reply still pending (task b3fc7ce4..., child thread of delegate; read with task_status). Next: read gemini reply, run round 3 on changed hunks (git diff HEAD~1 vs wip), then write decision report to `assets/075-assert-structured-fields-instead-of-prose-report.md` (grep + both counts, what stayed and why, declined minors), run `scripts`-free full `nice -n 19 cargo test` under flock, timing close, resolution, status closed, delete claimed line, commit, push, return DONE. Do not edit baseline.rs or scripts/slow-tests.sh.

Read first: the diff (`git diff wayfinder/engine-overhaul-master --stat`), `.plan/maps/engine-overhaul/assets/075-count-long-text-asserts.py`.
