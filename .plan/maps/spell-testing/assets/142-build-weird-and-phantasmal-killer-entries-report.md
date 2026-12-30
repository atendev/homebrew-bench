# 142 Build Weird and Phantasmal Killer entries: decision report

Auto mode, as a child of wayfinder-master.

## Decisions

1. **Agent clauses.** 106 asked for clauses on Weird covering "creatures of your choice" and Frightened's movement wording. Options: write them; write none. Chosen: none. `spares: "chosen"` now handles the choice, the engine already stops a Frightened creature from moving closer, and Weird has no forced movement like Fear's. Made by the main thread (decided in auto mode).
2. **Phantasmal Killer target.** `target_count: 1`, as other single-target save spells have. Main thread.
3. **Version.** No `engine_version` bump here; the master bumps at merge, as earlier entry tickets did.
4. **Shell guard.** It held the script that inserted the two entries. The user answered "Run it".
5. **Damage per cast.** Repeat-save damage is not credited to its spell, so the stored `damage_per_cast` of both spells reads low. Options: fix here; add a `notes` line; follow-up ticket. Chosen: follow-up ticket. The gap comes from 141, and the ticket asks for one regen. Win lift counts the damage. Main thread.

## Checks

- `cargo test`: all pass.
- Regen: `scripts/regen.sh generate --spells` ran the 7 new rows and reused the rest. No existing row changed.
- `bench baseline verify --sample 5`: 15 rows verified, no mismatch.
- Clippy prints warnings; this diff changes no non-test code.
- `scripts/slow-tests.sh` not run: the new tests load entries and simulate nothing.

## Audit

Round 1: claude (opus) APPROVE 8. gemini skipped (Gemini 5-hour quota at 1%), gpt skipped (17 Copilot credits).

One minor problem, declined: repeat damage missing from `damage_per_cast` (decision 5). A note on the entries would go stale once the follow-up lands.
