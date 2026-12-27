# 084 Build zones: decision report

Branch `t3/build-zones-auto-mode-6` (from `3ad28ad`, handoff 3). Source decision: ticket 080. No decision re-opened. Council: auto, two-seat (claude haiku, gemini). The gpt seat sat out: Copilot had 18 credits, under the 20 floor.

## Decisions made while finishing

1. **JSON schema regen.** Options: commit generated schema files, or rely on the derived schema. Choice: nothing to regenerate. `bench schema spell` and `bench schema monster` derive from `schemars` types and no schema file is committed; both print `ZoneEffect`. Made by the main thread.
2. **Engine version.** Options: bump 0.1.78 to 0.1.79, or stay. Choice: stay. No shipped entry uses a zone, no test needs a bump, and a bump would put baselines out of step when ticket 078 (the only regen ticket running) regenerates. Same precedent as escape by action. Main thread.
3. **ADR number.** 0025 was free (highest is 0024). Main thread.
4. **Cast card and pre-cast Zone arms** (left open by the handoff for the audit). Round 1, claude seat, blocking: a zone-only spell read as 0 targets, `rolls: none`, no damage, and a pre-cast zone roster was cut to 1. Fixed: placed zone takes an open roster, a `self_` aura takes none, `rolls`/`has_damage`/pre-cast `inner` read through the zone, `targets()` does not truncate a zone, and a `self_` zone counts as self-only for a pre-cast. Test added. Gemini raised the same gap (its problem 4), so two seats agreed.
5. **Concentration with a duration** (gemini, blocking). A zone with its own `duration` dropped concentration tracking. Choice: a concentration spell's zone always ends with concentration and also with its duration, as 080 says ("when concentration ends ... when its duration runs out"). The loader now refuses a zone duration that is not rounds, minutes, hours or days. ADR known limit reworded. Tests added.
6. **Loader recursion** (gemini, blocking). `check_zones` now also looks inside an attack's `on_hit` and a timed modifier's `on_end`. Test added for `on_hit`.
7. **Aura staleness** (gemini, blocking). `prune` now drops dead members and fill from every zone, not only placed ones, so a dead member frees its cap slot. The fill's melee test is symmetric and needs an active bearer-side creature. An aura whose bearer is gone from the combatant list ends. `open_first_turn` now ticks a source-counted zone. Tests added.

## Rebutted

- **Fill gate reads `any opponent band != far`** (claude, minor). 080 reads "the bearer's band to that opposing side", which is the nearest band to any opponent. Not changed. The seat dropped it in round 2.

## Declined minor problems (3)

- Forced move and teleport zone tests call `after_change` directly instead of through `resolve_effect` (gemini). The same hook is what `resolve_effect` calls (`engine.rs:802`, `:865`).
- `check_zones` accepts a zero-valued duration, which then ends at its first tick (gemini, round 2). Harmless and a one-seat minor; worth a loader check in a later pass.
- `pre_cast::targets()` does not short-circuit a `self_` zone as `declared()` does (gemini, round 2). `declared()` returns first with the caster, so `targets()` is never asked.

## Audit

- Round 1: claude 6 DISAPPROVE (2 blocking, 1 minor), gemini 6 DISAPPROVE (4 blocking, 3 minor).
- Round 2: claude 9 APPROVE, gemini 8 APPROVE (2 minor, both declined).
- Verdict: APPROVE at round 2.

## Surfaced

- Zone planning is ticket 3a's work: the cast-card and pre-cast arms here read a zone, but the batch planner still has no zone valuation.
- Loader gap: a zero-valued zone duration is accepted.
