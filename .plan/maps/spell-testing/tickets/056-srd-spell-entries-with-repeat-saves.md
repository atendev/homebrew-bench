---
id: 056
title: SRD spell entries with repeat saves
type: grilling
mode: HITL
status: open
blocked_by: [053, 054, 055]
claimed: true
---

## Question

Which SRD spell entries should move their repeat save from an agent clause to `until_save`?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md). Hold Person, Hold Monster, Slow and Sunburst put their repeat save in an agent clause today.
- Decision report of the source ticket: [../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md](../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md).

## Resolution

Resolved in auto mode. The main thread wrote the questions, and a grilling subagent (sonnet) decided them over two rounds. Hold Person, Hold Monster, Slow and Sunburst move their repeat save to `until_save`. Every other repeat-save clause stays an agent clause, and Polymorph's clause, which the SRD text does not support, is deleted. Decision report: [../assets/056-srd-spell-entries-with-repeat-saves-report.md](../assets/056-srd-spell-entries-with-repeat-saves-report.md).

**Facts the decisions rest on.** Ten entries in `data/spells/effects.json` have an agent clause that mentions a repeat save. The SRD 5.2.1 text (`data/srd/2024/5e-SRD-Spells.json`) gives four of them an end-of-turn save that ends the spell or the condition on a success, with a modeled effect to carry it: `hold-person` and `hold-monster` (paralyzed, `concentration`, WIS), `slow` (four timed modifiers in a 40-foot cube, all `concentration` and `source_ability: slow`, WIS) and `sunburst` (blinded, `minutes: 1`, CON, not a concentration spell). Slow's third clause tells the live agent to remove the four modifiers by hand. `fear` repeats only out of line of sight, `dominate-person` and `dominate-monster` repeat on damage, and `befuddlement` repeats every 30 days on an effect that is not modeled. `power-word-stun` has `effects: []`, and its stun depends on a 150 HP threshold outside the vocabulary. `polymorph` has `effects: []` and a clause "Target repeats the save at the end of each of its turns", but the SRD 5.2.1 Polymorph text has no repeat save. A `dc`-less `until_save` that is a direct element of a save's `on_failure` takes the landing save's DC (`bind_repeat_dc`, `engine.rs:2501`, after `dc: 0` becomes the caster's DC at `engine.rs:1640`). The load walk passes through an Area to its save (`effect.rs:733`). With `settings.end_of_turn_repeat_saves` the save rolls at the end of the bearer's own turn, including the turn the effect landed in, which matches the SRD's "at the end of each of its turns". The `concentration` flag on `until_save` is decided ("Durations that end on concentration loss or a repeat save") but not built. The spell panel and spell baseline fingerprint the effects file. The curve does not, so only an `ENGINE_VERSION` bump marks it stale. The standard party casters cast `hold-person`, `polymorph`, `hold-monster`, `sunburst` and `power-word-stun` from the effects file.

**Decisions.**

1. **Which entries convert.** `hold-person`, `hold-monster`, `slow` and `sunburst`. The others keep their agent clause: `fear` (line of sight), `dominate-person` and `dominate-monster` (on damage) and `befuddlement` (30 days, effect unmodeled) use triggers `until_save` cannot express, and `power-word-stun` has no modeled effect to give a duration. Reason: the four have the exact rule `until_save` models.
2. **Durations.** Hold Person and Hold Monster: paralyzed gets `{"until_save": {"ability": "wis", "concentration": true}}`. Slow: all four modifiers get `{"until_save": {"ability": "wis", "concentration": true}}`. They share source, `source_ability`, ability and DC, so one roll ends all four, as "the spell ends for that target" says. Sunburst: blinded gets `{"until_save": {"ability": "con"}}` with no `concentration` flag, replacing `minutes: 1`. No entry writes a `dc`, so each takes its landing save's DC. Reason: keeping `minutes: 1` on Sunburst would drop the save the SRD gives it.
3. **The 1-minute cap is dropped.** `until_save` has no round cap. Hold Person, Hold Monster and Slow already ignore it under `concentration` and now end on a save or when concentration ends, with no 10-round cutoff. Sunburst's blindness is no longer capped at 10 rounds. That cap would only matter after ten failed saves in a row (0.65^10, about 1.3%, at a 65% fail chance). The CHANGELOG says so. Reason: a combined "save or N rounds" duration is new vocabulary for a rare case.
4. **Agent clauses.** Delete the repeat-save clause of each converted entry: Hold Person's second, Hold Monster's only, Slow's third and Sunburst's only. Keep every other clause. Hold Monster and Sunburst lose the `agent_clauses` key, as 18 entries already have none (`spell.rs:132` defaults it and skips it when empty). Reason: if Slow's clause stayed, the live agent would remove modifiers the engine has already removed.
5. **`repeat_saves` off.** No gate and no refusal. Only encounters saved before that setting existed run with it off: `bench start` (`bench/src/main.rs:658`) and batch (`batch.rs:816`) always set it, and it defaults off only when an old save loads (`encounter.rs:276-281`). Every cast in such an encounter, including a new cast of a converted spell, takes the legacy path, which does not check when an instance was created. There a converted instance rolls the legacy DC 10 save, for conditions only (`process_repeat_saves`, `engine.rs:2546`: the legacy path walks conditions and calls `roll_repeat_save` with `Some(10)`). The two settings are independent, so that roll comes at the end of the bearer's turn when `settings.end_of_turn_repeat_saves` is on and at its start when it is off. Slow's modifiers never roll and end only on concentration loss, as they do today. Sunburst's blindness rolls DC 10 instead of lasting 10 rounds. Those saves still load, because the tamper check reads the stored hash, not a refold. `bench replay` already warns that a different engine version may diverge. Reason: this matches the Sleep and SRD area-shape changes. A refusal would stop old encounters from casting Hold Person at all, and reading the old duration would need a second copy of each entry.
6. **Polymorph.** Delete its repeat-save clause in the same build. Reason: the SRD text has no such rule, and the line sits in the file this build edits. With `effects: []`, only the live agent's casts change, but the edit still changes the effects fingerprint.
7. **Timing.** No timing work. The engine's end-of-turn roll already matches the SRD, and "Build repeat save timing" owns and tests it.
8. **Guard test.** Add one SRD-text scan test over the 2024 spell JSON. Each effects entry whose SRD description gives an "at the end of each of its turns" repeat save that ends the spell or condition on a success must hold an `until_save`, or appear on a named exception list with a reason. The list covers `power-word-stun` (effect unmodeled), plus `fear`, `dominate-person`, `dominate-monster` and `befuddlement` (other triggers) if the scan pattern catches them. The test also asserts:
   - no agent clause of a converted entry, or of `polymorph`, mentions a repeat save;
   - the three concentration entries carry `concentration: true` and Sunburst does not;
   - one successful save clears all four of Slow's modifiers.
9. **Build slice.** Add a new build ticket, "Build SRD repeat-save entries", blocked by "Build concentration-tied repeat saves", because the flag must exist before these entries can load. It takes no policy version, no settings flag and no ADR. Other builds that regenerate baselines do not block it. Whichever lands second rebases and regenerates.

**Build notes for "Build SRD repeat-save entries".**

- Skills: `tdd`, `domain-modeling`, `code-review`.
- Edit the four entries and Polymorph's clauses in `data/spells/effects.json` as decisions 2, 4 and 6 say. Keep each entry's `concentration` field as it is: `true` for the three tied spells and `false` for Sunburst.
- Tests:
  - the scan test from decision 8;
  - the four entries load and cast. A cast of Hold Person binds the caster's DC into the paralyzed instance. The instance ends on a successful end-of-turn WIS save, or when the caster's concentration ends;
  - a Slow target clears all four modifiers on one successful save;
  - Sunburst's blindness ends on a successful CON save, and nothing ties it to concentration.
- Bump `ENGINE_VERSION` first, so the regenerated files carry the new version. Then regenerate the curve, the spell panel and the spell baseline, in that order, with `nice -n 19` and `--threads 4` or lower. Diff every cell. Add a CHANGELOG entry that names the four conversions, the dropped 1-minute cap and the Polymorph clause fix. Record the moved curve cells and the new lift for the four spells in the resolution. Hold Monster is `never_cast` today, so record its status rather than a number.
- Forecast: lift for Hold Person, Slow and Sunburst drops, because their effects now end early. Curve cells move wherever the party casters cast Hold Person, Hold Monster or Sunburst. Polymorph's batch results do not change, but its fingerprint does.
- Docs: none beyond the CHANGELOG. The spell-intake line on `until_save` with `concentration: true` belongs to "Build concentration-tied repeat saves".

## Handoff

- Branch `t3/srd-spell-repeat-saves-auto`; SHA in the `wip:` commit that adds this section.
- Done: grilling closed after two rounds (sonnet subagent, all recommendations accepted with tightenings). The Resolution above is the full draft. The decision report draft is at `../assets/056-srd-spell-entries-with-repeat-saves-report.md`; its `## Audit` section is still empty. Status stays open and claimed.
- Council round 1 (full mode, all three seats): claude APPROVE 8, gemini APPROVE 8, gpt DISAPPROVE 7. Ledger:
  1. gpt, blocking: decision 5 said the legacy roll is at turn start, but `end_of_turn_repeat_saves` is independent of `repeat_saves`. Fixed: decision 5 now names both hooks and cites `engine.rs:2546`.
  2. claude, minor: decision 5's legacy claims were unverified. Fixed with the same citation.
  3. claude, minor: "about 1%" should be 0.65^10, about 1.3%. Fixed.
  4. gemini, minor: bump ENGINE_VERSION before regenerating. Fixed in the build notes.
- Left, in order: run council round 2. Give gpt its row 1 and the changed hunks. Confirming round for claude (rows 2 and 3) and gemini (row 4), whose approvals predate the fixes. Next round number is 2. Then fill the report's `## Audit` section, commit, push, run the Timing close, set `status: closed` and `claimed: false`, delete this section, commit and push. Return DONE with the Decisions line and Surfaced: "Build SRD repeat-save entries | task | Build concentration-tied repeat saves".
- Read first: this ticket's Resolution, the report draft, and `git diff HEAD~1` for the fixed hunks.
