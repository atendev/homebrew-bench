---
id: 217
title: Build Legendary Resistance
type: task
mode: AFK
status: open
blocked_by: [216]
claimed: true
---

## Question

Build the `legendary_resistance` trait as decided in [188](188-legendary-resistance-and-magic-resistance.md): the effect, the resistance window, the batch spend rule, the planner credit, the ADR and the intake rule.

Tests:

- each kind of save in the decision, and a Counterspell against a holder;
- two holders in one area;
- a 3-use creature that keeps its uses against three cantrips;
- a condition the holder is immune to;
- a repeat-save group where one of two conditions stops it acting;
- an automatic failure;
- the same dice before the window whichever way it is answered;
- replay and undo across a window, and the public view.

Measure the rule against always spending on three holders with different use counts (3, 4 and 6), built in a scratch folder, and report the result without tuning.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of [188](188-legendary-resistance-and-magic-resistance.md) (report: ../assets/188-legendary-resistance-and-magic-resistance-report.md).
- Blocked by 216 because both change the save path.
- No vintage step and no epoch bump. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Second handoff. Branch `t3/legendary-resistance-auto-mode-217b` (HEAD is this commit). Base: `wayfinder/spell-testing-master`.

Done: build, tests (16 engine, planner, live), docs (ADR 0037, 0018 note, CONTEXT, intake, live-mode), version 0.1.115, `cargo test` green, `baseline verify --sample 40` ok, 0 stale, no slow test, deslop, measurement in `../assets/217-build-legendary-resistance-measurement.md`.

Audit: round 1 dispatched (auto, two-seat; gpt out of credits). gemini cancelled before replying. claude (haiku) DISAPPROVE 7, all minor:
1. `SaveStakes` always-true PartialEq + serde skip. Rebuttal: `respond_reaction` reads no stakes; the request reruns and builds fresh ones.
2. No test for save-count completion or damage-triggered repeat save. Fixed (two tests added).
3. Engine version bump unclear. Rebuttal: `ENGINE_VERSION = env!("CARGO_PKG_VERSION")` (bench-core/src/lib.rs:45).
4. Measurement unverifiable. Fixed: assets file.
5. `ask` returning None reads as Pass. Rebuttal: `run_engine` drops the trial when `reactions.waiting` is set (live/prompt.rs ~l.81), as for every window.

Left: full `cargo test` once; council round 2 (new council, full diff; keep `.plan` out of the diff); decision report; push; PR against `wayfinder/spell-testing-master`; Timing close; resolution (delete this section). Report to the master: the `bench add`/`override` no-window limit is in ADR 0037 (possible new ticket).

Read first: this section, ADR 0037, the measurement file.
