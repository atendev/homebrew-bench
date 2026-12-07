---
id: 042
title: Refuse declared homebrew upcasts
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the refusal decided in [Declared homebrew upcasts](025-declared-homebrew-upcasts.md): a stat block cast that declares `slot_level` above a homebrew entry's `level` with `upcast: false` is refused before any fight runs.

## Notes

- Skills: `tdd`, `code-review`.
- **Rule.** Applies to any combatant, PC or monster, in any section, including casts inside multiattack steps and choice options, and refuses even when the entry has no `scaling` and no `upcast_clause`. It shares the predicate of `engine::check_homebrew_upcast`, the `--slot` check. SRD spells keep today's rule.
- **Where.** In `stat_block::check_cast_levels`, after the refusals of a cantrip that names a slot and of a slot below the spell's level, so a homebrew cantrip with a slot gets the cantrip message. It then runs in `bench schema validate --spell`, and through `check_live_casts` in `bench start` and `bench add`, and `bench batch` and the spell lift runner run it through `live::start`.
- **Message.** `<action>: a homebrew cast's slot level is above the spell's level with upcast false (<id> is level L, cast with a level N slot); set slot_level to L or null, or set upcast true on the cast`. Validate prefixes the path, as it does for the other cast-level refusals.
- **Tests.** A monster cast, a PC cast, a multiattack step cast and a choice option cast refused at start; `bench add`; `bench batch --spell`; `bench schema validate --spell`; an entry with no scaling still refused; `upcast: true` accepted; an SRD cast above its level with `upcast: false` not refused.
- **Docs.** Add one sentence to ADR 0022's Casting bullet: a stat block cast above a homebrew entry's level needs `upcast: true`, as `--slot` does. Add a line to `live-mode.md` step 2 about setting `upcast: true` when a homebrew cast's `slot_level` is above the entry's level, or start refuses it. Add a CHANGELOG entry and bump the engine version.
- **No regeneration.** A scan of committed data found no cast above its level with `upcast: false` and no homebrew entry, so no baseline needs regenerating. They go stale only by engine version.
- Decision report: [../assets/025-declared-homebrew-upcasts-report.md](../assets/025-declared-homebrew-upcasts-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/refuse-declared-homebrew-upcasts-auto`, wip commit `a467497`.

**Done.** Implementation, tests, docs, engine 0.1.50, baselines regenerated (each changed only its `engine_version` line). `nice -n 19 cargo test`: 674 passed, 0 failed, 1 ignored. The 4 new refusal tests failed before the fix.

**Audit: APPROVE, round 1.** claude (haiku) 8, gemini 10, gpt 10. No further rounds needed. One minor, claude only, declined: the CHANGELOG claim that an old save which took such a block through `bench add` no longer refolds has no test. Evidence: `fold` calls `apply` (`live.rs` around line 593), whose `Command::Add` arm runs `check_live_casts`; `replay` reports that error and `undo` returns it.

**Left, in order.**
1. Write `.plan/maps/spell-testing/assets/042-refuse-declared-homebrew-upcasts-report.md` (no unslop). Decisions, all by the implementer: predicate extracted as `SpellEffect::is_undeclared_upcast`, used by `--slot` and `check_cast_levels`; baselines regenerated despite the ticket's "no regeneration", because two CLI tests require the embedded engine version to match; the old-save refold break accepted and noted in CHANGELOG; the declined minor.
2. Replace the Resolution text, set `status: closed`, `claimed: false`, delete this section. Leave `map.md` alone.
3. Run the timing close (`wf-time.py close --slug spell-testing --ticket 042 --name 'Refuse declared homebrew upcasts' --ticket-file <this file>`), commit (no Co-Authored-By), push without force.
4. Open a PR against `wayfinder/spell-testing-master` and link it. No CI.
5. Return DONE. No surfaced tickets.

**Read first.** This ticket only.
