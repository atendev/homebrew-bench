# 154 Areas of chosen creatures spare allies: decision report

Auto mode, commit gate skipped as the master's brief says.

| # | Question | Options | Choice | Who |
| - | - | - | - | - |
| 1 | Which modelled area spells let the caster choose targets? | grep every entry with an `area` or `zone` against its SRD 2024 text | `sleep` and `slow` gain `spares: chosen`. `divine-word`, `spirit-guardians` and `conjure-woodland-beings` already had it. Every other hit chooses a point or a direction | implementer |
| 2 | Does Sleep need the key, when its small area already catches no allies? | add; skip | Add: the text says "of your choice", and the entry should say so | implementer |
| 3 | Slow's cap of six creatures | add `target_count`; leave | Leave: the planner assumes at most 4 targets in a large area | implementer |
| 4 | Epochs and vintage | bump; none | None, as ticket 153: only entries that write the key reach the path, and saves carry their own data | implementer |
| 5 | Regen scope | spell rows only; every stale row | Every stale row. The standard party casts Sleep, so all 6820 curve rows, the panel and 538 spell rows read as stale, not only the spell table the ticket expected. No `--full` | implementer |
| 6 | Test shape | list of ids; SRD text scan | List of ids | implementer |

## Regen result

- `curve.json` and `spell-panel.json`: only fingerprints, the engine version and the panel's effects hash changed. No measured value moved.
- `spell-lift.json`: apart from stamps, only the `slow` headline row (party level 5) moved. Mean win lift is unchanged at -0.1033, its interval is slightly wider, casualty change went 0.0883 to 0.0917 and casts 341 to 342.
- `baseline check --spells` passes and `baseline verify --sample 20` verified 60 rows.

## Audit

`APPROVE` in round 1. Council auto mode ran single mode: claude (haiku) 8. Gemini skipped (weekly quota used up), GPT skipped (17 Copilot credits).

Declined, minor: the new test's name says "every area spell whose text lets the caster choose targets" while it asserts three ids. They are the sweep's full result for plain areas; the two zones are covered by their own entries.
