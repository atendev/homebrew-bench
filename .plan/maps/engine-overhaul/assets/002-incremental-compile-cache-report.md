# Decision report: Incremental compile cache (002)

Grilling ticket, resolved in auto mode as a child of wayfinder-master. The main thread wrote the questions and recommendations. A grilling subagent (sonnet) made each choice. A two-seat council audited the result (gpt seat skipped by auto mode: Copilot credits 18, at or below 20). Gates: the runner's council audit and the master's commit-every-time rule. No user commit question, by the master's brief.

## Measurements taken by the main thread (2026-12-16, cargo 1.100.1)

- Main checkout `target/` is 5.6 GB with incremental off. `target/debug/incremental` is empty. `target/debug/build/` holds 5.4 GB: bench-core 237 hash folders (3.6 GB, median 19 MB, max 43 MB), bench 175 (1.9 GB), dated 2026-12-05 to 2026-12-16.
- Each `target/<profile>/build/<pkg>/<hash>/` holds its own `fingerprint/` and `out/`.
- The disk is ZFS mounted `noatime`. serde's live build-script unit folders are 11 days old.
- `target/debug/` holds `.cargo-lock`, `.cargo-build-lock`, `.cargo-artifact-lock`.
- 9 worktrees, targets 67 MB to 763 MB. 6.5 TB free.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| Q1 | Incremental on or off | on everywhere with cleanup; main checkout only; off | On for dev, test and a new `fast` profile. `release` and `dist` stay off | grilling subagent, accepting the recommendation |
| Q2 | What the cleanup deletes | incremental only; per-unit age sweep keeping newest per package; plus prunable worktrees; size cap | First chose the per-unit sweep plus prunable worktrees. Superseded by Q8 and Q10 after the audit | grilling subagent |
| Q3 | Age limit | 2, 3, 7 days | 3 days, now the idle-worktree age | grilling subagent |
| Q4 | Who runs it | user; master at each batch merge; timer; `vb build` | Master at each batch merge with `--all-worktrees --yes`, plus the user any time. No timer (system change), not in `vb build` | grilling subagent |
| Q5 | Script name and shape | `clean-incremental.sh`; `clean-target.sh` | `scripts/clean-target.sh`, dry run by default, `--yes`, `--days`, `--all-worktrees`, later `--cap-gb`. Never runs `cargo clean` or a build | grilling subagent |
| Q6 | ADR or CONTEXT.md term | yes; no | No. One Cargo.toml line, cheap to reverse, no domain concept | grilling subagent, from the main thread's domain-modeling check |
| Q7 | What ticket 024 must do | list | Eight-item list in the Resolution, with the subagent's additions: re-measure timings on cargo 1.100.1, record sizes before and after | grilling subagent |
| Q8 | Replace the per-unit sweep | mark and sweep via no-op cargo JSON build; per-profile size cap; per-kind newest rule | Per-profile size cap. Delete the profile's `build/` and `incremental/` (and old-layout `deps/`, `.fingerprint/`), keep the uplifted binaries | grilling subagent, round 2 |
| Q9 | Cap value | 4 GB per profile; 8 GB; whole target | 4 GB per profile folder, `--cap-gb N` | grilling subagent, round 2 |
| Q10 | Finished worktrees still on disk | idle rule; leave them; merged-branch rule | A non-main worktree with no file under `target/` newer than 3 days loses its whole `target/`. Skip a checkout with a held cargo lock | grilling subagent, round 2 |

Why Q2 was replaced: no signal tells a live unit folder from a dead one (`noatime`, and cargo does not rewrite fresh units), so an age sweep would delete serde's live build-script units and rebuild serde and its dependents at every run. A prunable worktree has no folder left, so the prunable rule acted on nothing.

## Audit

| Round | claude (haiku) | gemini (gemini-4-neon) | gpt |
| --- | --- | --- | --- |
| 1 | APPROVE 8, 3 minor | DISAPPROVE 6, 2 blocking, 2 minor | skipped |
| 2 | DISAPPROVE 7, 1 blocking, 1 minor | APPROVE 8, 3 minor | skipped |
| 3 | APPROVE 8, 3 minor | APPROVE 9, none | skipped |

Fixed:
- Gemini r1 blocking: the prunable-worktree rule acted on folders already gone. Replaced by the idle-worktree rule (Q10).
- Gemini r1 blocking: "237 folders at about 42 MB" contradicted 5.4 GB. 42 MB was the max. Corrected to the measured totals and median.
- Gemini r1 minor: growth wrongly blamed on stale units alone. The text and the Cargo.toml comment now name stale units and dead incremental folders.
- Gemini r1 minor: directory mtime and several live units per package. The per-unit sweep was dropped (Q8). The idle rule uses the newest file mtime.
- Claude r1 minor: 334 MB versus the empty incremental folder. Explained: the cache is off now.
- Claude r1 minor: the choice rests on timings that may be stale. 024 re-measures and must reopen this choice if the gain falls below 2x.
- Claude r2 blocking: the size cap had no lock check. A lock guard now covers both rules.
- Claude r2 minor: mechanism claims lacked evidence. Cites the surviving folders. The incremental claim is narrowed.
- Gemini r2 minors: lock check on the cap (same fix), `dist` and any other profile folder are covered, and 024 no longer waits a day for the after-a-day size.

Rebutted:
- Claude r1 minor: the ticket links a report that does not exist yet. This report lands in the same commit.

Declined (minor, one seat, raised after both seats' last fix):
- Claude r3: "incremental adds to it" is unmeasured. 024's size records measure it, and the cap bounds it either way.
- Claude r3: the lock is checked once, so a build that starts mid-delete is unprotected. The window is short. 024 may take the cargo lock itself while deleting.
- Claude r3: "about 70 s" for a clean debug build is unmeasured in the ticket. The figure comes from the map's "Not yet specified" entry on per-worktree targets.
