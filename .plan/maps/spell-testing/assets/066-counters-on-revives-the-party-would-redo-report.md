# 066 Counters on revives the party would redo: decision report

Outcome: a counter values a redoable revive at one round of the revived ally (1 × revived_threat), not the planner's 2×. 064 builds it together with v9's use charge (option b, folded into 064) and is accepted by the 051 yardstick unchanged. Full rule and Build paragraph: the ticket's Resolution. Evidence: [066-revive-value-ab.md](066-revive-value-ab.md).

Gates: auto mode, no user interview; commit gate skipped on the master's instructions; Jev audit skipped (parent ran it). Grilling by a sonnet subagent on main-thread questions; measurements by a bounded sonnet subagent in a scratch worktree of f3af316 (no baseline committed).

## Evidence (diff = counters-on minus counters-off wins of 1000, seed 20261102)

- v9 alone: Mage -3, +9, +7; Archmage L5-8 +48, +104, +97, +67.
- A (v9 + 1× revive, ungated): Mage -3, +3, -7; Archmage +3, +17, -6, +21.
- B (v9 + revive 0): Mage -3, +1, -6; Archmage +14, +15, +6, +24.
- C (v8 pricing + 1× revive): Mage +27, +4, +15; Archmage +61, +108, +107, +73.
- Engine keeps a countered cast's slot (engine.rs ~799, ~1005).

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | Revive value in a counter | 2×; 1× when redoable; 0; discounted redo | 1× when the caster can redo, else 2× | main thread recommended, grilling subagent accepted |
| 2 | "Can redo" in code | always; slot or ready ability; any ally | `ability_ready` on the cast's origin ability at window time; origin passed through the window | same; origin plumbing added after council round 1 |
| 3 | Planner `heal_plan` | keep 2×; match | Keep 2× | same |
| 4 | Survival-to-redo factor | no; yes | No, known limit | same |
| 5 | Archmage yardstick | unchanged; loosen | Unchanged, all levels rerun | same |
| 6 | Records | ADR 0019 amendment; new ADR; glossary term | ADR 0019 amendment, no term | same |
| 7 | Keep v9 use charge | keep; drop | Keep (C fails) | same |
| 8 | Versioning | one v9; v9 + v10 | One v9, engine 0.1.67; 067 takes v10 | same |
| 9 | Which ticket builds | 064 widened; new ticket | 064 widened | same |
| 10 | 064 acceptance | full yardstick; drop L9+ | Full yardstick, gated-vs-A check, unit tests, Lich A/B if Lich cells move | same; A check and Lich change from council |
| 11 | Fallback | ungated + revive then stop; stop | Ungated + revive (unmeasured), then stop, no tuning | same |
| 12 | Reason line | unchanged; tag | `revive 1 round` tag when the rule applied | same |
| 13 | Surfaced tickets | none; redo-by-ally ticket | None | same |

## Audit

Council, full auto, three seats (claude haiku, gemini, gpt). Round 1 DISAPPROVE (7, 7, 6): gate not implementable without cast origin, "neither alone" wording, unverified empty Lich diff, ungated A, minor wording and a missing unit test; all fixed. Round 2 DISAPPROVE (claude 7, gemini APPROVE 9, gpt 7): gated rule never compared with A; fixed with a pre-yardstick check, plus three minor claim fixes. Round 3: see the ticket's audit line in the master report.

Declined minor problem: the one-round denial is argued from the slot rule and backed by the outcome A/B, not by per-spell counter counts (claude, round 1).
