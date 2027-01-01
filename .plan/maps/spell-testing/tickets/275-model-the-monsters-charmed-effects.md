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

## Answer

**All four now apply Charmed in fights (engine 0.1.156), except the mist-form vampire's Charm.** Each uses parts the engine already had, through `data/srd/corrections.json`; no engine rule changed, so there is no vintage step or epoch bump. Report: [275 report](../assets/275-model-the-monsters-charmed-effects-report.md).

### Modeled

- **Sprite, Enchanting Bow**: the hit charms until the sprite's next turn starts (`rounds: 1`).
- **Pirate, Enthralling Panache**: DC 12 Wisdom save, must see the target, charms until the pirate's next turn starts.
- **Harpy, Luring Song**: DC 11 Wisdom save in a 300-foot Emanation, Humanoids and Giants only, Charmed and Incapacitated with a repeat save each turn end, immunity on a first success, a magical effect.
- **Vampire, Charm** (vampire and bat forms): casts Charm Person, spell save DC 17.

### Not modeled

- **Pirate**: the 30-foot range is not checked.
- **Harpy**: the song ending with Concentration, the forced movement toward the harpy, the repeat save on damage from others or before damaging terrain, immunity after a repeat save, and ignoring other harpies' songs. All five are agent clauses.
- **Vampire**: a Bite not ending the charm, no spell components (so Counterspell can stop it here), the 24-hour duration and the target never learning of the charm. All four are agent clauses.
- **Mist-form vampire**: Charm stays unmodeled with no clause. Mist can't take actions, so under the 2024 rules it can't take a Bonus Action either.

### Rows

Curve, spell panel and spell lift regenerated where stale; no full regen. `hezrou` replaced `vampire-vampire` as a level 5 single panel member. `bench baseline status --spells` is current, `verify --sample 40` passes 120/120, all tests pass, and no test is over 10 s.
