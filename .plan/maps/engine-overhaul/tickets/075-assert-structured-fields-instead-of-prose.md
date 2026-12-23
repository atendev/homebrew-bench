---
id: 075
title: Assert structured fields instead of prose
type: task
mode: AFK
status: closed
blocked_by: [059, 072]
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

Timing: wall 32m, active 29m, user 0s, wait 2m, blocked 0s | setup 9m, audit 17m (3 rounds), fix 4m | tools 119 (11 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $3.27 sonnet-5-5 + $0.04 haiku-5-5
