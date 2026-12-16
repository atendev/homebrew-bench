---
id: 068
title: Feature hooks for casts and damage, and policy feature gates
type: task
mode: AFK
status: open
blocked_by: [049, 067]
claimed: false
---

## Question

Finish what ticket 067 started. Move the feature logic that still sits in the engine's generic action, cast and damage paths, and in the policy's generic planning, behind per-feature hooks.

| Where (at 1177f6e) | Feature logic |
|---|---|
| `resolve_action` | repeat and summon (`engine.rs:352-384, 414`) |
| The attack | hit-reaction window (822-851) |
| Reactions state | counterspell handshake through `state.reactions` (1038-1046, 1508-1518) |
| Band handling | `teleport_near` rewrite (994-1005) |
| `commit_cast` | zone, repeat and summon branches (1393-1401, 1362-1365, 1402) |
| `apply_damage` | summon vanish and an inline concentration save (3466-3491) |
| `break_concentration` | clears repeat (4010) |
| Policy | summon gating (`tactics.rs:229-231, 324-326`); dismissal and repeat adjustment on every plan (1177-1186) |

## Done when

- [ ] `on_cast_committed` and `on_damage` hooks exist and are called from fixed lists. The generic functions in the table name no feature, or the report says why one mention must stay.
- [ ] The policy's summon and repeat adjustments sit in its summon module, behind one call from the planner.
- [ ] Equality pass on all three tables, and a canary sample passes.
- [ ] Tests are unchanged and pass. The verification skill's live journey passes, including a reaction window.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: Q12 (second half).
- Risk: the same as ticket 067. Hook order must match today's inline order, or RNG use shifts.
- If the whole table does not fit one session, finish whole rows, commit, and surface a follow-up ticket that names the rows left.
- Baseline: moves no numbers. No regen.

## Resolution

