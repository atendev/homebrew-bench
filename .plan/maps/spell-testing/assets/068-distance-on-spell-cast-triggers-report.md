# 068 Distance on spell-cast triggers: decision report

Grilling ticket, auto mode. Main thread wrote questions with recommendations; a sonnet grilling subagent answered in two rounds. Council audit: APPROVE in round 3 (claude 9, gemini 9, gpt 9), 0 minor problems declined.

## Facts used

- `ReactionTrigger::SpellCast { caster: SpellCaster::Enemy }` has no distance field (bench-core/src/effect.rs:12-26).
- `spell_cast_windows` opens one window per enemy of the caster that can react and has a ready spell-cast reaction (bench-core/src/engine.rs:1167-1192).
- `within_5_feet` reads engagement on either side (engine.rs:3067). ADR 0017: 5 feet or less is engaged, longer is anywhere; no reaction trigger reads it yet.
- ADR 0019 line 10 leaves sight unread on this trigger. SRD Counterspell's casting time is itself sight-gated (data/srd/2024/5e-SRD-Spells.json:2670).

## Decisions

| # | Question | Options | Choice | Who |
| --- | --- | --- | --- | --- |
| 1 | Does `spell_cast` gain a distance filter? | optional filter; no filter + known limit; refuse at intake | Optional filter, honored in live and batch | main thread, accepted by grilling subagent |
| 2 | Field shape | `within_feet: <int>`; enum `engaged\|any`; bool `engaged` | `within_feet`, copied from text; ≤5 engaged, longer anywhere; absent = anywhere; 0 refused at load | main thread; subagent added the 0 refusal |
| 3 | Measured from what? | caster to reactor; also target-relative | Caster to reactor only; target-relative and ally-cast shapes refused at intake | main thread, accepted |
| 4 | When read? | once at window listing; per answer | Once; window list fixed for the cast | main thread; claude seat made the live-mode case explicit |
| 5 | SRD Counterspell gets `within_feet: 60`? | no; yes | No now; a later ticket that reads long distances adds it to the three entries | main thread; gemini seat asked for the follow-up line |
| 6 | Policy and versions | no policy change; bump policy | Engine version moves; policy and fingerprints stay | main thread, accepted |
| 7 | Planner values engaging a caster for a 5-ft reaction? | no, known limit; add term | No, known limit | main thread, accepted |
| 8 | Same key on the hit trigger? | no; yes | No; `attack: melee` approximates | main thread, accepted |
| 9 | Delivery | one AFK build ticket; fold into 067 | One build ticket, blocked by nothing; adds window and loader tests | main thread; subagent added tests |
| R1 | Filter per option or per reactor? | per option; per reactor | Per option, before the ready-option check; 067's legality predicate needs no distance check | main thread; subagent withdrew its predicate note |
| R2 | Live-mode override? | none; new flag | None; engagement is the one position record for all rules | main thread; gemini seat corrected the ADR 0017 claim |
| R3 | Intake copy rule | copy N always; copy only ≤5 | Copy N always; "you can see within 5 feet" → 5; "adjacent"/"touching" → 5; no distance → key absent | main thread; subagent added the adjacent rule |
| R4 | 052 known limit | lift for caster distance; leave | Lifted for caster-to-reactor; target-relative stays stated; ADR 0019 and ADR 0017 lines updated by the build | main thread, accepted |

## Audit

- Round 1: claude APPROVE 8 (minor: read-once claim ignored live mode; fixed). gemini APPROVE 8 (minor: live override wrongly attributed to ADR 0017, fixed; "no data migration" overstated for SRD entries, fixed). gpt DISAPPROVE 7 (blocking: sight clause should be refused; rebutted with ADR 0019 line 10 and the sight-gated SRD Counterspell text).
- Round 2: gpt APPROVE 9, problem dropped.
- Round 3 (confirming): claude APPROVE 9, gemini APPROVE 9.
- Declined minor problems: none.

## Surfaced

- Build distance on spell-cast triggers | task (AFK) | blocked by none.
