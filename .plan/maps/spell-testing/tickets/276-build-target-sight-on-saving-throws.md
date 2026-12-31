---
id: 276
title: Build target sight on saving throws
type: task
mode: AFK
blocked_by: [266]
assets: [../assets/276-build-target-sight-on-saving-throws-report.md]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T05:19:49Z
---

## Question

Build the `target_sees` key and the Unconscious ruling as [272](272-effects-only-on-a-creature-that-can-see-them.md) decided, with the tests it lists. No shipped entry changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [272](272-effects-only-on-a-creature-that-can-see-them.md), "Tickets to add" item 1 (report: ../assets/272-effects-only-on-a-creature-that-can-see-them-report.md).
- No regen.

## Answer

**Built as [272](272-effects-only-on-a-creature-that-can-see-them.md) decided.** A saving throw can say `target_sees: "user"` or `"effect"`, and a creature that can't see is skipped with no roll, damage or immunity. No shipped entry has the key, and no table moved.

- **Check.** `target_blind_reason` in `bench-core/src/engine/sight.rs`. `rules::save_skip` returns why a save skips, for the engine, the planner, the live refusal and the cast card. `SaveSource` carries the encounter state.
- **Unconscious.** An Unconscious or downed creature never sees, for the key and for a trait aura's `needs_sight`. The aura half is the new `UnawareTargets` rules vintage, with no epoch.
- **Live mode.** `bench action` and a direct legendary action refuse when every named target would be skipped and at least one for sight, naming each reason. A reaction only skips.
- **Loader.** A trait aura's own save refuses `target_sees: "user"`.
- **Shown.** The cast card says what a target must see and, with `--caster`, who can't.
- **Docs.** The three skill references and ADR 0005, 0017, 0025 and 0035.
- **Proof.** Workspace tests pass; `bench baseline status --spells` shows 0 stale rows; `bench baseline verify --sample 40 --threads 4` reproduced 120 of 120 rows; a live fight on the built binary refused a gaze in darkness and replayed. No test is over 10 s.
- **Excluded.** The `ShippedSight` step for SRD spell entries, which is [268](268-set-must-see-on-the-shipped-spells.md)'s.

Report: [276 report](../assets/276-build-target-sight-on-saving-throws-report.md).

