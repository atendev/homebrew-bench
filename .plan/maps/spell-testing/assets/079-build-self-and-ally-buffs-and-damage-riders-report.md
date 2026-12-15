# Decision report: 079 Build self and ally buffs and damage riders

Auto mode, handoff 2 (branch `t3/build-self-ally-buffs-damage-riders-2`, from `f6c8205`). Audit: single claude seat (Gemini seat hung past 10 minutes and was cancelled, GPT seat out of Copilot credits), round 1, APPROVE 8, 0 blocking, 2 minor declined.

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| 1 | Hex, Hunter's Mark, Divine Smite add damage on a hit; the vocabulary has no on-hit rider | Build a rider now; leave out and surface | Leave out, pin absence with a test, surface a grilling ticket (ticket Notes say stop at those three) | implementer (earlier child) |
| 2 | Stoneskin needs temporary resistance; `adjust_damage` reads only stat-block resistances (six callers) | Add a resistance modifier; leave out | Leave out, surface (planner needs a type-aware incoming-damage split) | implementer (earlier child) |
| 3 | Enlarge/Reduce: `ModifierTarget::DamageRolls` is never read by the engine, and size is not modeled | Wire DamageRolls and size; leave out | Leave out, surface | implementer (earlier child) |
| 4 | Vampiric Touch needs repeat attacks (ticket 094) and heal-half-of-damage | Model a partial; leave out | Leave out, surface, blocked by 094 | implementer (earlier child) |
| 5 | How do Blur and Holy Aura express "attacks against the bearer have disadvantage" | New `ModifierTarget::AttacksAgainst`; a condition; an aura zone of negative attack modifiers | New target, advantage/disadvantage only, read in `disposition_with`, planner survival term | implementer (earlier child); ADR 0027 records the rejected options |
| 6 | Planner value of `attacks_against` disadvantage | Reuse `ATTACK_DISADVANTAGE_POINTS` (5 AC points) against incoming attack damage as survival; new constant | Reuse the constant, no new weight; scores 0 used against an enemy | implementer |
| 7 | Holy Aura `target_count` (handoff said about 8) | Cap 8; no cap | No cap: the SRD lets the caster choose any creature in a 30-foot Emanation, and beacon-of-hope is the uncapped precedent. A clause says the caster picks. | implementer |
| 8 | Blur's Blindsight/Truesight immunity | Model per attacker; agent clause | Agent clause: the engine does not know which attackers perceive the caster that way | implementer |
| 9 | Holy Aura's Fiend/Undead Constitution blinding save | Model as an on-hit rider; agent clause | Agent clause (it is an on-hit rider, ticket 1's gap) | implementer |
| 10 | Shield of Faith shape | Entry with `armor_class add 2`, concentration, `target_count 1`, bonus action | As listed | implementer |
| 11 | Documentation | New ADR 0027; section in ADR 0005 | Short ADR 0027 plus an exception mention in ADR 0005 line 17 and a CONTEXT.md term, kept in my own sections | implementer |
| 12 | Engine version | 0.1.80 | Bump; Cargo.toml and Cargo.lock; changelog entry | implementer |
| 13 | Baselines | Regenerate once at the end | Curve moves only `engine_version`; panel `engine_version` and effects fingerprint; spell lift gains blur, holy-aura and shield-of-faith (111 spells, no old row moved). Run with `--threads 4`. | implementer |

## Audit

Single claude seat (haiku), round 1: APPROVE 8. The Gemini seat could not start under full-access (above the parent's mode), was retried under auto-accept-edits and hung past 10 minutes, so it was cancelled per the brief. The GPT seat had 18 Copilot credits, below the 20 floor. Declined minor problems:

- The diff cannot show that follow-up tickets were filed. Declined: the master files them from the Surfaced list in this report.
- The "+5 AC" equivalence rests on `ATTACK_DISADVANTAGE_POINTS` being 5. Declined: the constant is 5.0 at `tactics.rs:44`, and the test multiplies by the constant, so it follows the constant.

## Surfaced

- Hex, Hunter's Mark and Divine Smite on-hit damage rider (grilling).
- Stoneskin temporary resistance modifier.
- Enlarge/Reduce `damage_rolls` read and size (not modeled).
- Vampiric Touch lifesteal, blocked by 094.
- Foresight can now use `attacks_against` plus advantage on D20 tests (optional follow-up).

## Tests

988 tests pass across the workspace, including 5 `attacks_against` engine tests, one planner test and two spell-entry tests (three entries pinned, six absences pinned).
