# Decision report: SRD area spells without an area shape

Ticket: [SRD area spells without an area shape](../tickets/033-srd-area-spells-without-an-area-shape.md) (grilling, auto mode). Gate used: the wayfinder-runner council audit; the repo's AGENTS.md defines no ticket loop.

## Facts found

- Fireball, lightning-bolt, shatter and burning-hands in `data/spells/effects.json` are bare `saving_throw` effects. 14 other SRD entries wrap their save in an `area` effect (cone-of-cold, vitriolic-sphere, sunburst and others), all with `target_count` unset.
- Tactics finds an Area through a Cast (`tactics.rs:1863` `area_of`) and plans it with `area_plan` (`tactics.rs:1174`): size class from feet (`tactics.rs:1964`), assumed counts small 2 / medium 3 / large 4 (`tactics.rs:82`), engaged allies caught for medium and large. `prose_area` (`tactics.rs:1873`) reads monster ability text only; spell entries have no description.
- The engine resolves an Area against its `target_count` or every id passed (`engine.rs:790`). `add_dice` recurses into an Area (`engine.rs:1222`), so `extra_dice` scaling at `effect_index: 0` still reaches the inner save.
- A scan of all 94 effects-file entries against `data/srd/2024/5e-SRD-Spells.json` text for "each creature in/within" found only these four with effects and no Area, plus wall-of-fire, which has empty effects. Mass Cure Wounds reads "Choose up to six creatures in", a counted heal.
- The standard caster archetypes (`data/party/standard/standard-caster-*.json`) cast burning-hands, fireball and lightning-bolt, so the curve, the spell panel and the spell baseline all move.

## Decisions

Each decision was asked by the main thread and answered by the grilling subagent (sonnet), which accepted every recommendation.

| # | Question | Options | Choice | Reason |
|---|---|---|---|---|
| Q1 | Treatment | A: Area effects from SRD text / B: batch-only treatment (prose reader or count hint) / C: record a known limit | A | The vocabulary and area plan exist and 14 entries use them; the four are mis-modeled data. B adds a second path for one fact; C leaves the level 1 to 3 rows wrong. |
| Q2 | Scope | A: exactly the four / B: also mass-cure-wounds / C: also wall-of-fire or darkness | A | Mass Cure Wounds is a counted heal (cap 6 in Build spell target caps) and heals use heal plans. Clause-only entries model nothing today. |
| Q3 | Shapes | as written / other | as written | fireball sphere r20 `target_point`; shatter sphere r10 `target_point`; burning-hands cone 15 `self_`; lightning-bolt line 100x5 `self_`; `target_count` unset; save moves inside the Area, `scaling` keeps `effect_index: 0`. Sizes: small, small, medium, large. |
| Q4 | Guard test | A: SRD-text scan test / B: pin the four shapes / C: both | C | A catches the next entry written this way; B stops a silent shrink. The SRD read is test-only and the phrase stays narrow. |
| Q5 | Regeneration | A: same build regenerates curve, panel, spell baseline / B: separate regeneration ticket / C: spell baseline only | A | Fingerprints mark all three stale at once; splitting leaves master stale. Follows the Disintegrate precedent. |
| Q6 | Policy and live | A: no policy or live change / B: retune area counts for long Lines | A | A data fix. Counts are shared by every area spell and monster ability; retune in its own ticket if lift results call for it. |
| Q7 | Records | A: no ADR, no CONTEXT.md change, one intake line in the build / B: intake line in a separate skill ticket / C: no docs change | A | A cheap-to-reverse data correction fails the ADR test. Intake copies SRD shapes, and copying fireball used to copy the error. |
| Q8 | Tickets and sequencing | A: one build ticket, blocked by none / B: block on the target-cap builds | A | Build spell target caps leaves these four uncapped and agrees that an Area entry takes no spell-level cap. Whichever regenerating build lands second regenerates on top. |

## Surfaced ticket

- Build SRD area shapes (task, AFK, blocked by none). Skills: `tdd`, `code-review`. Scope as in the ticket's Resolution: the four Area entries, both guard tests, curve then panel then spell baseline regenerated with `--threads 4`, `ENGINE_VERSION` and CHANGELOG bumped, one line in `spell-intake.md`, moved cells and the four spells' new lift recorded.

## Audit

AUDIT_PLACEHOLDER
