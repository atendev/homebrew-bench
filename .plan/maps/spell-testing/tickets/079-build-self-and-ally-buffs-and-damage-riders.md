---
id: 079
title: Build self and ally buffs and damage riders
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Model the highest-ranked SRD buffs and damage riders: Blur, Shield of Faith, Stoneskin, Hex, Hunter's Mark, Divine Smite, Holy Aura, Enlarge/Reduce and Vampiric Touch.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket, as above.
- Hex, Hunter's Mark and Divine Smite add damage on a hit. If the vocabulary has no on-hit rider, stop at those three and surface the gap, and model the rest.
- Holy Aura and Enlarge/Reduce are the most likely to need new effect kinds.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-self-ally-buffs-damage-riders`, SHA `4ca38e7`. Audit round 0 (no council yet). Context hit ~130k reading the engine, so I handed off early.

**Survey result (do not redo).** Spells are entries in `data/spells/effects.json` (a dict keyed by id; effectless entries with `agent_clauses` are the precedent for unmodelable spells). Vocabulary gaps:
- No on-hit damage rider (Hex, Hunter's Mark, Divine Smite): per Notes, leave out, pin absence with a test, surface a ticket.
- `ModifierTarget::DamageRolls` exists but the engine never reads it, so Enlarge/Reduce's 1d4 weapon damage is inexpressible: leave out, surface.
- No temporary resistance modifier (Stoneskin; `adjust_damage` in engine.rs ~3395 reads only stat-block resistances, six callers, Damage has `magical`): leave out, surface (planner needs a type-aware incoming-damage split).
- Vampiric Touch needs repeat attacks (ticket 094) and heal-half-of-damage: leave out, surface.
- No "attacks against the bearer" modifier: ADDED in `4ca38e7` (`ModifierTarget::AttacksAgainst`, advantage/disadvantage only, read in `disposition_with`, planner term in `modifier_term`, tests in `bench-core/src/engine/tests/attacks_against.rs`).

**Done.** `attacks_against` variant, loader refusal of other changes (`check_die_target`), 5 passing tests.

**Left, in order.**
1. Entries in effects.json: `shield-of-faith` (L1, conc, target_count 1, `armor_class add 2`, concentration); `blur` (L2, conc, `bearer: "self"`, `attacks_against disadvantage`, source_ability blur; clause: attackers with blindsight/truesight ignore it); `holy-aura` (L8, conc, target_count ~8, `saving_throws {ability:null} advantage` + `attacks_against disadvantage`; clauses: the Fiend/Undead blinding Con save on hit, and the target-count choice). Check an existing self entry (`shield`) for the bearer-self shape. Tests pin the entries, and pin the absence of hex, hunters-mark, divine-smite, stoneskin, enlarge-reduce, vampiric-touch.
2. Planner test: a Blur/Shield of Faith cast scores a survival term (see tactics.rs `modifier_term`).
3. Engine version bump + CHANGELOG (`attacks_against`), short ADR 0027 (or a section in ADR 0005 if it fits), CONTEXT.md line in own section.
4. Regenerate once: `nice -n 19 bench baseline generate --threads 4` (curve, panel, then `--spells`); check `bench baseline status --spells`; run `nice -n 19 cargo test --workspace --no-fail-fast`.
5. Council audit (up to 5 rounds), decision report to `.plan/maps/spell-testing/assets/079-build-self-and-ally-buffs-and-damage-riders-report.md`, Timing close, resolution, push, report.

**Surface (new tickets, announce to master):** Hex/Hunter's Mark/Divine Smite on-hit rider (grilling); Stoneskin resistance modifier; Enlarge/Reduce damage_rolls read plus size; Vampiric Touch lifesteal (blocked by 094); Foresight could now use `attacks_against` (optional follow-up).

**Read first:** this file, `bench-core/src/effect.rs` (ModifierTarget ~481, check_die_target ~587), `data/spells/effects.json` entries `shield`, `bless`, `haste`.
