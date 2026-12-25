# 217 Build Legendary Resistance: decision report

Council verdict: APPROVE in round 3 (auto, two seats). claude 8, gemini 9. The gpt seat was skipped: Copilot had 17 credits left, under the floor of 20.

The design (window, spend rule, planner credit, baselines) was decided in ticket 188 and is recorded in ADR 0037. The decisions below were made while building and auditing.

| Question | Choice | Other options | Who | Note |
|---|---|---|---|---|
| Should the decider and planner read a save with the planner's footing? | No. The spend rule builds a default footing from the save's magic origin alone. | Carry `action_cast` and the ability into the held stakes. | claude seat found it (blocking), main thread chose | The decider has no plan to stand on. The planner's value of the save still uses its real footing. |
| Do saves set off by an area save's damage list its later targets? | No. The list is cleared once the area save is rolled. | Keep listing them. | gemini seat found it, main thread fixed | Test added. |
| Can a damage-triggered repeat save complete a save count? | No. It adds nothing to a count, so it converts no condition. | Treat a near-complete count as converting. | gemini seat found it, main thread fixed | |
| Can a save-count conversion remove a creature? | No check needed. A count carries conditions only, and only `dies`, `vanishes` and Hit Point bands remove. | Add a removal check. | claude seat raised it, main thread rebutted | The seat dropped it. |
| Test that death saves open no window? | Not added. No death-save path calls the resistance check. | Add a test. | claude seat raised it, main thread rebutted | The seat dropped it. |
| Why does the stakes type always compare equal and skip serialization? | Kept. Answering a window reruns the request, which builds fresh stakes. | Full equality and serde. | round 1 claude seat, rebutted | |
| Does an unanswered window read as a pass? | No change. The trial is dropped while a window waits, as for every window. | A separate third answer. | round 1 claude seat, rebutted | |
| Tests for save-count completion and damage-triggered repeat saves? | Added. | | round 1 claude seat | |
| Engine version and baselines | Version 0.1.115. No epoch bump or vintage step. `baseline verify --sample 40` ok, 0 stale. | | ticket 188, implementer | |
| Measurement | Reported, not tuned: [measurement](217-build-legendary-resistance-measurement.md). | Tune the threshold. | implementer, per ticket | |

## Declined minor problem

- claude, round 3: the later-target list is also cleared before the save's own `on_failure` effects, so a window they open does not mention the area's later holders. Declined: that is a second save, the line is informational, and each later holder still gets its own window.

## Known limits (ADR 0037)

- Saves set off by `bench add` or `bench override` open no window, and the use is kept.
- A zone moment that takes several creatures does not tell the first prompt about the later ones.

## Skipped gates

Requirements and implementation notes were not confirmed with the user (runner confirmation override). Commit gate: committed without asking, as the master's brief says.
