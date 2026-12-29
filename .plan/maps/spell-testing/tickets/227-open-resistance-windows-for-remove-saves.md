---
id: 227
title: Open resistance windows for saves set off by `bench remove`
type: task
mode: AFK
blocked_by: [224]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-29T06:43:35Z
---

## Question

A save set off by `bench remove` opens no Legendary Resistance window. Open it, the way ticket [224](224-open-resistance-windows-for-add-and-override-saves.md) did for `bench add` and `bench override`.

## Notes

- Skills: `tdd`, `code-review`.

## Answer

`bench remove` is now held whole, like `bench add` and `bench override`, so a save it sets off opens its windows. That covers the concentration it ends and the turn it ends when the creature holds the active turn. Until the prompt is answered, the creature stays in the fight. In ask mode, PC dice in that ended turn are now asked for. Old saves keep the old behaviour through the new `RemoveWindows` rules vintage (ADR 0035).

Excluded: an epoch bump, since batch never runs `bench remove`.

Report: [decisions](../assets/227-open-resistance-windows-for-remove-report.md).
