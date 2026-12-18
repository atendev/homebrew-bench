# Decision report: bench-core opt-level 2 in dev and test (095)

Audit: council single-mode (Claude seat), round 1, APPROVE, score 8. Two minor problems declined (single-run timings under load; comment-only 5 s vs logic-edit 11 s are not like for like). Both are stated in the numbers below.

## Decisions

- Add `[profile.dev.package.bench-core] opt-level = 2` to root `Cargo.toml` with a one-line comment. Opt-level 1 was ruled out by ticket 093. Chosen by the implementer.
- Outcomes: `bench baseline verify --sample 40` on `target/fast/bench` passed (120 rows, 53,930 fights). No outcome moved, so `RULES_EPOCH` is not bumped and no regen was run. The override changes only the dev and test code generation, not fight rules.
- AGENTS.md Build profiles names the override with the measured numbers. `scripts/clean-target.sh` needed no edit: the dry run shows debug at 647 MB and fast at 255 MB, both within the 4 GB cap.
- No new tickets surfaced.

## Measurements (machine load 3 to 6, two other children building)

| Run | Result | Load at start |
| --- | --- | --- |
| lib test build (warm deps, first build with override) | 65 s wall | 0.8 |
| `cargo test -p bench-core --lib` | 1059 pass, 9.4 s (ticket 091: 43.0 s at load 6 to 7, about 4.6x faster) | 5.4 |
| `cargo test -p bench --test cli` | 50 pass, 2 ignored, 8.1 s | 4.4 |
| incremental rebuild after a logic edit (`too_easy` epsilon in `spell_panel.rs`, reverted) | build 11 s, lib run 9 s | 3.2 |
| incremental rebuild, comment-only (ticket 093) | about 5 s | n/a |
| `scripts/slow-tests.sh` | no test over 10 s | 6.6 |

Ratios: the logic-edit rebuild is about 2.2x the comment-only one (11 s vs 5 s); a build plus lib run after a logic edit is about 20 s. Wall times of the first runs included lock waits for other children, so only the in-lock figures above are used.
