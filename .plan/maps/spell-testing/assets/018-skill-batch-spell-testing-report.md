# Decision report: Skill: batch spell testing

Ticket 018 was built over two threads. The first wrote the steps and ran council round 1, then handed off. The second fixed one round 1 minor and ran rounds 2 and 3. No grilling ran: the ticket is a task and its Notes fixed the content. The `code-review` pass ran inline, with no extra subagents. Auto mode: no question went to the user.

## Build decisions

| # | Question | Options | Choice and reason | Who |
|---|---|---|---|---|
| 1 | Where do the batch steps live? | Inline in `SKILL.md`; extend `spell-intake.md` or `batch-mode.md`; a new reference | New `references/spell-batch.md`, one reference per job, so the monster flow and intake stay unchanged | implementer |
| 2 | How does `SKILL.md` route a pasted spell? | One spell bullet; two bullets by intent | Two bullets: test or compare goes intake then spell batch; a cast in a fight goes intake then live mode. Description and vocabulary list updated | implementer |
| 3 | What changes in `spell-intake.md`? | Leave it; route its end by intent | Its last step sends a batch test to `spell-batch.md` and live play to `bench start --spell`, and its intro names batch runs | implementer |
| 4 | How are clauses settled before a run? | Assume only; model, ignore or assume | All three. Modeling reruns intake validation and renumbers later agent clauses. The reference says an ignored and an assumed clause fight the same way | implementer |
| 5 | Which run options may the agent change? | Any; defaults unless the user asks | Defaults, since the spell baseline used them. Other values only on request, with the baseline-mismatch warning expected | implementer |
| 6 | In what order is the report read? | Placement first; doubts first | Warnings, clause resolutions, row notes and intake flags first, then scope, rows and samples | implementer |
| 7 | May placement grade the spell? | Pass or fail; ranking only | Ranking only. No "balanced" or "too strong", no redesign advice unless asked (ticket Notes, honest output rules) | ticket, implementer |
| 8 | What follows a "never cast" row? | Report it and stop; offer a replay | Offer a replay with `--row`, `--member`, `--fight`; the row is not a zero lift | implementer |
| 9 | Version bump? | Bump; none | None. Docs only, no engine change. One CHANGELOG line | implementer |
| 10 | What backs the claims? | Reading code; real runs | Claims were checked against real runs of the 0.1.48 binary in the first thread, and the council's disputed ones against the source | implementer |

## Audit

Verdict: APPROVE at round 3. claude 9, gemini 9, gpt 9. No minor problem declined.

### Round 1 (first thread)

claude APPROVE 8, gpt APPROVE 9, gemini no reply and cancelled.

| Minor (claude) | Outcome |
|---|---|
| "`--seed` and `--levels` are refused" overstates it, since the default `--levels 1-20` passes | Fixed before round 2 (`bench/src/main.rs` `run_lift`) |
| "Stat block id contains `caster`" unverified | Rebutted: `spell_panel::is_caster` uses `party::role_rank`, which matches with `contains` |
| New vocabulary terms unverified | Rebutted: all are defined in `CONTEXT.md` |
| Cantrip levels and `data.*` layout unverified | Rebutted: `CANTRIP_LEVELS` drives the row plan; a real run's JSON had `data.rows` and `data.text` |

### Round 2 (new council, auto mode, three seats)

All three seats got the full diff. claude APPROVE 8, gemini APPROVE 8, gpt APPROVE 10. Gemini and GPT each replied in about two minutes.

| Minor | Seat | Outcome |
|---|---|---|
| The casualty change is reported without its interval | gemini | Fixed |
| The report step and its done check omit the house rules batch leaves out | gemini | Fixed |
| "Reads like level N" is worded as every SRD spell reading on one side, not "outside the range" | claude | Rebutted: that is `outside_of` in `bench-core/src/spell_report.rs`; claude dropped it |
| Flags and outputs had no evidence in the round 2 brief | claude | Rebutted against `bench/src/main.rs` and `bench-core/src/spell_lift.rs`; claude dropped it |

### Round 3 (confirming, changed hunks)

claude APPROVE 9, gemini APPROVE 9, gpt APPROVE 9. No problems.

## Tests

`nice -n 19 cargo test`: 654 passed, 0 failed.

## Skipped gates

- Commit gate: auto-committed, per the master's brief.
- CI: not started, per the master's brief. The master runs CI on the merged batch.
- Merge: the master merges.
