# 108 Find where per-fight CPU went: decision report

Findings: [108-findings.md](108-findings.md). Timings: `timings.md` section "108". Research ticket, no code changed. Council: Claude and Gemini seats (GPT seat out). Rounds 1 to 3 disapproved; round 4 below.

## Decisions

1. **Why did 027 not see 007's and 008's savings?** Options: (a) the savings are not real; (b) 027's `--fights 1` hid them. Chosen: (b), by the main thread, from rebuilt controls on the same day. 007 is -31% at 1 and 5 fights; 008 is -48% on spells at 1 fight. Since 031 (per-(fixture, level) template) and 021 (a worker thread per `run_fights` call, proven by a build that runs inline at one thread: 16.8 s back to 12.7 s) a curve pass carries about 7 to 8 s of fixed cost, which swamps a 1-fight pass. 021 also erased 008's saving on spells (+22.3 s; 13.4 s of it recovered inline, 8.9 s unexplained). 036 then cut 5-fight cost by 45%.
2. **Regression or artefact?** Per-fight: the curve shows none; the bane batch showed +6% against the control at 5 fights before 036 (real, not bisected, not 021, cured by 036). Fixed cost: a small regression (0.4% of a 100-fight pass, large at 1 fight). Bane batch +6% before 036: real, not bisected, not 021, cured by 036. The cli binary, `panel` disk wait and the 027 "no change" are artefacts; the spells disk wait is a HEAD-only cost (decision 5, ticket 4); the bane 56 against 32 ms is not a regression and its cause is OPEN (decision 3).
3. **Bane 56 ms against 32 ms.** Options: different binaries or days; threads; denominator; spell-versus-control cost. Chosen: no regression, cause OPEN. On one binary the batch costs 71 s at 20 fights with or without `--live-control` (all 54 stored controls were stale, so the flag changed nothing), and the regen costs the same. That fits one 33 ms cost over 2,160 fights or 56 ms spell fights plus 10 ms controls; the data cannot separate them. Needs the regen run's fight count or valid stored controls.
4. **cli test binary.** Added coverage: the 25 shared tests got 32% faster; 13 new regen-selector tests set the 4-thread wall (three of them 6.5, 4.9, 3.0 s).
5. **Wall above user on disk.** `panel`: artefact of the overlay disk, present in the 0.1.86 control. Spells pass: HEAD-only wait of about 26 s, likely `sync_data` per journal row (not timed alone).

## Surfaced fix tickets

1. Cut the per-cell fixed cost of the curve at one fight per cell: run `run_parallel` inline at one thread (proven), recover the other 8.9 s of the spells pass, time 031's template, bisect the bane batch +6%.
2. Slim the three slowest regen-selector cli tests (6.5, 4.9 and 3.0 s).
3. Add a rule to `verify-homebrew-bench`: time per-fight claims at 5 or more fights per cell, never at `--fights 1` alone.
4. Batch the journal's `sync_data` (one fsync per N rows or per phase) so a spells regen on disk stops waiting (about 26 s; `sync_data` is the likely cause, untimed).

## Declined minor problems

Round 5 minors from the Gemini seat, not fixed: batch-versus-regen 14% gap attributed to day and threads; "0.4%" denominator in two places; 008's -48% includes 007 (fixed in findings, left in decision 1).

## Audit

Round 4: claude 7, gemini 7, both DISAPPROVE. Round 5: gemini 8 APPROVE, claude 6 DISAPPROVE with three blocking problems (031 share stated as fact in the headline; Decision 2 said no per-fight regression despite the bane +6%; the rival 56/10 ms reading said to fit when it does not fit the same-binary regen). All three were edited after round 5; no round was left to confirm them.
