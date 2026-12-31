---
id: 144
title: Build granted zone moves
type: task
mode: AFK
blocked_by: [088]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T11:36:12Z
---

## Question

Build 090's granted zone moves: `move: "action" | "bonus_action"` on placed zones, the `moved_into` zone moment with its one-creature cap, the move plan, `bench zone move <cast> <creatures...>`, Moonbeam on `move: "action"`, and a new `flaming-sphere` entry. Amends ADR 0025 and CONTEXT Movable zone. Follow 090's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [090 Actions a spell grants while it lasts](090-actions-a-spell-grants-while-it-lasts.md) (report: ../assets/090-actions-a-spell-grants-while-it-lasts-report.md) (Build 2).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Blocked by 088 only for Moonbeam's entry. Flaming Sphere's entry may land first if needed.

## Answer

Granted zone moves are built as 090 describes, at engine 0.1.149. A placed zone takes `move: "action" | "bonus_action"` and may list the `moved_into` moment, the planner spends the move when it is worth taking, and `bench zone move <cast> <creatures...>` does it live. Moonbeam uses `move: "action"` and `flaming-sphere` is new. ADR 0025 and CONTEXT Movable zone are amended.

The spell baseline was regenerated once: only the Moonbeam rows changed and the Flaming Sphere rows are new. Moonbeam's level 3 headline lift rose from 0.09 to 0.135, and Flaming Sphere's is 0.08. No epoch or vintage step: only fights whose inputs include these two entries can move, and their fingerprints cover that.

Left out: the homebrew-bench skill docs, which belong to ticket 145. Report: [144 report](../assets/144-build-granted-zone-moves-report.md).
