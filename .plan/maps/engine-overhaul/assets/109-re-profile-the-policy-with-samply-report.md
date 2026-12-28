# Ticket 109: decision report

| Question | Options | Choice | By |
|---|---|---|---|
| The container can't allow profiling | wizard on the TrueNAS host with a temporary container; recreate the T3 container; another profiler | wizard with a temporary container, T3 untouched | agent (auto mode) |
| Choosing fixes before stacks exist | wait for a third run; match the raw addresses and count compare callers with a preload library | match and count, so one more run is enough | agent |
| Which fixes | skip lookups whose result is unused; integer combatant indices; both | skip the unused lookups only. Indices need a cache on the serialized state, for at most the remaining compare share (8% on bane, 4% on curve) | agent |
| SipHash maps | change here; leave | leave for ticket 114 | agent |

## Audit

Council round 1: claude (claude-opus-5-6) APPROVE 8, gemini (gemini-4-neon) APPROVE 8. gpt skipped: Copilot credits 17 of the 20 needed. No blocking problems.

- Fixed: walk speed now looked up only for Speed modifiers (gemini).
- Fixed: `--ulimit memlock=-1` on the profiling container (claude).
- Fixed: `record.sh` rejects a profile with no symbols (claude).
- Declined: saving command output for the timing and equality claims. `findings.md` names the commands and they can be rerun (claude).

Re-checked after the fixes: equality pass identical, `cargo test` 1,562 passed, canary 60 rows pass.

## Note

The second wizard run gave full before and after profiles (`109-profile/before` and `after`).

The first run's raw files had no symbols. The `release/` copies were deleted after reading them; the `before/` copies are in `target/p109/old-profiles/` (untracked).
