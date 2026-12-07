---
id: 033
title: SRD area spells without an area shape
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

What should batch do with SRD spells that hit an area but carry no Area effect? Surfaced by [Target caps on non-attack spells](021-target-caps-on-non-attack-spells.md): fireball, lightning-bolt, shatter and burning-hands are plain saves, so batch reads them as single-target.

## Notes

- Skills: `domain-modeling`, `grilling`.
- These four stay uncapped in [Build spell target caps](031-build-spell-target-caps.md), so a cast takes every id passed, but batch passes one id, so their measured lift counts one creature per cast.
- The question is whether to give them an Area shape (which the effect vocabulary already has), another batch treatment, or to record them as a known limit. Any change would move the curve, the panel and the spell baseline.
- Decision report of the source ticket: [../assets/021-target-caps-on-non-attack-spells-report.md](../assets/021-target-caps-on-non-attack-spells-report.md).

## Resolution

Give the four entries Area effects with the shapes their SRD text names, so batch's existing area plan reaches several creatures. Their current shape is a data error. The effect vocabulary (ADR 0005) and the tactics area plan already handle 14 SRD area entries, so a second batch-only path or a recorded limit would leave the level 1 to 3 rows wrong for the most-used blast spells.

- **Scope.** Exactly fireball, lightning-bolt, shatter and burning-hands. Two scans of every effects-file entry against `data/srd/2024` text, one for "each creature in/within" and one for an "N-foot ... Cone/Line/Sphere/Cube/Cylinder/Emanation" shape noun, found no other entry with effects, area wording and no Area. Mass Cure Wounds picks up to six creatures, so it stays a counted heal under [Build spell target caps](031-build-spell-target-caps.md) (cap 6). Wall of Fire, Darkness, Aura of Life and Heroes' Feast are clause-only entries with empty effects, and modeling them is separate work.
- **Shapes.** fireball `sphere {radius: 20}` from `target_point`; shatter `sphere {radius: 10}` from `target_point`; burning-hands `cone {size: 15}` from `self_`; lightning-bolt `line {length: 100, width: 5}` from `self_`. `target_count` stays unset, like the other SRD areas, so the area plan's counts decide and live takes every id passed. The existing save becomes the Area's inner effect, and `scaling` keeps `effect_index: 0`, since `add_dice` recurses into an Area (`engine.rs:1222`), as on cone-of-cold and vitriolic-sphere. Tactics then sizes burning-hands and shatter small (2 targets), fireball medium (3) and lightning-bolt large (4); the medium and large areas can catch engaged allies (`tactics.rs:1203`).
- **Guard tests.** (1) A test-only read of `data/srd/2024/5e-SRD-Spells.json` fails when an effects-file entry has non-empty effects, no Area at any depth, and text saying "each creature in a/the ... <Cone|Line|Sphere|Cube|Cylinder|Emanation>". The phrase stays narrow, so clause-only entries and "Choose up to six creatures in" do not match. (2) A test pins the four shapes and origins above.
- **No policy or live change.** Area counts stay 2/3/4 and the tactics policy version does not move. The effects file is already a fingerprint input of the spell panel and the spell baseline (`effects` in both files' fingerprints). The curve's fingerprints have no `effects` key, so the `ENGINE_VERSION` bump is what marks the curve stale. Retuning the counts for long Lines would be its own ticket if lift results call for it. Live casts resolve an Area against every id passed, as today, and the cast card prints the shape, since it lists each effect as JSON (`cast_card.rs:300`).
- **Regeneration.** The standard caster archetypes cast burning-hands, fireball and lightning-bolt, so the same build regenerates the curve, then the spell panel, then the spell baseline (`--threads 4`), bumps `ENGINE_VERSION` and CHANGELOG, and records the moved curve cells and the four spells' new lift in its resolution, as [Disintegrate damage on a successful save](019-disintegrate-damage-on-a-successful-save.md) did.
- **Records.** No ADR: it is a cheap-to-reverse data correction with no real trade-off. No CONTEXT.md change. The build adds one line to `.agents/skills/homebrew-bench/references/spell-intake.md`: a spell whose text puts each creature in a shaped area gets an Area effect, copying the shape of fireball or cone-of-cold from its cast card. Intake already tells the agent to copy a similar SRD spell's shape from its cast card (`spell-intake.md:22`), and copying fireball used to copy the error.
- **Surfaced ticket.** Build SRD area shapes (task, AFK, blocked by none). Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`. It does not wait on Build spell target caps or [Batch targets up to a spell's cap](032-batch-targets-up-to-a-spells-cap.md). That build leaves these four uncapped, and its rule that an entry with an Area takes no spell-level cap agrees. Whichever regenerating build lands second rebases and regenerates the baselines on top of the other.

Decided in auto mode: the main thread asked and a grilling subagent answered, accepting every recommendation over two rounds.

## Handoff

- Branch `t3/srd-area-spells-auto-mode`; SHA in the `wip:` commit that adds this section.
- Done: grilling (auto mode, sonnet subagent accepted Q1 to Q8 over two rounds); Resolution written above; decision report drafted at `../assets/033-srd-area-spells-without-an-area-shape-report.md` with an `AUDIT_PLACEHOLDER` under `## Audit`.
- Council round 1 (last round used: 1): claude APPROVE 8, gemini APPROVE 8, gpt APPROVE 9. Ledger:
  - claude 1, minor, cast card prints the shape: rebutted and cited (`cast_card.rs:300` lists each effect as JSON).
  - gemini 1, minor, scope scan only used "each creature in": fixed, the second shape-noun scan is now named.
  - gemini 2, minor, vitriolic-sphere citation and allies only on fireball: fixed, `engine.rs:1222` cited and medium/large allies noted.
  - gemini 3, minor, fingerprint/cast card/intake claims unbacked: fixed with citations. Found while fixing: `curve.json` fingerprints have no `effects` key, so the `ENGINE_VERSION` bump is what marks the curve stale (now stated).
  - gemini 4, minor, build skills missing: fixed, all four listed.
- Left, in order: (1) the fixes made round 1 approvals stale, so run a confirming round 2 with all three seats on the changed Resolution hunks (`git diff HEAD~1 -- <ticket>` minus this section) plus each seat's own ledger rows; (2) on APPROVE, fill the report's Audit section (rounds, scores, rebutted and fixed items, nothing declined) and update its surfaced-ticket skills to the four; (3) Timing close, set `status: closed`, `claimed: false`, delete this section, commit, push, and open a PR against `wayfinder/spell-testing-master`.
- Read first: this ticket, then the report.
