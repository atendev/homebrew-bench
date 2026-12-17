---
id: 052
title: "batch.rs: tests, HTML report, SRD tables and party loading out"
type: task
mode: AFK
status: closed
blocked_by: [025, 031]
---

## Question

`batch.rs` has 3,202 lines. It mixes the fight loop with the user-facing monster report. Move out the tests and the parts that are not simulation.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Tests | 1800-3202 | `batch/tests.rs` plus topic files in `batch/tests/` |
| HTML report | 1517-1732 | `batch/report_html.rs` |
| SRD fact tables | 1735-1799 | `batch/srd.rs`, with `baseline::cr_word` beside it |
| Party loading | 1454-1512 | `party.rs`, with `pub use` for its 29 call sites |

## Done when

- [ ] The moves are their own commits, and `git diff --color-moved=zebra` shows them as moves.
- [ ] `render_html` (176 lines) is split into one function per report section, in a separate commit.
- [ ] `bench batch ogre --levels 5 --fights 20 --seed 1 --out <scratch>` writes a byte-identical `report.html` before and after.
- [ ] Test names and pass count are unchanged. The curve equality pass is identical.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (batch table, first steps of its order), A11.
- Blocked by 031 because tickets 030 and 031 edit the fight loop in this file.
- `Log` has private fields that span clusters. Keep it in the root for now; ticket 053 gives it a home.
- Baseline: moves no numbers. No regen.

## Resolution

Split `batch.rs` (3,256 to 1,515 lines) in five commits: tests to `batch/tests.rs` plus ten topic files, party loading (with `parse_levels`) to `party.rs` behind a `pub use`, SRD tables to `batch/srd.rs`, HTML report to `batch/report_html.rs`, then `render_html` split into nine section functions. `Log` stays in the root, `cr_word` stays in baseline. `report.html` for `ogre --levels 5 --fights 20 --seed 1` is byte-identical; the 66 test names and the 1060-test lib pass are unchanged. Council single-mode: APPROVE, round 1, score 9. Report: `assets/052-batch-tests-html-report-srd-tables-and-party-loading-out-report.md`.

Timing: wall 14m, active 14m, user 0s, wait 0s, blocked 0s | implement 12m, audit 2m (1 round) | tools 43 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 123k | cost $1.47 sonnet-5-5 + $0.00 haiku-5-5
