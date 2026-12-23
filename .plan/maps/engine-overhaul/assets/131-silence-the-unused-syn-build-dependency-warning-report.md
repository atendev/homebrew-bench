# 131: decision report

## Decisions

| Question | Options | Choice | By |
|---|---|---|---|
| How to silence `unused build dependency syn` | `[lints.cargo] unused_dependencies = "allow"`; a build script that uses `syn` (adds a unit to every build); `target.'cfg(false)'` table (the dependency would no longer unify features); dev-dependency (ticket 128: unifies only the normal side) | The lint allow | implementer |
| Accept that the allow covers all of `bench-core`? | Accept; drop | Accept: cargo has no per-dependency ignore. The manifest comment says so | implementer |
| Fix the stale `rust-version = "1.80"`? | Fix; leave | Leave: outside this ticket. The locked `clap` 4.6.7 already needs 1.85 | implementer |

## Proof

cargo 1.100.1. After the change, `cargo build -p bench-core`, `cargo build`, `cargo test --workspace` (1279 passed), `cargo test -p bench-core`, `cargo test --workspace --no-run` and `cargo build --profile fast -p bench` printed no warning. `cargo test -p bench-core` right after the workspace run had 0 `Compiling` lines and finished in 0.05 s. The target folder was not empty at the start; the change adds no unit.

## Audit

Two seats (claude haiku, gemini-4-neon); GPT had too few Copilot credits. APPROVE in round 2: claude 8, gemini 9. Jev audit and user confirmation gates skipped per the master's brief.

- Both seats, minor: `lints.cargo` against `rust-version = "1.80"`, untested there. Rebutted: the locked `clap` and `clap_derive` 4.6.7 declare 1.85. Both dropped it.
- Claude, minor, declined: the allow hides future unused dependencies of `bench-core`. No narrower setting exists.

## Surfaced

None. The `rust-version` mismatch is noted here for the master; it predates this ticket.
