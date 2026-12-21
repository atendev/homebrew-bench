# 118 grilling notes (working file)

Facts gathered and the drafted first round. No question has been answered yet: the grilling subagent was not started. Every "Rec" is the main thread's recommendation, not a decision.

## Facts (checked in the repo at `5049e33`)

- **Six SRD users of a threshold, not one.** Divine Word (level 7, absent from `data/spells/effects.json`). Power Word Kill (100 or fewer dies, else 12d12 Psychic) and Power Word Stun (150 or fewer Stunned with a Con repeat save, else Speed 0 until the caster's next turn): both are in the file with `effects: []` and only agent clauses. Three partly modelled monster actions carry the threshold as an agent clause and always deal the "otherwise" damage: Solar Slaying Bow (100, dies), Incubus Nightmare (20, Unconscious 1 hour, ends on damage), Sea Hag Death Glare (20, drops to 0).
- **Users in play.** `standard-caster-15` to `-20` carry Power Word Stun, `-17` to `-20` carry Power Word Kill. No party file or fixture names Divine Word (string search of `data/fixtures` and `data/party/standard`).
- **`hp_gate`** is `Option<u32>` on `SavingThrow` (`bench-core/src/effect.rs:285`). Outside its definition it appears only as `None`/`null` in tests, `scripts/import-srd-monsters.py:536` and fixtures. A written value parses and is ignored, so a homebrew entry that uses it is silently ungated. `repeat_save` beside it shows the pattern: refused when written, kept so `null` parses (`check_repeat_damage`).
- **Table.** SRD: 0-20 dies; 21-30 Blinded, Deafened, Stunned 1 hour; 31-40 Blinded, Deafened 10 minutes; 41-50 Deafened 1 minute. `data/srd/2024/5e-SRD-Spells.json` drops the 31-40 row. A wikidot 2024 page has the row; the SRD 5.2.1 PDF was not checked.
- **Bonus Action**, 30 feet, "each creature of your choice", no upcast. Charisma save. A Celestial, Elemental, Fey or Fiend that fails is also sent to its home plane whatever its Hit Points. By creature type 74 of 341 fixture files match.
- **No kill effect exists.** Death happens only inside `apply_damage` and `die_from_massive_damage` (`bench-core/src/engine/damage.rs`): end state, `dies` event, `break_concentration`, `vanish_summons`; a summon calls `vanish`.
- **Effect tree.** `Effect::child_list` and `children_mut` (`effect.rs:1009-1046`) are the one place to add a wrapper; every walker folds over them. `child_list` returns one field name and one slice, so a wrapper with several lists needs that shape changed.
- **Repeat saves.** A bare `until_save` is legal only as a direct `on_failure` element (`check_repeat_dc_under`, `effect.rs:1203`), and `repeat_group` reads direct elements only. Power Word Stun has no first save, so its repeat save has no DC to store.
- **Planner.** `effect_value` (`tactics/value.rs:26`) scales each `on_failure` value by the fail chance. `plan.rs:101-102` caps damage at the target's Hit Points and adds the target's threat when damage covers them. An uncapped spell that is not an area keeps one target in batch (ADR 0023). `AreaEffect` has no "creatures of your choice" flag, and `pick_area` may count an engaged ally as caught.
- **Banishment precedent:** the plane trip is an agent clause; the engine holds Incapacitated.

## Drafted round 1

1. **Worth adding?** Yes / only for Divine Word / no, leave clauses. Rec: yes. Six SRD users, and two level 8-9 spells the party carries do nothing today.
2. **Shape.** (a) make `hp_gate` a real gate on the save; (b) a new wrapper effect `hit_point_bands: {bands: [{max, effects}], otherwise: [...]}`; (c) an `if_hit_points` key on each effect, like `Damage.if_target`. Rec: (b). (a) holds one threshold and no "otherwise"; (c) spreads one table over many effects and lets bands overlap.
3. **Reading rule.** Rec: the target's current Hit Points when the effect resolves, temporary Hit Points not counted; the first band whose `max` is at or above them, exactly one band, else `otherwise`; each target reads its own. `max` strictly ascending, checked at load. A creature at 0 is in the lowest band.
4. **Death.** Rec: two new effects, `dies` (Dead at once, a party member too, no death saves) and `drop_to_zero` (the normal drop path, for Sea Hag). Neither is damage: no concentration save, resistance or massive damage. One shared helper with `damage.rs`.
5. **`hp_gate`.** Read it / delete it / refuse a written value. Rec: refuse when written, naming `hit_point_bands`; keep `null` parsing.
6. **Placement.** Rec: top level of a spell or action, an attack's `on_hit`, a save's `on_failure`, and inside an area. No band inside a band. Refused in zones and `on_end` until something needs it.

## Later rounds

- Repeat saves in a band: under `on_failure` take that save's DC; at a spell's top level take the caster's spell save DC (Power Word Stun). `repeat_damage` and upcast scaling do not reach into a band: refuse them.
- Planner: value the band the target is in now; `dies` and `drop_to_zero` count as damage equal to current Hit Points. No holding the spell until a target weakens.
- Divine Word entry: a 30-foot emanation around the caster against one target or a new "chosen creatures" flag; the ally-harm problem above decides it.
- Home-plane banishment: agent clause now, plus a surfaced grilling ticket for a "leaves the fight" effect shared with Banishment.
- Homebrew intake: bands allowed for fixed thresholds; Bloodied or percentage thresholds stay refused.
- Old saves: whether `bench` refolds of a Power Word cast need a setting or the engine-version warning is enough.
- Build split: (1) vocabulary, `hp_gate` refusal and Divine Word; (2) Power Word entries, which move the party curve at levels 15 to 20; (3) the three monster actions. Regens run one at a time.
- Words: add "Hit Point band" to `CONTEXT.md`; the ADR 0005 bullet goes in now or with the build.
