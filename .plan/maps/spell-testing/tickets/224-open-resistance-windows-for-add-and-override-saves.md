---
id: 224
title: Open resistance windows for saves set off by `bench add` and `bench override`
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-master-1798449536
claimed_at: 2026-12-28T10:47:52Z
---

## Question

A save set off by `bench add` or `bench override` opens no Legendary Resistance window, and the holder keeps the use. Open the window for those saves too.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [217](217-build-legendary-resistance.md) (report: ../assets/217-build-legendary-resistance-report.md).

## Answer

`bench add` and `bench override` now run as held requests, like any other command, so a save they set off opens its windows (and, in ask mode, asks for a PC's save die). Old saves keep the old behaviour through the new `AddOverrideWindows` rules vintage (ADR 0035). An override that needs a prompt while another is open is refused, because only one can be held.

Excluded: `bench remove`, which has the same gap (an ended concentration can force a save).

Report: [decisions](../assets/224-open-resistance-windows-report.md).
