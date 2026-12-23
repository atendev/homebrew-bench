# 115 decision report

Audit: APPROVE at round 3 of 5. Two seats (GPT out of credits): claude 8, gemini 9.

## Results

- Curve at 1 fight, 4 threads: 3.3 to 2.3 s wall, 11.7 to 8.1 s user. At 5 fights: 9.7 to 8.1 s wall.
- Spells at 1 fight: 9.4 to 7.2 s wall; at 5 fights: 21.4 to 15.0 s. Panel: no change.
- Curve, panel and spells tables identical byte for byte. No regen, no rules epoch bump. 1,276 tests pass, baseline status 0 stale.
- Full numbers: `timings.md`, section 115.

## Decisions (all by the implementer unless noted)

1. **Where to run inline.** Options: always inline at one thread; inline only when the caller is already a `run_parallel` worker. Chose the second: a top-level caller may have a 2 or 8 MiB stack, and fights need the 256 MiB one.
2. **4-thread case.** Inline is cheaper there too (the nested calls are one-thread whatever `--threads` is), so it is on at every setting.
3. **031's template.** Options: skip the clone at one fight per cell; leave it. Left it: the clone is 0.18 s, about 2% of a curve pass. `prepare` and initiative ran per fight before 031 too.
4. **Spells 8.9 s.** Options: record as open; rebuild the two 021-era commits. Rebuilt them after the gemini seat showed the HEAD-only test could not settle it. Inline 021 matches its parent (45.0 to 46.0 against 45.2 to 45.8 s user), so ticket 108's gap does not reproduce. Why its 35.04 s reading was low is not known.
5. **Bane batch +6%.** Not bisected; the ticket makes it optional.

## Audit rounds

- Round 1: claude 7, gemini 7. 4-thread answer and 8.9 s outcome were not stated; the spells saving and the bane timing looked odd. Added both statements, 20-fight runs, and what the bane run includes.
- Round 2: claude 6, gemini 8. Verification results were missing from `timings.md`; the 8.9 s claim was too strong. Added the line and rebuilt the old commits.
- Round 3: claude 8, gemini 9.

## Declined minor problems

- `threads == 0` also runs inline on a worker (claude, round 1): same behaviour as the old `threads.max(1)`.
- The verification line names no commit (claude, round 3): no code changed after `0663c823`, which the tests ran on.
- The 341 calls per curve pass cite no source there (claude, round 3): ticket 108's findings measured it.

## Open

- The spells saving is uneven across fight counts (about 3, 20 and 15 s user at 1, 5 and 20 fights). Why is not isolated. It does not block anything.
