# 033 Measure an LTO regen profile: decision report

| Question | Options | Choice | By | Notes |
|---|---|---|---|---|
| How to build variants without touching `Cargo.toml` | temporary profile; `CARGO_PROFILE_RELEASE_*` env vars | env vars, one `--target-dir` per variant | implementer | `plain` unsets them, so it is the committed `release`. |
| What to compare | whole-run totals; the three 1-fight passes | the three passes (curve, panel, spells) at `--fights 1 --threads 4`, 3 repeats, interleaved, sum of medians | implementer | Matches the verify skill's equality pass. |
| Keep a `regen` profile | add `[profile.regen]`; add nothing | add nothing | implementer, per the ticket's 10% rule | Best case fat+1 CGU: -8.0% on medians, -2.9% on best-of-three, at 3.8x the build time. Thin: -5.4%. |
| Byte equality | compare hashes; trust it | sha256 of all 27 outputs; three distinct hashes, 9 files each | implementer | Rows identical across profiles. |

Measured, `Cargo.toml` and `scripts/regen.sh` unchanged. Load stayed at 1.8 to 3.7. Panel noise (45 to 54 s on one binary) exceeds the profile gaps. Numbers are in `assets/timings.md`, section `### 033 LTO regen profile`.

Audit: single-mode Claude seat, round 1 DISAPPROVE 6 (empty Resolution, byte-identity grouping not shown, best-of-three rounding); all fixed in round 2. Minor problems declined: none.
