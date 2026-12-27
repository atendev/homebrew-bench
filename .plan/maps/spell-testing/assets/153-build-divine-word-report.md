# 153 Build Divine Word: decision report

Auto mode, commit gate skipped as the master's brief says. The bands, the entry's durations and the `vanishes` order come from 118 and 156.

| # | Question | Options | Choice | Who |
| --- | --- | --- | --- | --- |
| 1 | Shape of `spares` on an area | reuse `ZoneSpares`; a new bool | `spares: Option<ZoneSpares>`, left out when absent, so no other fingerprint moves | implementer |
| 2 | `spares: opponents` on an area | refuse; model | Refused at load in `check_zones` | 118 |
| 3 | Where the planner reads it | pass the flag into `area_plan`; change the ally picker | A `spares_chosen` argument; `area_of` now returns the `AreaEffect` | implementer |
| 4 | Placed zones' cast-turn pick | also read the zone's `spares`; leave | Left unchanged: it would move rows outside this ticket. No modelled placed zone writes `spares` today | implementer |
| 5 | Live play | refuse allies as targets; take what the user names | Takes what the user names, as before: the caster chooses | implementer |
| 6 | Epochs and vintage | bump; none | None. Only an entry that writes the key reaches the new path. `baseline verify --sample 20` passed 60 cells | 118, implementer |
| 7 | Version | 0.1.98; none | 0.1.98 with a changelog line, as each earlier build did. The master may renumber at merge | implementer |

## Evidence

- `cargo test`: all suites pass (1288 bench-core lib tests). No test over 10 s (`scripts/slow-tests.sh`).
- `scripts/regen.sh generate --spells`: 6 units, all `divine-word` (488 reused). Headline at party level 13: win lift +0.025 (0.003 to 0.047), 259 casts in 600 fights.
- Clippy warnings in the touched files sit on lines this ticket did not change.

## Audit

COUNCIL APPROVE, round 1, auto (single): claude 8, gemini skipped (weekly quota used up), gpt skipped (17 Copilot credits).

One minor problem, rebutted: "the engine's area resolution does not read `spares`". The engine hits only the target ids it is given (`bench-core/src/engine/resolve.rs:354-356`), and the planner picks them.
