---
id: 275
title: Model the monsters' Charmed effects
type: task
mode: AFK
blocked_by: [273]
claimed_by: wfm-spell-testing-1798811271
claimed_at: 2027-01-01T16:55:00Z
---

## Question

Model the Sprite's Enchanting Bow, the Pirate's Enthralling Panache, the Harpy's Luring Song and the Vampire's Charm as far as the engine's parts allow, and list the rest.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [262](262-should-charmed-stop-its-bearer-attacking-the-charmer.md), "Tickets to add" item 3 (report: ../assets/262-should-charmed-stop-its-bearer-attacking-the-charmer-report.md).
- Regen ticket: never run beside another regen ticket.

## Handoff

Limit reset: 2027-01-01T19:50:00Z

Branch `t3/model-monster-charmed-effects`, master branch base `1e100d4a`.

**Done.** Model and test in the model commit: corrections list + importer (`spellcasting`, `must_see`, `magical_effect`), six fixtures, `engine/tests/monster_charms.rs`, version 0.1.156 and CHANGELOG. Curve (120 rows), spell panel and spell lift (333 runs) regenerated; `status --spells` current, `verify --sample 40` 120/120, `cargo test --no-fail-fast` all pass.

**Left, in order.** `scripts/slow-tests.sh` (no flock); deslop; council (not started, round 0); decision report `assets/275-...-report.md`; `## Answer`; delete this section; commit, push, report `DONE`.

**Decisions.**
- Sprite and Pirate use `rounds: 1`, which ends at the source's next turn start. No engine change, so no vintage step or epoch.
- Harpy: area save, Humanoid/Giant gate, Charmed and Incapacitated `until_save`, immunity, `magical_effect`. Concentration, forced movement, damage repeat saves, repeat-save immunity and other harpies are agent clauses. No `on_damage`: it would trigger on the harpy's own damage.
- Vampire (three forms): casts `charm-person`, DC 17, attack +9. Rejected a hand-written save. Bite ending the charm, no components and 24 hours are clauses.
- Pirate gets `must_see: target`; the 30 ft range is unchecked.
- Panel swap: `hezrou` replaced `vampire-vampire` as a level 5 single.
- Two old test expectations updated (Sprite clause; charmed scan now reads `on_hit`).
- Clippy's 60 warnings: `debuffs.rs` one is untouched code; not compared with base.

**Read first.** This file, `data/srd/corrections.json` tail, `git show` of the model commit.
