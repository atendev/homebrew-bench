---
id: 216
title: Build Magic Resistance
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `magic_resistance` trait as decided in [188](188-legendary-resistance-and-magic-resistance.md): the effect, `magical_effect`, the carried origin, the planner, loader checks, ADR and glossary text, and the intake rule in the homebrew-bench skill.

Synthetic tests:

- a spell, its repeat save and its zone get Advantage;
- a breath, a stat block aura and a concentration save do not;
- Disadvantage cancels;
- Greater beats an automatic failure and makes spell attacks miss;
- an older save with a zone and a repeat save in progress, which has no stored origin, rolls as before.

No fixture changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: the Resolution of [188](188-legendary-resistance-and-magic-resistance.md) (report: ../assets/188-legendary-resistance-and-magic-resistance-report.md).
- No vintage step and no epoch bump. Run `bench baseline verify --sample 40 --threads 4`.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/magic-resistance-auto-mode` (wip commit at its tip), cut from `wayfinder/spell-testing-master` at a425460f.

Done (`cargo build -p bench-core` passes; no tests run yet):
- `effect.rs`: `MagicResistance {saves, spell_attacks_miss}`, `Magic {None, Spell, Other}`, `Magic::of`.
- `magical_effect` on `AbilityEntry`; `magical: Option<bool>` on condition and modifier instances; `state.magic` set by `in_ability`, `in_resolution`, `in_magic` (engine/damage.rs).
- Save, repeat save, concentration (false), spell-attack miss, save_count conversion, planner (`Footing.magic`, `BuffOutlook.magic`, `save_success`).

Left, in order:
1. Loader checks: `magic_resistance` only in `traits`, once per block, no `usage` (see `trait_entries` in stat_block.rs; refuse it in spells too).
2. Synthetic tests from the ticket, engine and planner (`bench-core/src/engine/tests`, `tactics/tests`), incl. older save with no `magical` and an unmodeled trait.
3. ADR 0005 bullet, `CONTEXT.md` terms **Magic Resistance** and **Magical effect**, intake rule in `.agents/skills/homebrew-bench/`, engine version bump, schema snapshot if tests ask.
4. Review planner paths for missed `Footing::default()` on spell effects. No vintage step, no epoch bump.
5. `nice -n 19 cargo test`, `bench baseline verify --sample 40 --threads 4`, `scripts/slow-tests.sh`, deslop, council audit (round 1 next), report, timing close, resolution, push, PR to `wayfinder/spell-testing-master`.

No council rounds yet. Read first: this ticket, ticket 188 Resolution (Magic Resistance part), `git diff a425460f --stat`.
