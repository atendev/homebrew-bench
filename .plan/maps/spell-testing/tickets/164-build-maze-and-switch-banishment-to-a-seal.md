---
id: 164
title: Build Maze and switch Banishment to a seal
type: task
mode: AFK
status: open
blocked_by: [163]
claimed: false
---

## Question

Add the Maze entry, switch Banishment to a seal, take `maze` out of the absence test (`bench-core/src/spell/tests.rs:532`) and remove Banishment's "can still be attacked" clause.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [119 Maze Study-action Intelligence escape](119-maze-study-action-intelligence-escape.md) (scope under "Tickets to add").
- Regen ticket: regenerate only the spell-baseline rows `bench baseline status` names, once at the end. If it names more than the edited and new spells, stop and ask. Never run beside another regen ticket.
- From [156](156-creatures-that-leave-the-fight.md): keep Banishment's one-minute clause, with the `bench remove` instruction.

## Resolution

<Filled in at close: the decision and the reason for it.>
