# 128: decision report

## Decisions

| Question | Options | Choice | By |
|---|---|---|---|
| Why does `-p bench-core` recompile? | Fingerprint change; feature difference between package selections | Features: `syn` lacks `full` and the defaults under `-p bench-core`. Found with `cargo tree` feature output; the fingerprint log showed no stale unit, because these are new units | implementer |
| How to unify them | `resolver.feature-unification` (unstable on 1.100.1); dev-dependency on `syn` (only unifies the normal side); dev-dependency on `clap_derive` (works, builds more crates); build-dependency on `syn` with no build script (works, builds nothing extra); leave it and record why | Build-dependency on `syn` | implementer |
| Is the trade acceptable? | Keep; drop | Keep: no measurable build time change, `fast` units identical, `Cargo.lock` gains one line | implementer |
| Also fix `-p bench` rebuilding `bench-core`? | Fix here; surface | Surface: a different command with a different cause | implementer |

## Audit

Two seats (claude, gemini); GPT had no quota. Jev audit and the user confirmation gates were skipped per the runner and the master's brief.

APPROVE in round 3. Gemini 10 (round 2; no source change after it), Claude 8 (round 3).

Round 1 findings:

- Gemini, blocking: the no-rebuild proof ran in a warm target folder. Fixed by repeating it in an empty one.
- Gemini, minor: the `fast` cache may not have started clean. Rebutted: the first run compiled 63 crates, a full build.
- Gemini, minor: the manifest comment left out the default features. Fixed.
- Claude, minor: the sharing can break silently on a dependency change. Fixed in the comment and listed under Limits in the ticket.

Round 3 findings, all Claude, all minor and declined:

- The unification claim is not shown by `cargo tree`. It was: round 1 carried the feature comparison for both selections, and the manifest line has not changed since.
- No workspace build timing. The workspace build already had `syn` with `full` through `clap_derive`, so the entry adds no unit to it.
- The seat had not seen the ticket text on drift. The ticket's Limits paragraph records it.

## Left over

The timing runs left about 2 GB or more of target folders (`tgt1` to `tgt5`) in the session scratchpad. A removal command was refused by the harness safety check, so nothing was deleted.
