# 069 Split bench-core into crates?: decision report

Answer: no. Auto mode: the main thread wrote the questions and recommendations, one `sonnet` grilling subagent answered them. No code changed.

## Evidence gathered

- Build timings in a scratch copy at HEAD (`timings.md` section 069, `069-raw-timings.log`).
- An import survey of `bench-core/src` against the proposed crates: `crate::<module>` references grouped by crate, test files counted apart. Lines outside test files (inline test modules are counted in): rules 12.2k, policy 3.9k, sim 8.5k, live 2.8k, shared 0.7k. The survey counted `rules_vintage` under live; it only uses `effect` and `encounter`, so it belongs to rules. Script: `069-imports.py`, run from the repo root.
- Commits since 2026-12-01, `git log --no-merges --since=2026-12-01 --oneline -- <paths> | wc -l`: 168 for the rules files (`engine`, `effect`, `encounter`, `spell`, `stat_block`, `rng`, `summon`, `rules`, `party`, `log`, `choice`, `rules_vintage`, with their folders), 127 for `tactics` (with its folder) and `pre_cast.rs`. A commit that touches both counts in both.

## Decisions

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Is compile time a reason to split? | yes, body edits cost 22 to 39 s on the test build; no, a profile line gets most of it | No | main thread, grilling subagent agreed |
| 2 | Is structure alone worth two large tickets? | yes, the compiler enforces direction; no, the query interface and pre-moves hold the seams | No | both |
| 3 | How is the import direction kept? | nothing; a small ticket with a scan test; a rule in AGENTS.md | Small ticket. The subagent added: list allowed edges explicitly, and name the `pre_cast.rs` to `engine::pre_cast` edge | both |
| 4 | What about the LTO finding? | ignore; surface a ticket; do it here | Surface it, dev and test only. The subagent added: re-measure the clean build and the full test run | both |
| 5 | What closes? | 070 and 071 out of scope; 058 and 081 unchanged | As stated. The main thread added the surfaced tickets to 081's blockers | both |
| 6 | What reopens it? | nothing; named triggers | Two triggers. The subagent tied the 20 s one to the same edit, after the LTO ticket closes | both |
| 7 | An ADR? | yes; no | No. A "no" is easy to reverse | both |

The subagent also asked whether any open ticket budgets time on phase 1's 4 s and 9 s. A grep of the open tickets in both maps for edit-build wording found none. The close-out ticket repeats 027's commands, so the resolution asks it to time a body edit too. `AGENTS.md` quotes 11 s, and the LTO ticket corrects it.

The subagent suggested proving `bench baseline verify` under the dev profile. Not carried over: debug-built regens refuse above 5 fights, and the project's tests already compare outcomes on that build.

## Limits of the evidence

- No split was built. Its saving is reasoned from line counts and the dependency order.
- `lto = "off"` was not run against the full `cargo test`, only the lib tests. Their warm run used 7% more user CPU with it (one run each, at different load).
- The clean test build comparison (118 s against 84.6 s) ran at different load (6.0 against 4.4).

## Audit

APPROVE in round 2, two seats (GPT skipped: Copilot credits 17, needs over 20).

| Round | claude | gemini |
|---|---|---|
| 1 | APPROVE 8 | APPROVE 8 |
| 2 | APPROVE 8 | APPROVE 9 |

Fixed after round 1: the commit counts got a command and a fairer scope, the LTO claim says what was not timed, the lib run's user CPU is shown, and the "On yes" box is unticked.

Declined in round 2 (2 minor, claude seat):
- The unticked "On yes" box reads as open. It says "Does not apply" beside it.
- "Cheaper compile lever" in the out of scope line is still too firm. The line says "looks like" and names the ticket that confirms it.
