---
id: 121
title: Irresistible Dance repeat save costs an action
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Is a repeat save that costs the target its action, as Irresistible Dance requires, worth adding to the closed effect vocabulary, and how would the effect express it? (078 rolls it free at turn end.)

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). Irresistible Dance is modelled without this piece; the gap is disclosed in its CHANGELOG entry and an agent clause.

## Resolution

Yes. The effect is an `escape` whose check is a saving throw: `escape: {check: {save: wis}, dc: spell}` on the condition. There is no new flag on `until_save` and no new effect.

Resolved in auto mode: 11 questions in one round, decided by an opus grilling subagent, plus 3 it added. Report: [121 report](../assets/121-irresistible-dance-repeat-save-costs-an-action-report.md).

**Why it is worth it.** The cost is the spell's point: each try denies the target a whole action. The free save at turn end lets the target act and save in the same turn. Homebrew uses the same wording.

**Entry.** Irresistible Dance becomes one Charmed condition: duration `concentration`, the escape above, and `while: [speed set 0, attack_rolls disadvantage, saving_throws dex disadvantage, attacks_against advantage]`. This also fixes a fault in today's entry: 49 of the 341 SRD monsters (14 of the 55 at CR 10 and up) are immune to Charmed and still take the three modifiers, which the text ties to Charmed. The Advantage and free-save agent clauses go. The clause for a passed first save stays (no `on_success` list exists) and says batch undervalues it. A clause notes that Speed 0 is slightly stricter than "must use all its movement to dance in place".

**The roll.** A real saving throw: save bonus, timed save bonuses and dice, Advantage and Disadvantage, automatic failures. It shares the roll of `roll_repeat_save` (`bench-core/src/engine/repeat_save.rs:86`), split from that function's event, so the log has one `escape` event. An automatic failure still spends the action. It works with `settings.repeat_saves` off, as every escape does.

**Scope.** It covers saves that end a condition. A condition-less effect with an action save stays out. An escape ends only its own condition, so everything else that ends with it goes in `while`. The loader refuses a second `save` escape in one `on_failure`, and a `save` escape on a condition that lasts `until_save` (it would get the free save too). The value is legal on 119's `seal.escape`, which is the same struct.

**`while` tie.** A `while` modifier is held by condition name and source only (`bench-core/src/encounter.rs:133`), so a target also Charmed by the same caster's Charm Person would keep dancing after it escapes. The build ties it to the ability too, and records the ability on both the condition and the modifier under one rule. Today `bench-core/src/engine/resolve.rs:164` stores it on the condition only with `repeat_saves` on and never on the modifier, so a tie without that change would drop every `while` modifier. Test with Stinking Cloud, the only shipped user of `while`.

**Caster's concentration.** 119's rule applies: when the cast holds nothing else after a successful escape, concentration ends. The build uses 163's helper if it has landed; if not, it leaves concentration alone and notes it.

**Caster value in batch.** `while` modifiers other than `actions` are valued as timed modifiers with the condition's duration and ability, and score nothing on an immune target. `modifier_term` gains `attacks_against` Advantage on an opponent: the attack damage aimed at it times `AC_POINT_VALUE` times `ATTACK_DISADVANTAGE_POINTS`. There is no discount for the escape chance, unlike 119's seals. The reason is the target rule below: a target with a usable plan almost never tries, and one that does try loses its whole action that round, which is more than the Disadvantage counted. The rounds after a successful escape are overvalued, and the ADR bullet says so. If `choose_escape` ever gets a longer horizon, the discount must be decided again.

**Target in batch.** `choose_escape` keeps its rule and takes the success chance from `save_success` for this check. Known bias, for the ADR: the one-round horizon and Charmed's 0.5 factor miss later rounds and the Advantage against the target. At a 55% save the target tries only when its best plan is worth under about 0.28 of its plan once free. Disadvantage alone leaves an attack plan at about 0.65 of its value and does not touch save-based plans, so in batch the target tries almost only when Speed 0 leaves it nothing useful in reach. For any other target the escape is close to inert, and the spell is overrated in long fights.

**Records.** No new ADR. The build adds a bullet to ADR 0005 (the check value, its scope, both biases) and widens **Escape** in `CONTEXT.md`. Nothing is built yet, so neither changes now.

**Ticket to add** (the master numbers it).

1. **Build save escapes and switch Irresistible Dance**: task, AFK, not blocked, regen. Everything above in one ticket, with schema, the refusals, a rewrite of `irresistible_dance_charms_pins_speed_and_gives_disadvantage_on_attacks_and_dex_saves_until_the_repeat_save` (`bench-core/src/spell/tests.rs:511`), and one line in the homebrew-bench intake text. Engine and policy version bumps. A policy bump stales every row (ADR 0033), so it needs a full rebuild, which needs the user's say-so; share one rebuild with the batch's other policy changes. Do not run it beside Build seal escapes: both edit `EscapeCheck`, `choose_escape` and the chance helper, and the second to land reuses the first's helper. The lift row may stay `never_cast`, so casts are not an acceptance test.

Timing: wall 6m, active 6m, user 0s, wait 0s, blocked 0s | grill 3m, audit 1m (2 rounds), handoff 30s | tools 67 (23 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 157k | cost $4.02 opus-5-5
