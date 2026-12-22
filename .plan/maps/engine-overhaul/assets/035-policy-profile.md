# Ticket 035: policy profile (timing probes)

Base: 3d316f04 (0.1.88), release build, machine idle (load 1.3 to 4 at the start of each run), `nice -n 19` under the heavy-job lock.

## Profiler status

`samply 0.13.1` is installed (ticket 029) but `samply record` refuses to run: `/proc/sys/kernel/perf_event_paranoid` is 2 and samply needs 1 or lower. Changing the kernel setting needs sudo and is out of this ticket's scope, so ticket 029's fallback applies: **timing probes stand in for the profile**. No `perf`, `valgrind` or `gdb` exist on this machine.

## Method

A temporary patch (`035-probe.patch` plus the new module `035-probe.rs`, reverted before any commit) adds:
- exact call counters on `rider_value`, `action_value`, `dice_mean` and `parse_dice`;
- `Instant`-based self and inclusive timers on `ranked_opponents_keeping`, `bearer_value`, `rounds_left`, `threat`, `damage_threat`;
- a 20M-call microbenchmark of `dice_mean` (alternating `"2d6"` and `"1d8"`, hot cache).

A first probe run guarded every function and was discarded: `Instant::now` is a real syscall in this container (sys time 86 s of a 103 s run), so the timers on `rider_value` (15M calls) and `action_value` (3.9M calls) distorted everything. Those two keep a counter only in the run reported here. The microbenchmark runs once at exit, so its 20M calls show up in the `dice_mean` counter and are subtracted below.

## Results

Bane, 3 fights, 1 thread (`bench batch --test-spell bane --threads 1 --fights 3`). Unprobed wall 11.78 s (before binary); probed wall 16.1 s (timers add about 4 s).

| Function | Calls | Self ms (probed) | Incl ms (probed) |
|---|---|---|---|
| `threat` (includes the unguarded `rider_value`, `action_value`, `dice_mean` it calls) | 694,039 | 9,739 | 18,834 (recursive double count) |
| `ranked_opponents_keeping` | 132,529 | 1,420 | 15,402 |
| `bearer_value` | 120,501 | 1,234 | 12,490 |
| `damage_threat` | 97,087 | 1,687 | 2,280 |
| `rounds_left` | 26,460 | 309 | 2,589 |
| `rider_value` (count only) | 15,073,417 | | |
| `action_value` (count only) | 3,867,265 | | |
| `dice_mean` (count only; probe total 51.04M minus the 20M microbench) | 31,041,870 | | |
| `parse_dice` (same) | 31,357,878 | | |

Curve pass (`bench baseline generate --fights 1 --threads 1`, 6,820 fights). Unprobed wall 23.3 s, user 19.1 s; probed wall 30.0 s.

| Function | Calls | Self ms (probed) | Incl ms (probed) |
|---|---|---|---|
| `threat` | 1,085,952 | 10,197 | 12,578 |
| `ranked_opponents_keeping` | 321,198 | 2,001 | 7,642 |
| `bearer_value` | 399,296 | 1,237 | 3,370 |
| `damage_threat` | 39,291 | 566 | 1,013 |
| `rounds_left` | 10,014 | 123 | 1,137 |
| `rider_value` (count only) | 15,419,080 | | |
| `action_value` (count only) | 7,345,714 | | |
| `dice_mean` (count only; 57.92M minus the 20M microbench) | 37,915,124 | | |
| `parse_dice` (same) | 38,737,774 | | |

## Dice parsing cost

Microbenchmark (two literals, `"2d6"` and `"1d8"`; real expressions are the same `NdM` form, so the same parse path; `parse_dice` calls run 1% above `dice_mean` calls): 12.5 ns per `dice_mean` call (12.47 to 13.07 over three runs).

- Bane 3 fights: 31.04M calls x 12.5 ns = 0.39 s of 11.78 s unprobed wall, **3.3%**.
- Curve: 37.92M calls x 12.5 ns = 0.47 s of 19.1 s user CPU, **2.5%** (2.0% of the 23.3 s wall).

The microbenchmark ran inside the probed binary, so its per-call figure includes the probe's relaxed atomic counter increment (a few ns): 12.5 ns overstates the real cost, which pushes the hot-cache figure up by a few percent of itself. A cold cache in the real loop could cost more; a 3x cost would give 7.5 to 10%, an assumption, not a measurement. Either way the answer to "is it hot" is no: the ticket-036 target (the 15M `rider_value` calls) dwarfs it.

## Reading

- The time is in `threat`'s subtree: `threat` self time is about 60% of the probed bane run (9.7 s of 16.1 s; the timers add about 4 s, a 34% overhead spread unevenly, so read the shares as rough), and that self time holds the 15M `rider_value` and 3.9M `action_value` calls (bane) and the dice reads beneath them. Per `bearer_value` call, bane makes about 125 `rider_value` calls. This matches the audit's "bearer_value and rider_value 66 to 76% of sampled time".
- Dice parsing is **not hot**: 2.5 to 3.3% of a run. A parsed-dice type would touch every `Damage`, `Heal` and spell-entry construction site and its serde path for a gain below the 5% the ticket-036 cache would dwarf. No change is made.
- The string-id half of the ticket stays **open**: it needs a sampler. String-id compares could not be measured without a sampler (no per-compare probe was tried); no code change is made on a guess.
- The lever the counts point at is the one ticket 036 already holds: stop recomputing `threat` and `rider_value` for the same combatant and state.
