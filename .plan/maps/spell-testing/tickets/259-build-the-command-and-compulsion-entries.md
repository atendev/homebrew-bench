---
id: 259
title: Build the Command and Compulsion entries
type: task
mode: AFK
blocked_by: [273]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2027-01-01T11:44:58Z
---

## Question

Build the Command and Compulsion entries as 206 decided, with the notes, live text, intake lines and tests it lists.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [206](206-caster-directed-control-spells.md), "Tickets to add" item 1 (report: ../assets/206-caster-directed-control-spells-report.md).
- Regen ticket: never run beside another regen ticket.

## Answer

Built as [206](206-caster-directed-control-spells.md) decided. `command` is one WIS save over a `choose_one` of `halt`, `grovel`, `drop`, `approach` and `flee`, with `halt` first, and `compulsion` is a new entry: Charmed on each chosen creature within 30 feet, with a turn-end save. Data, tests and intake lines only; no engine code.

Two choices differ from the text of 206. The caster ordering the target's whole turn is written in the intake rules as "no key yet: keep it as an agent clause", because `controlled` does not exist until 261, which updates that line. The Compulsion note states the Charmed price as 274 and 277 left it, not the flat 0.5.

Regen (stale rows only): 10 lift rows, nine Command and one new Compulsion; curve and panel did not move. Command's win lift is +4.9, +5.2 and +4.2 points at party levels 1, 3 and 5 and within 2 points of zero above. Compulsion is -0.2 [-1.0, +0.5] at party level 7. `baseline verify --sample 15` passed 45 of 45, all tests pass and no test takes over 10 s.

Audit and build decisions: [report](../assets/259-build-the-command-and-compulsion-entries-report.md).
