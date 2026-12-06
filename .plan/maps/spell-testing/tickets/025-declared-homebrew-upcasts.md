---
id: 025
title: Declared homebrew upcasts
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

A stat block cast may declare `slot_level` above a homebrew entry's level with `upcast: false`, and it runs scaled because only `--slot` checks the flag. Does `bench start` refuse it?

Decide:

- Whether `bench start` refuses a stat block cast that declares a higher slot on a spell with `upcast: false`, and with what message
- Whether SRD spells follow the same rule
- Whether anything already in the committed fixtures or baselines relies on the loophole

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Cast card](009-cast-card.md) and [Live start with homebrew spells](007-live-start-with-homebrew-spells.md) (engine 0.1.38 refuses `--slot` for monsters and needs `upcast: true` above a homebrew level).
- [ADR 0022](../../../../docs/adr/0022-live-spell-casts-reuse-bench-action.md).
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

Yes. A stat block cast that declares `slot_level` above a homebrew entry's `level` with `upcast: false` is refused before any fight runs, in every command that runs the cast-level check. SRD spells keep today's rule. Nothing committed relies on the loophole.

- **The rule.** Any combatant, PC or monster, in any section, including casts inside multiattack steps and choice options. It refuses even when the entry has no `scaling` and no `upcast_clause`, so the scaled cast would equal the base cast. It is the same predicate as `engine::check_homebrew_upcast`, the `--slot` check, so start, `--slot` and the cast card can't disagree. A clamp to the entry's level or a warning would give homebrew a default, which ADR 0021 forbids.
- **Where it runs.** In `stat_block::check_cast_levels`, after the refusals of a cantrip that names a slot and a slot below the spell's level, so a homebrew cantrip with a slot gets the cantrip message, never this one. That check walks every cast in an ability's effects, and it runs in `bench schema validate --spell`, and through `check_live_casts` in `bench start` and `bench add`. `bench batch` and the spell lift runner start every fight through `live::start`, so they run it too. `check_live_casts` alone would miss validate, where the agent checks a stat block before showing it to the user. The cast card needs no check of its own: with `--caster` it reads a running encounter, which start now refuses to hold such a cast, and without `--caster` it already notes that a homebrew spell casts above its level only from a cast with `upcast: true` (`cast_card.rs:193`).
- **Message.** It follows its neighbours in `check_cast_levels`: `<action>: a homebrew cast's slot level is above the spell's level with upcast false (<id> is level L, cast with a level N slot); set slot_level to L or null, or set upcast true on the cast`. Validate prefixes the path, as it does for the other cast-level refusals. "upcast false" and "set upcast true" match the `--slot` refusal, so the two read as one rule.
- **SRD spells.** No change. The flag is not enforced for SRD anywhere, since `check_homebrew_upcast` tests `spell.is_homebrew()` first (`engine.rs:391`) and nothing else reads `upcast`: ticket [Live start with homebrew spells](007-live-start-with-homebrew-spells.md) kept SRD's `--slot` rule, SRD higher-slot behaviour is curated in the effects file, and a unit test in `tactics.rs` casts Guiding Bolt at slot 2 with `upcast: false`. Enforcing it would change settled behaviour for no gain.
- **Committed data.** A scan of every JSON file under `data/` (fixtures, party, SRD, baselines) and the test fixtures found 726 casts at their own level with `upcast: false`, 60 with a null slot, one of a spell the effects file lacks (`fog-cloud`, null slot), and 26 above their level, all with `upcast: true` (the dragons' "level N version" casts and the party's Dominate Person and Dominate Monster). None sits above its level with `upcast: false`. No committed JSON file is a homebrew entry (none has `"source": "homebrew"`), so no homebrew level could be missed, and no cast object lacks the `upcast` key, which `effect::Cast` requires (no serde default). The homebrew entries built inline in Rust tests (`ember-bolt` and `spark-darts` at level 1, `cinder-wave` at level 2) are cast at their own level or with a null slot; only `cast_card.rs`'s upcast test asks for level 3, through `--slot`. `spell_lift.rs` builds tested casts with `upcast: cast_level > spell.level`, and none of those inputs are homebrew. Since the check only refuses, and no committed input trips it, no fight on committed inputs changes and no baseline needs regenerating; as with earlier refusal-only builds, they go stale only by engine version.
- **Skill.** `live-mode.md` step 2 tells the agent to set a monster's `slot_level` and says nothing about `upcast`, so following it can produce the refused shape. It gains one line: when a homebrew cast's `slot_level` is above the entry's level, set `upcast: true`, or start refuses it.
- **Docs.** ADR 0022's Casting bullet gains one sentence: a stat block cast above a homebrew entry's level needs `upcast: true`, as `--slot` does. No new ADR, since the rule is easy to reverse and follows from ADR 0022. No `CONTEXT.md` change, since the Upcast entry already covers the term.

Surfaced one build ticket, **Refuse declared homebrew upcasts** (task, AFK, blocked by nothing). Skills: `tdd`, `code-review`. Scope:

- The homebrew-only predicate in `check_cast_levels`, sharing `check_homebrew_upcast`'s condition, with the message above.
- Tests: a monster cast, a PC cast, a multiattack step cast and a choice option cast refused at start; `bench add`; `bench batch --spell`; `bench schema validate --spell`; an entry with no scaling still refused; `upcast: true` accepted; an SRD cast above its level with `upcast: false` not refused.
- The `live-mode.md` step 2 line, the ADR 0022 sentence, a CHANGELOG entry and an engine version bump. No baseline regeneration, since no committed input trips the check.

Decision report: [025-declared-homebrew-upcasts-report](../assets/025-declared-homebrew-upcasts-report.md).

## Handoff

Branch `t3/declared-homebrew-upcasts-auto-mode`, wip commit below. Context limit hit during council triage.

Done: grilling (2 rounds, sonnet subagent, Q1-Q10 settled; table in the report), Resolution written, council round 1 run, decision report drafted at `assets/025-declared-homebrew-upcasts-report.md`.

Council round 1 (full mode): claude 8 APPROVE (3 minors), gpt 10 APPROVE, gemini 6 DISAPPROVE.
Ledger:
1. gemini blocking: scan used SRD levels only, unknown spells lumped with null slots. Fixed: rescan (`assets/025-cast-scan.py`, run `python3 -I <it> <repo root>`) splits 60 null slot + 1 unknown (`fog-cloud`, null slot); no committed JSON is a homebrew entry.
2. gemini blocking: scan skipped casts without `upcast` key and Rust inline fixtures. Fixed: no cast lacks the key (`effect::Cast.upcast` has no serde default); inline homebrew test entries (ember-bolt, spark-darts L1, cinder-wave L2) are cast at own level or null slot.
3. gemini minor: cantrip ordering. Fixed: rule runs after the cantrip and below-level refusals.
4-6. claude minors (baseline sentence, cast card, SRD evidence): fixed.

Left, in order:
1. Council round 2: gemini (dissenter) with changed hunks and its rows 1-3; claude confirming (approval stale after fixes) with rows 4-6; gpt confirming. Last audit round: 1.
2. On APPROVE: update the report's Audit section, set ticket `status: closed`, `claimed: false`, delete this section, run the Timing close, commit, push, return DONE.

Read first: this ticket's Resolution, the report.
