# Merge notes: two audits into one map

Written 2026-12-16 by the merge agent. Inputs: [audit-code-quality.md](audit-code-quality.md) (Q1 to Q16) and [audit-architecture.md](audit-architecture.md) (A1 to A12), both of `main` at 1177f6e. Output: [the map](../map.md) and 81 tickets in `../tickets/`.

Ranking rule: first the payoff for time per build, test run and regen, then the code-quality payoff. That is why phase 1 holds the regen, test and compile fixes, and the structural work follows on the faster loop.

## Ticket count per phase

| Phase | Tickets | Grilling | Build |
|---|---|---|---|
| 1. Fast loop (build, test, regen) | 001 to 027 | 4 | 23 |
| 2. Cheaper fights | 028 to 036 | 2 | 7 |
| 3. Decompose the giant files | 037 to 055 | 0 | 19 |
| 4. Seams | 056 to 066 | 1 | 10 (one optional) |
| 5. Hooks and crates | 067 to 071 | 1 | 4 (two gated by the grilling answer) |
| 6. Tests | 072 to 081 | 0 | 10 |
| Total | 81 | 8 | 73 |

## Quality findings to tickets

| Id | Finding | Tickets |
|---|---|---|
| Q1 | One release stamp invalidates every data set | 001 (policy), 012 (recipe), 013 and 014 (stored fingerprints), 016 (incremental generation), 018 (first regen). Drift probe: 015. Per-feature `RULES` table: 058, optional |
| Q2 | No checkpoint, resume or subset | 009 (journal, atomic write, 4-thread default), 016 and 017 (stale rows only, selectors, dry run), 010 |
| Q3 | Controls re-run for every spell | 008 (once per run), 014 (controls as keyed rows), 020 (stored outcomes, gated by 004) |
| Q4 | Six tests take 78% of the run | 006 (rewrites), 025 (calibration checks move, gated by 003) |
| Q5 | `incremental = false` | 002 (decision), 024 |
| Q6 | Regen outputs are compile inputs | 010 (generators read disk), 022 (tables leave bench-core) |
| Q7 | Batch builds fights through live mode; rule flags | 007 (setup split), 060 (settings struct), 061 (legacy branches, gated by 056) |
| Q8 | Batch accounting parses engine prose | 059, then 075 for the tests |
| Q9 | Eleven effect-tree walkers | 057 |
| Q10 | Rules math duplicated between engine and policy | 062 |
| Q11 | Giant files | engine 037 to 044, tactics 045 to 049, live 050 and 051, batch 052 and 053, main 054, spell and spell_lift 055 |
| Q12 | Feature logic in generic engine paths | 067, 068 |
| Q13 | Hot-loop waste | 030 (logging, per-fight clones, per-job parse), 032 (state clones, summon block), 031 |
| Q14 | CLI baseline path hygiene | 009 (thread default, atomic write), 010 (paths, help text), 013 (typed status report) |
| Q15 | Warnings and dead stubs | 005 (unused dependency, orphan doc, stub comment), 008 (`shape` parameter) |
| Q16 | Hand-edited stamps are unchecked | 005 (interim rule in `AGENTS.md`), 013 to 018 (the cause), 026 (final wording) |
| Q tests: slow | 11 slow tests | 006, 025 |
| Q tests: fragile | 13 stamp-fragile tests | 005 (version literals), 006 (stale-panel refusal), 013 and 014 (rewritten per row), 018 (green), 025 (freshness gates leave `cargo test`) |
| Q tests: drift-exact, panel membership | | 025, 074, 072 |
| Q tests: golden text, internals, disk reads, temp files | | 075; 076 to 078; 023 and 072; 072 |
| Q tests: redundant, shallow | | 073, 079 |
| Q tests: latent | 12 save tests break at 0.2.0 | 061 (gated by 056) |
| Q tests: missing | | 009 (resume), 010 (missing panel), 012 to 014 (fingerprint invariants), 016 and 017 (generator paths), 057 (walker zone behavior), 080 (the rest) |
| Q section 5 | Verification skill input | Fed to `verify-homebrew-bench`, written outside this map. 026 keeps it true |
| Q section 6 | Questions 1 to 5 | 002; 001; 056; 003; 004 |

## Architecture candidates to tickets

| Id | Candidate | Tickets |
|---|---|---|
| A1 | Row-keyed reference data and incremental regen | 001, 012, 013, 014, 016, 017, 018, 019 (panel cells) |
| A2 | Checkpoint and resume | 009 |
| A3 | Share control runs | 008, 014, 020 |
| A4 | Batch setup without live bookkeeping | 007 (small step), 031 (template) |
| A5 | Rules epoch and canary | 001, 012 (epoch), 015 (canary), 025 |
| A6 | One generator interface, one job pool, capped threads | 009 (cap), 017 (selectors, pool), 021 (monster batch threads, gated by 004) |
| A7 | Reference data out of bench-core | 022 (baseline tables), 023 (fixtures, party, effects) |
| A8 | Crate split | Pre-moves 063 to 066. Decision 069. Split 070 and 071 |
| A9 | Policy valuation hot path | 029 (profiler decision), 032, 035, 036 |
| A10 | Early rejection in panel selection | 028 (decision), 034 (panel). The curve part has no build ticket: see Dropped |
| A11 | Split batch.rs by concern | 052, 053 |
| A12 | Fold shallow modules | 063 (spell_baseline, digest), 064 (reaction.rs), 066 (export wrappers) |
| A tests: fragile, golden, heavy | | 005, 006, 013, 014, 018, 025, 061, 074 |
| A tests: redundant CLI, past the interface, shared support | | 073; 076 to 078; 072 |
| A tests: missing (a) to (i) | | (a), (b), (d), (e): 016 and 017. (c): 009. (f): 010. (g): 012. (h): 008. (i): 007 |
| A section 5 | Verification skill input | As Q section 5 |
| A section 6 | Questions 1 to 6 | 1, 2, 3: 001. 4: 028. 5: 029. 6: 004 |

## Dropped, and why

| Item | Why |
|---|---|
| Q4: opt-level 1 for the whole test suite | The quality audit measured it: the run falls to 23 s but each edit build takes 69.7 s (3.4x). Tiering the tests gets the same run time without that cost. A `slowtest` profile comes back only if 003 keeps simulation tests in `cargo test` |
| Q15: delete the `zone_pass_chance` stub | Spell-testing ticket 108 wires that function. 005 only corrects the wrong comment |
| Q11: make every `Stream::from_state` site behave like `on_stream` | The audit itself warns it can shift fight results. 043 removes the copy-paste but keeps each site's behavior. A real unification would be a new ticket with an epoch bump |
| A10: fewer fights per curve cell | Speculative in the audit. It moves numbers and contradicts ADR 0011. 028 asks the user. A build ticket is surfaced only on a yes |
| A8: the crate split itself | Not dropped, gated. 069 asks the user once phase 1's numbers exist. The pre-moves (063 to 066) land either way because they remove cycles |

## Conflicts between the reports

| # | Conflict | Resolution |
|---|---|---|
| C1 | What invalidates rows when rules change. Q1: a per-feature `RULES` table, with the features a row uses read from its effect trees. A5: one `RULES_EPOCH` | The user decides in 001. The plan assumes one epoch in phase 1, because it has no dependency on the walker (Q9) and there is less to get wrong. 058 adds the per-feature table later if chosen |
| C2 | Curve row size. Q1: one row per fixture, all 20 levels. A1: one row per cell (fixture x party level) | Cell (A1). Seeds are already per cell (`batch.rs:763`, M15), and a party-caster spell change then re-runs only the levels where the caster knows the spell. Cost: 6,820 small fingerprints |
| C3 | Journal place. Q2: `target/baseline-journal/<table>.jsonl`. A2: next to the output | Next to the output (`<out>.journal.jsonl`, git-ignored). Two runs with different `--out` can never share a journal, and it works outside a cargo checkout |
| C4 | Resume. Q2: an explicit `--resume` flag. A2: automatic | Automatic. Journal rows are keyed by fingerprint, so a stale one is ignored. `--discard-journal` starts clean |
| C5 | Flag names. Q2: `--only`, `--levels`, `--all`. A6: `--fixture`, `--spell`, `--level`, `--stale-only`, `--full` | A6's typed selectors and `--full`. Q2's `--dry-run` is kept. Stale-only is the default, so it needs no flag |
| C6 | Canary flags. Q1: `verify --rows N`. A5: `verify --sample N [--seed S]` | A5's. `--rows` then names specific rows |
| C7 | What leaves bench-core. Q6: the baseline tables only. A7: all four data sets behind a `ReferenceData` interface | Both, in two steps. 022 moves the tables (the cheapest step, and it ends the regen-then-rebuild loop). 023 does the rest, so an effects edit stops recompiling 40k lines |
| C8 | Test data. Q: one helper over `embedded::*`. A7: tests read through the disk adapter | One helper over the disk adapter (023, 072). Q's real goal, one helper instead of eight, is kept |
| C9 | Drift checks. Q: they leave `cargo test`. A5: run the canary in tests at a small N | The user decides in 003. Recommended: they leave, and one cheap curve-cell canary stays |
| C10 | batch.rs shape. Q11: six files. A11: three modules | A11's three interfaces are the target, and Q11's files and order are the path (052, 053) |
| C11 | Stored control outcomes. Q3: store per-fight bits so `--test-spell` runs only the spell half. A3: optional | Sharing inside one run lands regardless (008). Stored outcomes are the user's call (004, then 020) |
| C12 | The words "rules epoch". Q7 uses `rules_epoch` for old-save compatibility. A5 uses it for reference data | Reference data keeps the name (ADR 0033). The save-side idea gets its own name in 056 |
| C13 | Full-regen estimate inside the architecture audit. Its summary says 95 to 110 CPU-min after A3, A4 and A10. Its own table sums lower | This plan uses the table. See the time table below |
| C14 | Spell-table fight count. Q: 543,600 (all 453 rows). A: 468,000 (the 390 rows that fight) | A's. It comes from the committed file |
| C15 | Debug against release. Q: 9.1 to 9.5x, measured on the same workloads. A: about 5x, estimated | Q's |
| C16 | Does phase 1 need the walker (Q9)? Q1 says its features-used list depends on Q9. A1 needs only the spell closure | Phase 1 does not wait for it. The closure uses today's `casts_in`. 057 types it later |
| C17 | Where encounter setup goes. Q7: `encounter::build`. A4: "the rules module" | The same thing. 007 names it `encounter::build` |

## One expectation to check with the user

The brief says "a spell change never re-runs monster curve rows". That holds for a spell no curve fight casts: 58 of the 116 entries today, and every newly added spell. It does not hold for the 52 spells the standard party casts or the spells 23 fixtures cast. If one of those entries changes, the curve cells that cast it no longer reproduce. 001 asks the user to pick: re-run those cells (recommended), or let the curve ignore spell edits and accept that the canary will name them.

## Time per phase

All times are for this 16-core machine under `nice -n 19`, 6 build jobs, 4 test threads and `--threads 4`. "Est." marks an estimate. CPU-min is minutes of one core.

| Measure | Today | After phase 1 | After phase 2 | Source |
|---|---|---|---|---|
| Release build after an engine edit | 32.7 s | about 4 s with the `fast` profile, if 002 says yes. Otherwise 32.7 s | same | Q section 2 (measured 3.8 s, best case) |
| Test build after an engine edit | 20.6 s | 5.6 s, if 002 says yes | same | Q section 2, measured |
| `cargo test` run, binaries built | 178 s | about 15 s (est.) | same | Q section 4 |
| Edit to green | 199 s | about 21 s (est.) | same | Q section 2 |
| Rebuild forced by a regen write | about 33 s release plus 21 s test | about 8 s of CLI (est.) | same | Q6 |
| Version bump or stamp-only change | Full regen, or a hand edit | 0 fights | 0 | A1, Q1 |
| One spell changed that no curve fight casts | Full regen: about 184 CPU-min | 10 to 20 CPU-seconds (est.) | lower | A section 2 |
| One fixture changed | Full regen | about 1 CPU-min (est.), once 019 lands | lower | A section 2 |
| Explicit full rebuild | about 184 CPU-min, about 46 min wall (est.) | about 105 to 115 CPU-min, about 26 to 29 min wall (est.) | about 50 to 90 CPU-min, about 13 to 23 min wall (est., low confidence) | See the arithmetic below |
| A run killed at 98% | Loses everything | Loses the rows in flight | same | A2, Q2 |

Arithmetic for the full rebuild, from the architecture audit's section 2:
- Today: curve 30, panel 43, spells 111. Total 184 CPU-min.
- After 008 (controls once): spells 111 to about 58.
- After 007 (setup without bookkeeping): curve minus 8 to 15, panel minus about 7. The audit's spells saving of 4 to 7 was computed before 008, so it is halved here to 2 to 4.
- Phase 1 total: curve 15 to 22, panel 36, spells 54 to 56. About 105 to 115 CPU-min.
- Phase 2: panel early rejection takes the panel to 10 to 15 (if 028 says yes). The policy hot path is "plausibly 1.5 to 2x on long fights" and unknown until profiled. The template and the clone fixes are not quantified. Hence the wide range.

Phases 3 to 6 change no regen time. The crate split (070, 071) may shorten rebuilds after a policy edit. Neither audit measured that, so 069 decides with phase 1's numbers. 027 and 081 replace these estimates with measurements in `timings.md`.

## Added by the merge agent

These are in neither report. Each is marked in its ticket.
- 011: the generators refuse a debug build, and one wrapper script starts every regen (from the brief).
- 018: a low-fight differential run between the binary that generated `spell-lift.json` and the current one, to find which spell rows really moved. It lets the first regen be incremental without trusting a hand list.
- 019: the panel's measured cells must be stored for A1's "one fixture re-runs 9 panel cells" to work. Today only the 54 chosen members are stored.
- 024: an experiment that optimizes dependencies only in dev and test builds. Keep it only if measured faster.
- 026: a heavy-job lock shared across worktrees. The verification skill's lock is per checkout.
- 033: measure an LTO regen profile. The quality audit lists it as not measured.
