# 169 decision report: turn-start modifiers and the forced Dodge

Built per 120's Resolution. No data entry, `POLICY_VERSION` or `RULES_EPOCH` changed, so no regen. Engine version 0.1.98.

## Build decisions

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| Does a flyer with no walk speed lose the forced-Dodge benefit as "Speed 0"? | Lose it; keep it | Keep it, unless it is Grappled, Restrained or a modifier sets its Speed to 0 | implementer |
| Does a forced Dodge survive a skipped turn? | Keep it; clear it | Clear it: a skipped turn still starts | implementer |
| Where does spell binding reach `on_turn_start`? | New binding arm; the pre-NestedBinding arm of `cast_children_mut` | The old arm: no older entry holds the list, so no old encounter changes | implementer |
| Is turn-start damage credited to the spell in tallies (`source_spell`)? | Credit it; leave it | Left uncredited. 170 (Bestow Curse entry) should check whether it needs it | implementer |
| CONTEXT.md terms | Add; leave | Entries already existed | implementer |

## Audit

Single-mode council (Claude seat only): Gemini weekly quota used up, Copilot at 17 credits.

| Round | Verdict | Score | Problems | Outcome |
| --- | --- | --- | --- | --- |
| 1 | APPROVE | 8 | no test for Speed 0 and the flyer call; skipped-turn clear untested; live-mode roll path not evidenced | three tests added. The skipped-turn test fails with its line removed |
| 2 | APPROVE | 8 | one tuple assertion checks two things, so a failure message is terse | declined: the assert prints the events, which shows which half broke |

Deslop moved two doc comments back above the functions they describe (`sees`, `refuse_spent_action`).

## Checks

- Full `cargo test` passed at e8b8230b. Later commits touch comments and tests only; the 9 turn-start tests pass.
- `bench baseline status` ok; `bench baseline verify --sample 20` showed no moved row (at e8b8230b).
- `scripts/slow-tests.sh`: no test over 10 s. It ran before the three new tests, which take under 0.1 s together.
