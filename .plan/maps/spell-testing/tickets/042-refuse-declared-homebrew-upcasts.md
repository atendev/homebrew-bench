---
id: 042
title: Refuse declared homebrew upcasts
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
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

Built as decided; merged as engine 0.1.51. A stat block cast with `upcast: false` and a `slot_level` above a homebrew entry's `level` is refused in `stat_block::check_cast_levels`, so `bench start`, `bench add`, `bench batch` and `bench schema validate --spell` all refuse it before any fight. The condition is `SpellEffect::is_undeclared_upcast`, shared with the `--slot` check. SRD casts keep their old rule.

The curve, spell panel and spell lift baselines were regenerated despite the Notes, because two CLI tests require their engine version to match; only that line changed. A saved encounter that took such a block through `bench add` no longer refolds, which the CHANGELOG states.

Decision report: [../assets/042-refuse-declared-homebrew-upcasts-report.md](../assets/042-refuse-declared-homebrew-upcasts-report.md).

Timing: wall 50m, active 49m, user 0s, wait 47s, blocked 0s | implement 47m, audit 1m (1 round) | tools 72 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 156k | cost $1.86 sonnet-5-5 + $0.01 haiku-5-5
