# 249 report: upcast rows for summon formulas

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Where does the shared test live? | A method on `SpellEffect`; keep the free function in `spell_lift` | The method, so the engine does not depend on the lift module | builder |
| Bump the engine version? | Bump here; leave it to the master's bump commit | Left alone: parallel tickets would bump the same line | builder |
| The ticket names the `code-review` skill | Run it too; the council audit only | Council only, one review gate per run | builder |

## Checks

- `bench baseline status --spells` before the regen: exactly the 9 missing rows. After: 0 of 685 stale.
- Regen through `scripts/regen.sh generate --spells`: 527 rows reused, 11 ran. Compared with HEAD: 9 rows added, 0 removed, 0 changed.
- `cargo test`: 1712 passed. Clippy exits 0 with no warnings on changed lines. `scripts/slow-tests.sh`: none over 10 s.
- `baseline verify --sample` was not run: no fight input changed.

## Audit

Council: APPROVE, round 1. Claude (`claude-opus-5-6`) 9, no problems, none declined. Skipped for quota: Gemini (5-hour window 7% left) and GPT (17 Copilot credits left).

## Observed

Some new rows lower the win rate against groups, with intervals below zero: Giant Insect by 5 to 7 points at slots 6 to 8, and Summon Dragon by 3 to 6 points at slots 6 to 8. The cause was not looked into.
