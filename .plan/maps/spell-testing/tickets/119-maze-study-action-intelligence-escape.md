---
id: 119
title: Maze Study-action Intelligence escape
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Is an Intelligence check spent on the Study action to escape, as Maze allows (the escape vocabulary is Strength or Dexterity only), worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). The piece is missing from the vocabulary; Maze was left out of the six modelled spells and a test pins its absence.

## Resolution

Yes. The check is worth adding, and it hangs on 082's `seal` effect, not on a condition. Maze gives its target no condition: the target still acts, and spends its action on the check. Incapacitated or `actions: none` would block that very action (`can_act` and `refuse_no_actions` in `bench-core/src/engine.rs:558`) and would leave the target open to attack. So Maze waits for the seal builds, tickets 098 and 099.

Resolved in auto mode: 18 questions over two rounds, decided by an opus grilling subagent. Report: [119 report](../assets/119-maze-study-action-intelligence-escape-report.md).

**Why it is worth it.** Across the 341 monster fixtures a DC 20 check succeeds 5.8% of the time on average, and never for 185 of them. At CR 10 and up (55 fixtures), where a level 8 spell is cast, the mean is 18%, the maximum over all fixtures is 40%, and 8 cannot succeed. A Maze with no way out would overrate the spell against exactly those monsters. Homebrew and Phantasmal Force reuse the check.

**Check.** `EscapeCheck` gains `intelligence_investigation`: the stat block's `investigation` skill entry, else the raw Intelligence modifier. `best` stays the better of Strength and Dexterity. The value is legal on any escape, a condition's included. Study is not an action type of its own: the escape spends the action, as it does today.

**Seal escape.** `seal` takes an optional `escape: {check, dc}`, the same struct as a condition's. `dc: spell` follows the same rule as on a condition: only in a save's `on_failure`, bound to that save's DC, refused elsewhere. Maze writes `fixed: 20`.

**Success.** The seal ends on that creature only, with 082's release (near, engaged with nobody). When the cast then holds nothing else by concentration (no other seal, condition, modifier, zone, delayed effect or summon), the caster's concentration ends too, which is Maze's "the spell ends". `holds_by_concentration` (`bench-core/src/engine/concentration.rs:38`) must learn about seals and summons for this. A seal not held by concentration just ends.

**Win by seal, amending 082.** One helper gives the escape chance from the modifier and the DC alone, so a passing Incapacitated does not change it. A side with a standing sealed creature whose escape chance is above 0 has not lost yet, and the fight goes on. A seal with no escape, or with a zero chance, counts at once, as 082 has it. At the round cap 082's rule applies to every seal: one side fully sealed and the other with an unsealed standing combatant is a win with `won_by_seal`, both sides fully sealed is the draw. An immediate draw needs every seal on the standing creatures of both sides to be inescapable; otherwise the fight goes on to the cap. The ADR says that such a result depends on `--max-rounds`. A live fight has no cap: it goes on until the creature escapes, the spell ends or the DM ends the encounter with `bench end`. Without this, a no-save Maze on a solo monster would win on the cast.

**Rounds while the only foe is sealed.** They run in full, with no fast-forward, because buffs, recharges and durations still tick. Party turns do what the policy does today with no legal target.

**Escaper in batch.** `choose_escape` covers the seal at factor 1.0: the next-round plan once free, times the escape chance, against the best plan it still has (a self-heal, a self-buff). The scratch state releases the creature as the engine does, so the plan reads the right bands. A zero chance is never tried. `EscapePlan.condition` becomes optional, and none means the seal.

**Caster in batch.** Round `i` of an escapable seal's value is multiplied by `(1-p)^(i-1)`, with `p` from the same helper, on top of the chance concentration holds. Round 1 is denied in full, because the target spends that action on the check. Do not fold `p` into the `keep` of `weighted_rounds` (`bench-core/src/tactics/read.rs:6`): its exponent discounts round 1 when `first_is_safe` is false. Known bias, for the ADR: sealing the last unsealed foe also costs the party its own damage, so a target with a high chance is overvalued. Check the single-monster lift after the regen.

**Live.** No new command or flag. `bench escape <actor>` with no condition tries the seal first, then the first escapable condition. `--condition X` names a condition. The refusal for acting across a seal names `bench escape` when the seal has an escape.

**Banishment, amending 082's note.** The entry becomes a seal and Incapacitated together, with no escape. 082 said "in place of Incapacitated", but the spell text gives the condition, and Incapacitated also ends the target's own concentration and stops it acting.

**Maze entry.** Concentration, `target_count: 1`, no save, no upcast row, a seal with no `size_max` and `escape: {check: intelligence_investigation, dc: {fixed: 20}}`. The 10-minute limit is an agent clause, since it is longer than the 20-round cap.

**Records.** No new ADR. The first build adds a bullet to ADR 0005 (the check value) and to the ADR that 098 writes (seal escape, the win rule, the caster bias), and widens **Escape** in `CONTEXT.md`. Nothing is built yet, so neither changes now.

**Note for 099** (this session leaves other tickets alone; the master copies it). Three planner points affect every seal entry, so they belong there:

- `breaks_own_concentration` (`bench-core/src/tactics/threat.rs:132`) sees only modifiers, and conditions on opponents. A caster holding a bare seal would freely cast another concentration spell and release the foe. It must see seals.
- `concentration_keep` (`threat.rs:83`) counts damage from every able opponent. It must leave out the creature the plan is about to seal, or a seal on a solo boss is undervalued.
- `effect_value` sums a cast's effects (`bench-core/src/tactics/value.rs:58`), so a seal plus Incapacitated would count the same threat twice. Take the larger per target.

**Note for 098.** `end_held` (`concentration.rs:27`) and `holds_by_concentration` must both cover seals.

The follow-up line in 099 about switching Banishment and Maze is covered by the second ticket below.

**Tickets to add** (the master numbers them).

1. **Build seal escapes**: task, AFK, blocked by 098 and 099. The check value, `seal.escape` and its loader rule, the success rule, the win-by-seal change, `choose_escape` and the caster's value, the live default and refusal text, schema, the ADR and `CONTEXT.md` text, and one line in the homebrew-bench skill's intake text. It has a test for each of the three points above, so a missed note fails here. A batch fight whose only foe is behind an escapable seal must run to the escape or the cap with no error, no slot or limited use spent on a plan with no legal target, and no caster ending its own seal by casting another concentration spell. The intake line says that a seal with an escape plus Incapacitated in one cast can never be escaped. Engine and policy version bumps. No shipped entry uses an escapable seal, so no regen is expected; `bench baseline verify --sample N` checks that. If a fix to a missed 099 point lands here and moves the enclosure rows, regenerate those rows, with a `RULES_EPOCH` bump when no fingerprinted input moved (ADR 0033).
2. **Build Maze and switch Banishment to a seal**: task, AFK, regen, blocked by 1. Both entries, `maze` out of the absence test (`bench-core/src/spell/tests.rs:532`), and Banishment's "can still be attacked" clause removed. Expect Banishment's lift to jump: a failed save by a solo monster now wins by seal.
3. **Phantasmal Force**: grilling. Damage each turn from an illusion that an Intelligence (Investigation) check against the spell save DC ends. It needs recurring damage tied to an escapable effect.

## Handoff

- Branch `t3/maze-escape-auto-mode`, at the `wip:` commit that adds this section. Pushed.
- Done: grilling (two rounds), the Resolution above, the decision report, and the audit. Council APPROVE at round 2, the last round used: claude 9, gemini 9, gpt skipped (no Copilot credits). No open problems, none declined. No new council is needed unless the Resolution changes.
- Left, in order:
  1. Run the Timing close from the runner skill (`--slug spell-testing --ticket 119 --name 'Maze Study-action Intelligence escape'`, with this file as `--ticket-file`).
  2. Delete this section, set `status: closed` and `claimed: false`, commit, push without forcing.
  3. Open a PR against `wayfinder/spell-testing-master` and link it.
  4. Return DONE. Leave `map.md` alone.
- Decisions line: Maze's escape is an `intelligence_investigation` check on an optional `seal.escape`; success ends the spell; a seal that can still be escaped does not win the fight until the round cap; Banishment becomes seal plus Incapacitated.
- Surfaced: the three tickets under "Tickets to add", plus the notes for 098 and 099.
- Read first: this file only.
