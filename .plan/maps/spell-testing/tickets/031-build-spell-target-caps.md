---
id: 031
title: Build spell target caps
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the spell-level target caps decided in [Target caps on non-attack spells](021-target-caps-on-non-attack-spells.md): an optional `target_count` on spell entries, enforced by the engine on every cast path.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Field.** Optional spell-level `target_count: N`, N at least 1 or the entry fails to parse. It caps the effects that take every id passed (SavingThrow, Damage, Condition, Heal, ForcedMove, CounterSpell, TimedModifier on a target, a Teleport of a target, and TempHp when ids are passed). Attack and Area keep their own counts. The parse checks every cast level from the spell's level to 9 through `engine::cast_effects`: a cap below some Attack count at any of those levels fails to parse, and an entry with an Area effect takes no spell-level cap. The effect vocabulary does not change (ADR 0005).
- **Absent cap.** No `target_count` means every id passed is taken, as today. The cast card keeps "takes 1 or more target ids" for those entries.
- **Refusal.** The engine's cast path refuses a cast whose id count is outside 1 to the cap at its cast level, on live `bench action`, batch swaps and any stat block action that casts. The error uses the cast card's sentence ("casts bless at level 1, which takes 1 to 3 target ids; 4 given"). Nothing resolves and no slot is spent. In batch it is an error, never a silent skip. Only the spell-level cap is new: Attack and Area counts keep today's rules. On a capped entry, `TargetCount::of` takes the cap as its max and 1 as its min, even for a TempHp-only or empty-effects entry. The card reads "takes 1 to N target ids", or "takes 1 target id" when N is 1. The cap counts the ids passed, never the caster.
- **Upcast.** `extra_targets` on an effect with no count of its own raises the cap by `count` per slot above the spell's level. An entry may hold at most one scaling rule with `extra_targets` on an open effect, so a second one fails to parse. `extra_targets` on an open effect with no `target_count` fails to parse and names the missing field. On Attack or Area it still raises that effect's own count. Cantrips get no target scaling. The card and the refusal both read the cap through `engine::cast_effects` at the level `engine::cast_level` gives.
- **SRD backfill.** Every SRD entry whose rules text names a creature count gets a cap read from `data/srd/2024` text: the nine entries with documentary `extra_targets` (bane, bless, charm-person, command, hold-person, invisibility, charm-monster, hold-monster, and chain-lightning at 4), plus counted spells with open effects such as cure-wounds, healing-word, mass-healing-word, mass-cure-wounds, prayer-of-healing and haste. Magic Missile gets a cap of 1, because the engine applies every dart to every id. The split stays an agent clause: cast at one target and apply the other darts by hand with `bench override` and a reason (ADR 0006). Fireball, lightning-bolt, shatter and burning-hands stay uncapped.
- **Homebrew.** Intake writes `target_count` whenever the pasted text names a count, and flags it when inferred. A homebrew file with no cap keeps working, except one with `extra_targets` on an open effect and no cap, which now fails with a message naming the field.
- **Declined minor points, to carry into the build.** (1) An Attack in a mixed entry hits only the first N ids by the existing first-N order, where N is the Attack's own count, and the card states it ("takes 1 to 3 target ids; the attack hits the first 1"). (2) ADR 0023 must say TempHp's caster fallback (no ids passed, so it lands on the caster) cannot run on a capped entry, because a capped cast needs at least 1 id. (3) The Magic Missile override clause must also remove the moved darts' damage from the cast target, not only apply it to the others.
- **Fingerprints and version.** The backfill edits `effects.json`, so the `effects` fingerprint in `spell-lift.json` moves. Bump `ENGINE_VERSION`, which moves the `engine_version` fingerprint in `spell-lift.json` and `curve.json`. Regenerate the spell baseline with `--threads 4` or lower and assert that every measured row's numbers match the old file, which doubles as the proof that batch did not move. The curve reports itself stale until its next regeneration.
- **Docs.** New ADR 0023 records spell-level target caps and amends ADR 0022's Targets bullet. The cast card, `spell-intake.md` and the live-mode guide stop saying the agent enforces "up to three". Add a CHANGELOG entry.
- Decision report: [../assets/021-target-caps-on-non-attack-spells-report.md](../assets/021-target-caps-on-non-attack-spells-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/spell-target-caps-031-b` (from 3973971). Audit rounds used: 0.

Done: field, parse rules, refusal, card count and mixed-attack note; 50 SRD caps checked against SRD text; Magic Missile clause; tests in spell.rs, cast_card.rs, engine.rs (all 22 cap tests pass). Left party stat blocks' dart clause and scripts/scaffold-spells.py alone.

Left, in order:
1. `cargo test --no-fail-fast` had these failures before the test-fixture fix. Still to fix:
   - cast_card `caster_numbers_come_from_the_stat_block_and_spent_slots` (magic-missile now "takes 1 target id").
   - engine `hold_monster_at_level_6_resolves_against_every_target` (check its id count against the cap) and `a_top_level_target_modifier_with_no_target_is_refused` (probably the cap refusal now fires first).
   - party `committed_blocks_match_generator_output`: likely the Magic Missile clause is copied into party blocks. Decide: regenerate blocks (moves party/panel fingerprints) or put the split text so blocks don't change.
   - spell_baseline unit tests, calibration (panel, baseline) and cli `baseline_check_with_spells...`: stale fingerprints; fixed by step 3.
2. Add tests: batch `execute` returns Err for an over-cap plan (batch.rs ~2254 has helpers); CLI live `bench action` over cap, slot unspent.
3. ENGINE_VERSION 0.1.49 (Cargo.toml), regenerate panel if stale, spell baseline `--threads 4`, assert measured rows unchanged against `git show 3973971:data/baseline/spell-lift.json`.
4. ADR 0023 (amends 0022 Targets; TempHp caster fallback can't run when capped), spell-intake.md, live guide, CONTEXT.md, CHANGELOG.
5. Council audit, report, timing close, push. Open a PR only if the repo uses them, base `wayfinder/spell-testing-master`.

Shell guard held a bulk JSON edit once; it needed AskUserQuestion.

Read first: this ticket, `git diff 82caf54 --stat`.
