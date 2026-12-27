# 108 Find where per-fight CPU went: decision report

Findings: [108-findings.md](108-findings.md). Timings: `timings.md` section "108". Research ticket, no code changed. Council: Claude and Gemini seats (GPT seat out). Attempt 1: rounds 1 to 5 disapproved (last: claude 6, gemini 8 APPROVE). Attempt 2 audit in the Audit section below.

## Decisions

1. **Why did 027 not see 007's and 008's savings?** Options: (a) the savings are not real; (b) 027's `--fights 1` hid them. Chosen: (b), by the main thread, from rebuilt controls on the same day. 007 is -31% at 1 and 5 fights; 008 is -48% on spells at 1 fight (007 and 008 together). Since 031 (probably its per-(fixture, level) template; OPEN, not timed) and 021 (a worker thread per `run_fights` call, proven by a build that runs inline at one thread: 16.8 s back to 12.7 s) a curve pass carries about 7 to 8 s of fixed cost, which swamps a 1-fight pass. At `--fights 1` 021 also erased 008's saving on spells (+22.3 s, fixed or per-fight OPEN; 13.4 s of it recovered inline, 8.9 s unexplained). 036 then cut 5-fight cost by 45%.
2. **Regression or artefact?** Per-fight: the curve shows none. The bane batch showed +6% against the control at 5 fights before 036 (real, not bisected, not 021, per-fight or fixed not separated, cured by 036). Fixed cost: a small regression (at a 100-fight pass, the default, 0.4% of the pre-007 control's 1,800 CPU-s or about 1.2% of HEAD's about 580; large at 1 fight). The cli binary, `panel` disk wait and the 027 "no change" are artefacts; the spells disk wait is a cost on disk at 027's HEAD 2b229946, pre-036 (decision 5, ticket 2); the bane 56 against 32 ms is OPEN (regression status and cause) (decision 3).
3. **Bane 56 ms against 32 ms.** Options: different binaries or days; threads; denominator; spell-versus-control cost. Chosen: OPEN. On one binary the batch and regen agree; whether the 304.7 s run hides a regression is unexplained. On one binary the batch costs 71 s at 20 fights with or without `--live-control` (all 54 stored controls were stale, so the flag changed nothing), and the regen costs the same. That implies the regen ran live controls too; then one 33 ms cost over 2,160 fights and 56 ms spell fights plus 10 ms controls both give about 71 s, so the data cannot separate them. Needs the regen run's fight count or valid stored controls.
4. **cli test binary.** Added coverage: the 25 shared tests got 32% faster; 13 new regen-selector tests set the 4-thread wall (three of them 6.5, 4.9, 3.0 s).
5. **Wall above user on disk.** `panel`: artefact of the overlay disk, present in the 0.1.86 control. Spells pass: wait of about 26 s at 027's HEAD 2b229946 (pre-036, not re-run at be49439d), likely `sync_data` per journal row (not timed alone).

## Surfaced fix tickets

1. Cut the per-cell fixed cost of the curve at one fight per cell: run `run_parallel` inline at one thread (proven), recover the other 8.9 s of the spells pass, time 031's template, optionally bisect the cured bane batch +6%. The inline fix is proven at one thread only; time the 4-thread case first.
2. Batch the journal's `sync_data` (one fsync per N rows or per phase) so a spells regen on disk stops waiting (about 26 s; `sync_data` is the likely cause, untimed).
3. Slim the three slowest regen-selector cli tests (6.5, 4.9 and 3.0 s).
4. Add a rule to `verify-homebrew-bench`: time per-fight claims at 5 or more fights per cell, never at `--fights 1` alone.

## Declined minor problems

- Claude seat, round 4: Observation 3 calls the cli binary "added coverage" over a wall that doubled, and the 17 dropped tests are attributed without a check. Declined: the 25-test row compares the same tests by name in both binaries, and the wall rise is traced to three measured new tests. How the 17 dropped tests are attributed does not change the cause.
- Claude seat, round 5: "1.2% of HEAD's 580" sits at the low end of 7 to 8 s over 580 (1.2 to 1.4%). Declined: the figure is given as "about", and a change after the last round would leave the approval stale.

## Audit

Attempt 2, two seats (Claude, Gemini; GPT seat out), council-audit gate (the repo defines no ticket loop of its own).

| Round | Claude | Gemini | Main fixes |
|---|---|---|---|
| 1 to 3 | DISAPPROVE (round 3: 7) | DISAPPROVE (round 3: 7) | Observation 2 rewritten from the `--live-control` check; bane 56 against 32 ms classed OPEN; spells disk wait dated to 027's HEAD; source reports named |
| 4 | 7, DISAPPROVE (1 blocking, 6 minor) | 8, APPROVE (3 minor) | 021's spells cost qualified to `--fights 1` with its fixed or per-fight split OPEN; bane +6% split OPEN; 100 fights sourced to `DEFAULT_FIGHTS`; d748dd42 relabelled; ticket cross-reference fixed; inline fix scoped to one thread; bisect made optional |
| 5 | 8, APPROVE (1 minor, declined) | 9, APPROVE | none |

Verdict: APPROVE in round 5, claude 8, gemini 9, 2 minor problems declined.
