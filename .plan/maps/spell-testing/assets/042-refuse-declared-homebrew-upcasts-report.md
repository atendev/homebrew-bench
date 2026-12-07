# Refuse declared homebrew upcasts: decision report

The ticket built the refusal decided in [Declared homebrew upcasts](../tickets/025-declared-homebrew-upcasts.md). No grilling ran; the type is `task`. Engine 0.1.50.

## Audit

Council verdict: APPROVE, round 1. Seats: claude (haiku) 8, gemini 10, gpt 10. One minor problem, declined (last section).

Gates: repo rules define no ticket loop, so the runner's gates applied, with the wayfinder-master changes (auto commit, no merge, no CI).

## Decisions

All by the implementer.

### One predicate for both refusals

- **Question.** How does `check_cast_levels` share the predicate of the `--slot` check?
- **Options.** Repeat the condition in `stat_block`; call `engine::check_homebrew_upcast` and replace its message; extract the condition.
- **Choice.** Extract `SpellEffect::is_undeclared_upcast(cast, level)`. `check_homebrew_upcast` and `check_cast_levels` both call it, and each keeps its own message.

### Baselines regenerated

- **Question.** The ticket says no baseline needs regenerating. What about the engine version stamped in them?
- **Options.** Leave the baselines at 0.1.49; regenerate them.
- **Choice.** Regenerate. Two CLI tests require the embedded engine version to match. The curve, spell panel and spell lift table each changed only their `engine_version` line.

### Old saves that no longer refold

- **Question.** `bench add` is replayed on refold, so an old save that added such a stat block now hits the refusal. Exempt old saves?
- **Options.** Skip the check on replay; accept the break and say so.
- **Choice.** Accept it. The CHANGELOG entry states that `bench replay` reports the refusal and `bench undo` fails on it.

## Declined minor

Claude seat: the CHANGELOG claim about old saves has no test. Declined. `fold` calls `apply` (`bench-core/src/live.rs`, around line 593), whose `Command::Add` arm runs `check_live_casts`; `replay` reports that error and `undo` returns it. `bench add` refusing the cast is tested.

## Verification

`nice -n 19 cargo test` at `a467497`: 674 passed, 0 failed, 1 ignored. The 4 new refusal tests failed before the fix.
