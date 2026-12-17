# 025 Drift checks move to the canary: decision report

Mode: auto, implemented by the child thread. Council: single-mode (Claude seat, haiku), round 1: APPROVE, score 8, 2 minor problems. Gemini and GPT seats were out of quota.

| # | Question | Options | Choice | By | Audit |
|---|---|---|---|---|---|
| 1 | How does `check` differ from `status`? | New `Check` clap variant sharing `StatusArgs`; or a flag on `status` | Separate `Check` variant. Both build the same `CurveStatus`; `status_outcome(check, ..)` turns a stale curve, panel or spell table into error `stale_baseline` (exit 2, report in `error.details`). | implementer | fine |
| 2 | Which error code? | Reuse `internal`; new code | New `ErrorCode::StaleBaseline`, exit 2 (the rules-forbid group). 003 asked for a new code. | implementer | fine |
| 3 | How does the canary re-simulate one cell? | Add a level filter to `baseline::generate`; reuse `verify::named` and `verify::run` | Reuse `verify`. No change to generation. Skipped with an `eprintln!` when `row_status` names `curve ogre level 2` stale. | implementer | fine |
| 4 | What does the dryad recursion test become? | No fights (loses the recursion check); 1 fight per level | 1 fight for each of 20 levels (was 2). It still exercises the control recursion; a no-fight test would weaken it. | implementer | declined to go to zero fights |
| 5 | How is the non-zero `check` path proven? | Use the embedded tables; a scratch copy | Scratch copy of `data/baseline` with one cell fingerprint set to `stale`. The exit-0-iff-current assert holds whatever the embedded state. | implementer | fine |
| 6 | `--rows` for verify | Add it | It already exists (ticket 015). Proved on 22 rows (ogre 20 cells, `lift sleep at level 1 for party level 1`, `panel hezrou single level 5`): verified, 2.1 s. Added to the baselines journey. | implementer | fine |
| 7 | N for `verify --sample N` in the merge order | 5, 15, 30 | 15: 61 s measured, 45 rows. The 2-minute budget allows about double; kept 15 because only 15 was measured. | implementer | minor 2 (extrapolated figure) fixed by measuring |
| 8 | Version bump? | Bump to 0.1.87; none | None, with a CHANGELOG line. 034 runs in parallel and a bump would conflict in `Cargo.toml` and `Cargo.lock`. | implementer | fine |
| 9 | ADR 0033 | Pointer line | One bullet under Decisions. | implementer | fine |

Audit minor problems: (1) stale message named only `generate`: fixed, now says `generate` (or `panel`). (2) the 100 s figure was extrapolated: replaced by the measured 61 s. Declined: none.

Not met: the ticket's "cargo test about 22 s or less". At this checkout lib takes about 105 s and cli about 101 s on a quiet machine, the same before and after (ticket 006 measured 15.2 s and 3.6 s). The calibration target is met (15.85 s to 1.7 s). Details in `timings.md`. Surfaced as a new ticket.

Guard hold: one `python3` heredoc editing `bench/src/main.rs` was held by the shell guard; the user chose Skip, and the edit was made with the Edit tool.
