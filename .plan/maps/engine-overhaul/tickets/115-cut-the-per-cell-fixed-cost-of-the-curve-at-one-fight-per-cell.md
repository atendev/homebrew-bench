---
id: 115
title: "Cut the per-cell fixed cost of the curve at one fight per cell"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

A curve pass carries about 7 to 8 s of fixed cost at one fight per cell: about 4 s from ticket 021's worker thread per `run_fights` call (proven: a build that runs `run_parallel` inline at one thread took the curve at 1 fight from 16.8 s back to 12.7 s) and the rest probably from ticket 031's per-(fixture, level) template (read from code, not timed). At `--fights 1` the spells pass also lost 22.3 s to 021, of which inline running recovered 13.4 s and 8.9 s are unexplained. Time the 4-thread case first (the regen setting; the inline fix is proven at one thread only), then run `run_parallel` inline when it is cheaper, recover the other 8.9 s of the spells pass (re-measure at HEAD first), and time `Template::prepare` and `start` for 031's share. Bisecting the bane batch +6% is optional: 036 cured it.

## Done when

- [ ] The 4-thread cost of the per-call worker thread is timed and the report says whether inline running helps there.
- [ ] The fixed cost per curve pass at 1 fight is cut, with before and after timings at 1 and 5 fights in `assets/timings.md`, and 031's template share is timed or ruled out.
- [ ] The remaining 8.9 s of the spells pass at `--fights 1` is explained or recorded as open with what was tried.
- [ ] Equality pass on the curve, panel and spells tables: `cmp` identical, byte-identical rows required, so no `RULES_EPOCH` bump. One moved row means stop.
- [ ] Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Find where per-fight CPU went](108-find-where-per-fight-cpu-went.md). Findings: `assets/108-findings.md`. Report: `assets/108-find-where-per-fight-cpu-went-report.md`.
- Skills: `verify-homebrew-bench`, `deslop`.
- Time at 5 or more fights per cell as well as 1 (see [117](117-add-a-rule-to-verify-homebrew-bench-time-per-fight-claims-at-5-or-more-fights.md)). Baseline: should move no numbers. No regen.

## Resolution
