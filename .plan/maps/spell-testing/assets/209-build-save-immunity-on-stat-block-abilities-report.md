# 209 decision report

Audit: APPROVE, round 2 (claude 8, gemini 8, gpt skipped: Copilot credits 17 <= 20). Gate used: wayfinder-runner child of the master, commit without asking.

## Decisions (implementer)

- Resolution context is `EncounterState.resolving = (user, ability id)`, not serialized. Zones take it while they fire, so an aura save inside an ability never records against that ability.
- Engine and planner share one `SaveSource` (actor, ability, records) in `rules.rs`.
- `roll_value` and the planner's `Footing` carry the ability id, so incoming-damage estimates respect immunity too.
- `SaveImmunity` keeps the serialized and schema name `AuraImmunity`.
- The rules vintage step is `SaveImmunity`. No epoch or policy bump, no fixture change. `bench baseline status` is ok and `verify --sample 40` passed 120 rows.
- Legendary Resistance is not implemented in the engine, so the ticket's test for it was not written.
- The loader also accepts a marked `on_hit` save of an attack inside an area.

## Declined minor problems

- An area wrapping an attack with a marked `on_hit` save loads (gemini). It is still one save of one ability.
- No test drives a triggered reaction window against an immune creature (gemini). The reaction's `bench action` path and the planner's action pick are tested.
- The live refusal returns Ok on an unknown target id (claude). The engine refuses unknown ids itself.
- Claude's round 2 did not rerun the tests; the main thread ran the full `cargo test` (exit 0).

## Surfaced tickets

None. 210 (switch the SRD entries) already exists.
