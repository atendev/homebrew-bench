# Ticket 102 decision report: Build wall zones and Grease

## Audit

Council round 1: APPROVE. Two seats (claude 8/10, gemini 8/10). The GPT seat was skipped with 17 Copilot credits left. The audit ran before the panel and spell-row regenerations, which changed data files only.

## Decisions

The design came from ticket 082. These are the choices made while building it.

| Question | Choice | Who |
|---|---|---|
| Where can `wall: true` appear? | Placed zones only, with moments `appear`, `enter` and `end_turn`. The loader refuses anything else. | Implementer |
| When does a batch member leave a wall? | At the start of its own turn, if walk speed is above 0 and it can act. | Ticket 082 |
| How does the planner value a wall? | `appear` on the whole roster, plus `end_turn` on members that cannot move. `enter` counts zero. | Ticket 082 |
| What shape are the four walls? | A Line 5 feet wide. Ring and circle forms, cover, Difficult Terrain and blocked passage stay agent clauses. | Implementer |
| Is Grease a wall? | No. It is an ordinary placed zone: Dex save or Prone on `appear`, `enter` and `end_turn`. | Ticket 082 |
| Versions | Engine 0.1.113, batch policy v21. | Implementer |

## Declined minor problems

1. (claude) The wall test reuses a combatant index across arenas. A first attempt to change it was reverted.
2. (gemini) The `zone_plan` reason string overcounts wall firings. The numbers are unaffected.

## Regeneration

- Curve: 620 cells, none moved. The file changed because the policy bump restamps every row.
- Spell panel: 54 members, none moved.
- Spell rows: no spell outside the five below changed its results.

## Wall and Grease rows

Win lift with its interval, and casualty change. Old is `wayfinder/spell-testing-master`.

| Spell | Row (party, cast level) | Old | New | Casualty change |
|---|---|---|---|---|
| Wall of Fire | 7, 4 (headline) | never cast | +0.003 [-0.005, +0.011] | -0.013 |
| Wall of Fire | 9, 5 | not measured | +0.000 [-0.005, +0.005] | -0.002 |
| Wall of Fire | 11, 6 | not measured | +0.000 [0, 0] | +0.000 |
| Wall of Fire | 13, 7 | not measured | +0.018 [-0.006, +0.043] | -0.007 |
| Wall of Fire | 15, 8 | not measured | -0.003 [-0.017, +0.011] | -0.003 |
| Wall of Fire | 17, 9 | not measured | +0.010 [-0.002, +0.022] | +0.003 |
| Wall of Ice | 11, 6 (headline) | never cast | +0.008 [-0.009, +0.026] | -0.017 |
| Wall of Ice | 13 to 17 | not measured | not measured | |
| Blade Barrier | 11, 6 (headline) | no entry | +0.018 [+0.000, +0.036] | -0.017 |
| Wall of Thorns | 11, 6 (headline) | no entry | +0.000 [0, 0] | +0.000 |
| Wall of Thorns | 13, 7 | no entry | +0.003 [-0.010, +0.016] | +0.005 |
| Wall of Thorns | 15, 8 | no entry | -0.003 [-0.020, +0.013] | -0.005 |
| Wall of Thorns | 17, 9 | no entry | +0.010 [-0.002, +0.022] | +0.003 |
| Grease | 1, 1 (headline) | no entry | +0.032 [+0.002, +0.062] | +0.005 |

Wall of Thorns is rarely picked: 6 casts in its headline row, against 115 for Blade Barrier and 111 for Wall of Fire. Its zero lift says little about the spell.

## Checks

- `cargo test --no-fail-fast`: 1465 passed, 6 ignored, 0 failed.
- `bench baseline verify --sample 40 --threads 4`: 120 rows verified.
- `bench baseline status`: current, 0 stale spell rows.
- `scripts/slow-tests.sh`: no test over 10 s.

## Gates

The repo rules and the master's brief replaced the commit gate (commit without asking) and CI (skipped).
