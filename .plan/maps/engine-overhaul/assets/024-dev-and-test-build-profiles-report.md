# Report: Dev and test build profiles

Branch `t3/dev-test-build-profiles-auto-mode`, cut from `32baab1`. Council: claude (haiku) 8 and gemini (gemini-4-neon) 8, round 1, both APPROVE. gpt sat out (Copilot credits 18, under 20). Timings: [timings.md](timings.md), section 024.

## Decisions

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Keep incremental on for dev and test | Keep off; on | On. Edit build 22 s to 5.5 s, 4x, so the 2x gate from ticket 002 passes | implementer, measured |
| 2 | `debug = "line-tables-only"` | Keep full debuginfo; line tables only | Keep. Clean build 3 to 10% faster, edit builds and test runs equal within noise, `target/` 18% smaller | implementer, measured |
| 3 | `[profile.dev.package."*"] opt-level = 2` | Keep; reject | Reject. Edit build 4 to 5x slower, clean build 3x slower | implementer, measured |
| 4 | `fast` profile | `inherits = "release"` plus `incremental = true` | As the ticket says. Edit build 4.2 to 6.0 s against 55.7 to 86.0 s on `release` at load 6 to 12 | implementer, measured |
| 5 | Which binary `vb` drives | Keep release; default to fast with `VB_PROFILE` override | Default `fast`, `VB_PROFILE=release` for regeneration. Curve rows are byte-identical (sha256 53731e9e...560e) | implementer |
| 6 | Script size unit | Apparent bytes (`du -sb`); disk usage (`du -sB1`) | Disk usage, because ZFS compression makes apparent size 2 to 3x larger and the 4 GB cap guards disk. The main checkout's `debug` reads 5.5 GB, over the cap | implementer |
| 7 | Lock guard scope | `.cargo-*lock` only; also `.heavy-job.lock` | Both, so a test run after cargo releases its lock is also protected | implementer |
| 8 | First `--yes` run | On the main checkout; on this worktree only | This worktree, forced with `--cap-gb 0`, because other children were building | implementer, per the brief |

## Council

Round 1. claude 8: three minor (cap decision not exercised at 4 GB; target size after a day is the master's to add; atime claim cites ticket 002). Declined all three: the cap path is the same code at any threshold, the day figure is deferred by the ticket, and the atime reasoning is ticket 002's measured finding. gemini 8: one minor (opt-level row not repeated at load above 10). Fixed in the timings wording.

## Left for the master

- Add the size of `target/` after a day of use to timings.md at the next batch merge.
- Map Notes line: run `scripts/clean-target.sh --all-worktrees --yes` at each batch merge (already in Notes).
- Test timings were measured with `-p bench-core --lib`, not the whole workspace.
