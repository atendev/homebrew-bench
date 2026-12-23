# 108 Where per-fight CPU went: findings

Method: release `bench` binaries built from `git archive` copies (own target dir, sources touched so cargo rebuilds; a first set was stale copies and was discarded), run one at a time under the heavy-job flock, `nice -n 19`, `--threads 1`, output on tmpfs unless noted. Raw numbers: `timings.md` section "108". No code changed. Machine: 16 cores, idle (load 1 to 3 from other tenants). All binaries are valid builds of the named commit; `md5sum` was checked to catch reused binaries.

Commands: curve = `bench baseline generate --out <scratch> --fights N --threads 1` (6,820 fights per pass at N=1).

## Headline

Per-fight CPU did fall, as 007 and 036 claimed; 008's saving is fewer fights (duplicate control runs removed), not cheaper fights, and it shows on `--spells`. 027 could not see it because it measured with `--fights 1`, and from 031 (template per party level, merge 758a5ec3) a curve pass carries about 7 to 8 s of fixed cost, about 4 s of it from 021's worker thread per `run_fights` call (proven) and the rest probably from the per-(fixture, level) template (OPEN: read from code, not timed), paid per cell, not per fight. On spells, 021 also cancelled 008's saving. At one fight per cell that fixed cost cancels 007's saving. At five fights the saving shows and the fixed cost is small.

| Binary (curve, tmpfs, user s) | 1 fight | 5 fights | Note |
|---|---|---|---|
| 8f2df56 (0.1.86, control) | 18.2 | 90.0 | |
| fac3f614 (007 + 008 + 013) | 12.5 | 61.9 | 007 saves 31% at 1 fight and 31% at 5 |
| e78d82d9 (batch 10, before 021) | 13.0 | 63.0 | |
| 3aa174d9 (021: batch honors `--threads`) | 16.8 | 65.0 | +3.8 s at 1 fight, +2 s at 5 |
| 08b11df1 (batch 11) | 16.3 | 65.8 | |
| 758a5ec3 (031 template, 019) | 19.1 | 63.1 | +2.8 s at 1 fight, -2.7 s at 5 |
| d748dd42 (pre-036 head) | 19.2 to 19.4 | 66.0 | |
| be49439d (HEAD, 036) | 12.3 to 12.9 | 36.0 | 036: -45% at 5 fights |

Slope and intercept from the two points (user s per fights-per-cell unit, fixed s): control 17.95 / 0.2; fac3f614 12.3 / 0.2; 758a5ec3 11.0 / 8.0; d748dd42 11.6 / 7.8; HEAD 5.8 / 7.1. So per-fight cost fell 18.0 to 12.3 (007), 12.3 to 11.0 (031), 11.6 to 5.8 (036), and a fixed cost of 7 to 8 s appeared with 031.

## The four observations

1. **007 and 008 claimed 32% and 40%; 027 saw 0 to 12%.**
   - 007 is real: 18.2 to 12.5 s at 1 fight, 90.0 to 61.9 s at 5 (same machine, same day, controls built from 8f2df56). 008 removes fights, not per-fight cost (it removes the duplicate control runs of a spell regen); the 40% in its report is work saved, and it shows on `--spells` (see the spells bullet below).
   - Between fac3f614 and 027's HEAD the curve at 1 fight went 12.5 to 19.4 s. Bisecting merges: 021 (3aa174d9) +3.8 s, 031 (758a5ec3) +2.8 s, the rest flat. At 5 fights the same range moves 61.9 to 66.0 (+7%), so almost all of it is fixed cost.
   - Likely cause of the 031 step (read from the code, not timed; fix ticket 1 times it): `batch::templates` builds one `Template` per (fixture, level), 6,820 per curve pass, and `Template::start` then clones it per fight. At 1 fight per cell that is a prepare plus a clone for every fight, where the old code did one build. 031's own check ran at `--fights 1 --threads 4` under load 5 to 9 and called it "no change". Cause of the 021 step (proven in audit round 1): `play` now goes through `run_parallel`, which starts a worker thread with a 256 MiB stack on every `run_fights` call, even at `--threads 1` (341 calls per curve pass; `vcsw` jumps from 2 to about 380, one per thread join). The spawn itself is cheap (a Rust micro-benchmark: 341 spawns with that stack take 22 ms), so the cost is running the fights on a fresh thread, about 11 ms per call; the exact mechanism (stack pages, allocator arena) was not isolated. Proof: a copy of 47ff54f3 (the 021 merge, source identical to 3aa174d9) whose `run_parallel` runs the items inline when `threads <= 1`, and nothing else, gives curve 1 fight, 1 thread, tmpfs: 12.73 and 12.56 s user, against 16.80, 16.95 and 16.32 s for 47ff54f3 itself and 12.88, 13.03 s for e78d82d9 (the commit before 021). The whole +3.8 s is gone. (The earlier 47ff54f3 binary was a stale copy of e78d82d9, same md5; it is rebuilt and the md5 now matches 3aa174d9.)
   - 031's step is separate: at 5 fights it is -2.7 s, so the 7 to 8 s intercept is a fit over both, about 4 s of it from 021 and the rest from 031.
   - Bane batch (027's +7%), same day, `batch --test-spell bane --fights 5 --threads 1`, user s: 8f2df56 control 17.99; fac3f614 (007) 17.23; e78d82d9 17.67; 47ff54f3 (021) 17.67; the same source run inline 17.25; d748dd42 (pre-036) 19.01, 18.83. So 007 saves only 4% on the bane batch, and the +6% (027: +7%) against the control is not from 021 (equal to e78d82d9); it arrives between 47ff54f3 and d748dd42 and was not bisected further (031's per-cell template is the likely step; fix ticket 1 re-times it). 036 then cut this batch to 3.2 s.
   - Spells (027's 0%), `generate --spells --fights 1 --threads 1`, tmpfs, each binary with its own era's panel (`--panel` from that commit), user s: 8f2df56 control 64.96; 49840b2b (008) 33.68, fac3f614 33.70; e78d82d9 35.04; 47ff54f3 (021) 57.35; 021 run inline 43.91; 3aa174d9 58.22; 08b11df1 58.71; 758a5ec3 60.06; d748dd42 (HEAD in 027) 61.20; be49439d (HEAD, 036) 27.26. So 008's saving is real at 1 fight (-48% here, which includes 007's saving, against 008's own measured -40%, 71.7 to 43.3 s), and 021 erased most of it: +22.3 s, with one worker thread started per spell job (a large rise in voluntary context switches was seen, but the counts were not recorded in timings.md and the raw log is gone, so no figure is given). Running inline at one thread recovers 13.4 s of the 22.3; the other 8.9 s is not explained (not bisected). 027's "spells 0%" is 008's saving cancelled by 021, not a missing saving. 036 then took spells to 27 s (-58% against the control).
   - **Verdict: not a per-fight regression. A fixed-cost regression of 7 to 8 s per curve pass (about 1.1 ms per cell; about 4 s from 021's per-call worker thread, the rest appearing with 031, probably its per-cell template, OPEN: not timed), plus a measurement artefact: `--fights 1` is dominated by that fixed cost.** The 100-fight regen pays it once (about 0.4% of the pre-007 control's 1,800 CPU-s, about 1.2% of HEAD's about 580).
2. **Bane regen 56 ms per fight against the audit's 32 ms.** The 56 is the regen's 304.7 s over 5,400 spell fights (4 threads, another day); the 32 is the audit's batch CPU of 346 s over 10,800 fights, spell plus control. What was measured (d748dd42, pre-036, scratch release build, 1 thread, `batch --test-spell bane --fights 20`, the Handoff's check): without `--live-control` 71.25 s wall, 71.00 s user; with it 71.11 s, 70.84 s. They are the same because the stored-control path never engaged: a 5-fight rerun's stderr (the 20-fight stderr was not kept; same data, same binary) says `54 of 54 control runs ran live: an input of the stored row changed`, every stored row being stale in this tree. So this batch is 54 x 20 = 1,080 spell fights plus live controls, and the check could not separate spell cost from control cost. Also measured: `generate --spells --spell bane` costs the same CPU as the batch at the same `--fights` (5 fights: 19.17 and 19.61 against 18.83 and 19.01; 20 fights: 71.63 against 71.15), and threads are not the cause (`--fights 5`: 18.8 s at 1 thread, 19.5 to 19.9 s at 4, +5%). Scaled to 100 fights the 20-fight batch is about 355 s, the audit's 346 s, not the regen's 304.7 s (the regen is 14% lower; threads do not explain it, since 4 threads add about 5% CPU, the wrong direction; it was another day and another binary, and same-binary runs differ by under 1%; the gap's cause is OPEN). **Reading, not proven:** the 32 and 56 ms are one CPU figure over two denominators, 33 ms over 2,160 fights (spell plus control) against 66 ms over 1,080 (spell only). The rival reading is that bane spell fights cost about 56 ms and control fights about 10 ms. It fits the 346 s batch and the 304.7 s regen if that regen ran spell fights only, but it does not fit the same-binary result that the 20-fight regen (71.6 s) costs as much as the batch (71.2 s), since 1,080 spell fights at 56 ms are about 60 s; which implies the regen ran controls too (its stderr for that run was not kept). So the same-binary data favour the denominator reading, the 304.7 s run's own counts are unread, and the two cannot be settled without them or a batch with valid stored controls. **OPEN: the split of spell and control cost, and the regen's own fight count.** What is settled: no regression (same-binary batch and regen agree), threads and the stored-control flag are not the cause, and pre-036 bane costs about 355 s per 100-fight batch whichever way it splits. The earlier 7.6 ms per control fight estimate stays withdrawn.
3. **cli test binary 3.19 to 6.26 s.** See the section below.
4. **Wall time above user time on disk.** `panel --fights 1 --threads 1`: HEAD 65.5 s wall, 16.9 s user on the overlay disk, against 9.1 s wall, 9.0 s user on tmpfs (`oublock` 6,634, 5,681 blocking context switches). The 0.1.86 control, which has no journal, does the same: 90.1 s wall, 41.7 s user on disk against 26.4 s on tmpfs, and the same 5,681 context switches. So the wait is some per-cell file I/O on this overlay filesystem (the exact write is not pinned down), present before the journal, and user CPU is also inflated on disk for both binaries (HEAD 16.9 against 9.0, control 41.7 against 26.3), so disk CPU figures cannot be compared with tmpfs ones. **For `panel`: measurement artefact of the medium; not a HEAD regression.** `generate --spells` is different (027: 95.5 s wall, 65.2 s user on disk against 69.3 s wall on tmpfs; the control 67.2 s against 65.6 s). There HEAD's disk pass takes 95.5 s wall against 69.3 s wall on tmpfs, 26.2 s more, with user CPU the same (65.2 and 63.4 s); the control's disk pass is 67.2 s wall for 65.6 s user, 1.6 s of wait. The cause is OPEN: one disk run per binary, no tmpfs control at HEAD beyond 027's. Likely, not timed in isolation: `Journal::record` calls `sync_data` once per finished row (`journal.rs:114`), and the control has no journal. That wait is a HEAD cost on disk and not paid on tmpfs. For `panel` HEAD's disk wall is lower than the control's (65.5 against 90.1), the opposite of a regression. The journal `sync_data` per row (`journal.rs:114`) adds waits on any disk with slow fsync and is the thing to watch if disk regens are timed.

## Observation 3: the cli test binary (3.19 s to 6.5 s; the ticket's 6.26 s was an earlier run, this rebuilt pair gives 6.53 s)

`cargo test -p bench --test cli -- -Z unstable-options --report-time`, 4 test threads, built from `git archive` copies of 8f2df56 and be49439d (HEAD).

| | Control 0.1.86 | HEAD |
|---|---|---|
| Binary wall | 3.19 s (42 tests) | 6.53 s (38 tests) |
| Sum of test times | 11.3 s | 21.9 s |
| The 25 tests in both | 3.47 s | 2.36 s (-32%) |
| Tests only here | 17, 7.8 s (removed or moved: tickets 096, 025, 022) | 13, 19.5 s (regen selectors, status, check) |

The common tests got faster. The binary is slower because 13 new tests exercise the incremental regen paths (tickets 016, 017, 019 and related), and with four test threads the wall is set by the slowest of them: `a_level_selector_reruns_only_that_panel_level` 6.5 s, `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row` 4.9 s, `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing` 3.0 s. **Not a regression of existing tests; added coverage, with three tests that set the binary's wall.** (One control test, `baseline_check_with_spells_compares_the_embedded_spell_table`, failed in the scratch copy because it reads the checkout's data; ignored, it does not change the counts above.)

## Regression or artefact

| Item | Class |
|---|---|
| 007 saving (-31%) | real, holds at 1 and 5 fights |
| 036 saving (-45% at 5 fights; bane batch 18.8 to 3.2 s) | real |
| 027 "no change" | artefact of `--fights 1`, which carries a fixed cost that appeared with 031 (and 021) |
| 027 "spells 0%" | 008's -48% was real; 021's per-spell-job thread (+22.3 s) cancelled it; 036 later gave -58% |
| Spells disk wall above user (+26 s wall disk against tmpfs at HEAD, control +1.6 s) | HEAD-only wait on disk; likely the `sync_data` per journal row (not timed alone) |
| Fixed cost, about 7 to 8 s per curve pass: 021 about 4 s (per-call worker thread, proven), 031 the rest (per-cell template: OPEN, read from code, not timed; its 1-fight +2.8 s reverses to -2.7 s at 5 fights) | regression (021 part proven; 031 part OPEN), small at production size (0.4% of a 100-fight pass), large at 1 fight |
| Bane batch +6% against control (pre-036) | regression between 021 and d748dd42, not bisected (not 021); cured by 036 |
| Bane 56 against 32 ms | not a regression (batch and regen agree on one binary); the cause, denominator or spell-versus-control cost, is OPEN |
| cli binary 3.19 to 6.5 s | added tests, not a slowdown |
| Wall above user on disk, `panel` | artefact of the medium, also in the 0.1.86 control (the spells pass is the separate row above) |

## Fix tickets

- Cut the per-cell fixed cost of the curve at one fight per cell: make `run_parallel` run inline when `threads` is 1 (proven to remove 021's +3.8 s), also recover the other 8.9 s of the spells pass, measure `Template::prepare` and `start` for 031's share, and bisect the bane batch +6% (type: fix, blocked by none).
- Batch the journal's `sync_data` (one fsync per N rows or per phase) so a spells regen on disk stops waiting (about 26 s on disk at HEAD; `sync_data` is the likely cause, untimed) (type: fix, blocked by none).
- Slim the three slowest regen-selector cli tests (6.5, 4.9, 3.0 s) so the cli binary stops being the longest test binary (type: fix, blocked by none).
- Add a rule to `verify-homebrew-bench`: time per-fight claims at 5 fights or more per cell, never at `--fights 1` alone (type: fix, blocked by none).
