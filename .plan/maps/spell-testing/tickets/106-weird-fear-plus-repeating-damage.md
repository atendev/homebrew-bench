---
id: 106
title: Weird fear plus repeating damage
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Is damage on a failed repeat save, tied to the fear effect, worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [077 Build plain save-damage spells](077-build-plain-save-damage-spells.md) (report: ../assets/077-build-plain-save-damage-spells-report.md, Surfaced). Weird was left out of the eight modelled spells because the vocabulary cannot express it; a test pins its absence.

## Resolution

Yes, add it. The effect vocabulary gains **repeat-save damage**: a `repeat_damage: [Damage]` key on a saving throw. A creature that carries the until-save effects that save landed takes this damage each time its repeat save fails. Resolved in auto mode, with two grilling rounds. Report: [../assets/106-weird-fear-plus-repeating-damage-report.md](../assets/106-weird-fear-plus-repeating-damage-report.md).

**Why.** Three SRD spells need it: Weird (9th), Phantasmal Killer (4th, ticket 115) and Conjure Elemental (5th, whose build ticket waits on this one). Homebrew uses the same shape often. Most of Phantasmal Killer's value is its repeat damage. An agent clause would skip that damage, and folding expected dice into the landing damage would misprice it, which is wrong for a tool whose job is valuing spells.

**Shape.**
- `saving_throw.repeat_damage`: a non-empty list of `Damage`, with the same fields as `damage`. It holds damage only, no general Effect list (ADR 0005 stays closed). The name avoids `on_repeat_failure` because that would read like the Effect list `on_failure`.
- It sits on the saving throw, not on a duration, condition, modifier or a new effect variant. The save owns the damage, and it is written once even when the save lands several grouped instances (Phantasmal Killer lands two modifiers). It works unchanged inside an Area or a Zone. A key on each instance would double the damage or need a refusal rule. A new variant would repeat the duration and add a new kind of instance to bearer state.
- The landing `damage` may be empty. A homebrew "Wisdom save or Frightened, then 2d6 on each failed repeat save" is valid.

**Loader rules.** It refuses `repeat_damage` when:
- the list is empty;
- the save's `on_failure` holds no direct element with an `until_save` duration and no written `dc`;
- the direct `until_save` elements do not all name one save ability and one non-empty `source_ability`, or any of them writes its own `dc`. Every such element must take the save's DC, so they form exactly one roll group, and a written `dc` cannot split them into two groups that would each deal the damage.

The old `SavingThrow.repeat_save` field is never read by the engine. It stays, with a doc comment that says so and that names `until_save` plus `repeat_damage` as the way to express this. The spell loader refuses a non-null `repeat_save` in a spell entry. The 124 `null`s in the monster fixtures are left alone.

**Engine.**
- When the save lands its `until_save` effects, the engine resolves the dice at cast, with upcast included, and stores that list on each instance. A zone stores it again each time its save lands.
- At the existing repeat-save moment (end of the bearer's turn under `settings.end_of_turn_repeat_saves`), the groups roll as they do today. First every group rolls, then the saved instances end. Each failed group that holds repeat damage then deals it once, not once per member, in group order. Damage goes through the ordinary damage path: resistances, concentration checks, `ends_on_damage`, and death, with the source credited even if it is dead. Each failed group logs one `repeat_damage` event after its `repeat_save` event.
- A down bearer rolls nothing and takes nothing. A bearer that drops from one group's damage takes nothing from later groups.
- No per-instance timing. Conjure Elemental's start-of-turn repeat save stays at the end of the turn, as 054 decided, and its entry records that in an agent clause.
- No new settings flag. With `settings.repeat_saves` off, the damage follows whatever rolls: a condition group at DC 10, and never a modifier-only group, which does not roll. The ADR says so.
- Live mode: the repeat damage dice get the same player-dice treatment as the spell's landing damage, decided by the source's side, not the bearer's. No pending prompt is added.
- Repeat damage is ordinary damage. If Hideous Laughter damage-triggered repeat save (122) lands first, this damage triggers it through the same path. Neither ticket blocks the other.

**Upcast.** `extra_dice` also adds its dice to the `repeat_damage` entry of the matching type (else the first) when that entry's die size matches. If the sizes differ, it reaches only the landing damage. Phantasmal Killer (d10) and Conjure Elemental (d8) scale both stages. Per-stage scaling targets wait until a spell needs them.

**Batch planner.** Per target that fails the landing save, the expected value is average repeat damage × Σ_{k=1..H} p^k. Here p is that target's chance to fail the repeat save against the stored DC with its real save bonus, and H is the existing buff horizon in rounds. A concentration-tied group also multiplies by the chance that concentration holds. The policy version bumps, and so does `engine_version`.

**Entries.**
- Weird: area sphere 30, origin `target_point`. Wisdom save, dc 0, 10d10 psychic (magical), `half_on_success`. `on_failure`: Frightened, `until_save {wis, concentration: true}`, `source_ability: "weird"`. `repeat_damage`: 5d10 psychic. Agent clauses cover "creatures of your choice" and Frightened's movement wording, as Fear's do. The build checks whether the batch area pick can catch the caster's allies. If it can, the build notes that in the clause and surfaces a ticket.
- Phantasmal Killer: Wisdom save, 4d10 psychic, `half_on_success`. `on_failure`: disadvantage on `attack_rolls` and on `ability_checks`, both `until_save {wis, concentration: true}` with `source_ability: "phantasmal-killer"`. `repeat_damage`: 4d10 psychic. Upcast `extra_dice` 1d10.

**Build tickets and blocking links.** This child does not edit map.md or create ticket files. The wayfinder-master creates these tickets, numbers them (the next free numbers in this map) and writes the `blocked_by` links listed here.
1. **Build repeat-save damage**: task, AFK. Blocked by: none (058, 054 and 057, which it builds on, are closed). Covers the vocabulary, loader, engine, live and planner rules above, an ADR 0005 subsection, and the CONTEXT term "Repeat-save damage". It adds no entries. Only `engine_version` and the policy move, so there is no regen. Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
2. **Build Weird and Phantasmal Killer entries**: task, AFK, regen ticket. Blocked by: *Build repeat-save damage*. It adds both entries and removes the absence pins in `bench-core/src/spell.rs:987-992` (077) and 078's test, then regenerates the spell baseline once.
3. Existing ticket changes:
   - *Build Conjure Elemental* (096's build 4) gains a blocking link to *Build repeat-save damage* in place of 106. It can join ticket 2's regen if it is ready by then.
   - *Phantasmal Killer repeating damage* (115) asks the same question, so this resolution answers it. Close it as covered, with a pointer here.

**Evidence for the `repeat_save` claim.** `grep -rnE '\.repeat_save\b|repeat_save:|"repeat_save"' --include=*.rs` (leaving out the `repeat_save` event kind) finds the field declared at `bench-core/src/effect.rs:264`, built as `None` at `engine.rs:4913`, `engine.rs:6321` and `engine/tests/escape.rs:118`, and written as `null` in the `tactics.rs:3216` and `tactics.rs:3506` test JSON. Nothing reads `.repeat_save`. In data, `grep -rhoE '"repeat_save": *[^,}]{0,20}' data` finds 124 occurrences, all `null`.

Timing: wall 12m, active 7m, user 0s, wait 4m, blocked 0s | grill 3m, audit 7m (3 rounds) | tools 74 (11 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 143k | cost $3.08 opus-5-5 + $0.02 haiku-5-5 + $0.13 sonnet-5-5
