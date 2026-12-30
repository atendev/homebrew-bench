# 247 Credit repeat-save damage to its spell: decision report

As a child of wayfinder-master.

## Decisions

1. **How to credit.** `RepeatDamage` keeps the spell id and `deal_repeat_damage` marks each tick's events, reusing the turn-start crediting. Options: that; pass the spell id into the damage resolution, which could change what the resolution does. Main thread.
2. **How to stale the rows.** A new `repeat_damage` feature at epoch 1. Options: that; bump `repeat_saves`, which stales every row with a repeat save. Main thread.
3. **Version.** No `engine_version` bump here; the master bumps at merge.

## Checks

- `cargo test`: all pass. Clippy exits 0.
- Regen: `scripts/regen.sh generate --spells`; `status --spells` then showed 0 stale. 7 rows changed, in `damage_per_cast` and fingerprint only.
- `bench baseline verify --sample 40 --threads 4`: 120 rows, no mismatch.
- `scripts/slow-tests.sh`: nothing over 10 s.
- Deslop: no change.

## Audit

Round 1: claude (opus) APPROVE 8. gemini skipped (5-hour quota at 7%), gpt skipped (17 Copilot credits). The one minor problem, ADR 0036 not listing the new feature, was fixed. The same edit adds the missing `grapples` name to its list.

The ticket's `code-review` skill was not run separately; the council is the review gate.
