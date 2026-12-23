# 130: decision report

## Decisions

| Question | Options | Choice | By |
|---|---|---|---|
| Why does `-p bench` recompile `bench-core`? | Stale fingerprint; feature difference between package selections | Features. The fingerprint log shows new units, not stale ones. `cargo tree` differs in one line: `bench-core [testing]` under `--workspace`, `[]` under `-p bench`. `bench-core`'s self dev-dependency turns `testing` on only when its dev-dependencies are in the build | implementer |
| How to unify | Dev-dependency in `bench` with `features = ["testing"]`; make `testing` a default or normal feature; unstable `resolver.feature-unification`; record why it stays | Dev-dependency in `bench`. It changes test builds only. The other code change would ship `testing` in release builds | implementer |
| Is the trade acceptable? | Keep; drop | Keep. Saves about 32 s when switching from a workspace test build to `-p bench`. Costs one `bench-core` compile (about 33 s cold) for someone who alternates a plain `cargo build` with `cargo test -p bench` and no other test build | implementer |
| Stale sentence in the verify skill (`-p bench-core` recompiles) | Fix; leave | Fix, one sentence. It described this behavior and was wrong since 128 | implementer |
| The `unused build dependency syn` warning from 128 | Fix here; surface | Surface: separate cause, and the entry it warns about is deliberate | implementer |

## Proof

- Empty target folder, after the change: `cargo test --workspace --no-run` compiled 63 units; then `-p bench`, `-p bench-core` and `--workspace` test builds compiled nothing.
- `cargo test --workspace --no-fail-fast`: 1279 passed, 0 failed, 6 ignored. `cargo test -p bench`: 65 passed, nothing compiled.
- `cargo build --profile fast -p bench` across the manifest edit: nothing recompiled, same binary sha256. `release` resolves features the same way (dev-dependencies are excluded), so it was not rebuilt. `Cargo.lock` is unchanged.
- Before the change, on an export of the base commit in an empty target folder: `cargo test -p bench --no-run` then `cargo build -p bench` compiled nothing. This is the sharing the change gives up.

## Audit

Two seats (claude, gemini); GPT had no quota. Jev audit and the user confirmation gates were skipped per the runner and the master's brief. The runner's commit gate was answered by the brief: commit, no merge.

APPROVE in round 1. Claude 8, gemini 10.

One minor problem, claude: the plain-`cargo build` cost was not measured against the pre-fix case. Declined as a change to the work, since the sentence holds; the measurement was added above.

## Limits

The unification can drift back silently if `bench-core` gains another dev-only feature or `bench` pulls different dependency features. Nothing tests for it.
