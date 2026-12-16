---
id: 010
title: Generators read their inputs from disk
type: task
mode: AFK
status: closed
blocked_by: [009]
---

## Question

`generate --spells` reads the panel that was embedded when the binary was built. So a fresh panel is invisible until a rebuild, and every regen needs build, run, build, run. Make the generators read the committed tables from disk, and make the output paths safe.

## Done when

- [ ] A panel is generated into a scratch file, and `baseline generate --spells --panel <that file> --fights 1 --out <scratch>` then runs with no rebuild in between.
- [ ] Run outside a checkout without `--out`, a generator fails with an error that names the path it expected. It never writes `data/baseline/` relative to the current directory by accident.
- [ ] A CLI test covers the missing-panel error (`main.rs:1251` has no test today; `cli.rs:740` only claims to).
- [ ] The help text no longer tells people to rebuild `bench` before generating.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench` (keep the command catalog true).
- Sources: Q6 (first half), Q14 (paths, help text), the gotchas in both audits.
- Files: `bench/src/main.rs:1249-1252` (spell generate reads the embedded panel), `:458, 476` (help text), `:1164-1298` (baseline arms), `:993-997` and `:1249-1252` (the missing-panel error, written twice), `spell_baseline.rs:103-108`.
- Change: `--panel <path>` for `generate --spells`, defaulting to `data/baseline/spell-panel.json` on disk. `status` and `check` accept a path to the committed tables for use in a checkout. Default `--out` paths resolve against the workspace root. Shipped commands keep reading the embedded data (ADR 0013).
- Fixtures, party and effects stay embedded here. [Fixtures, party and effects behind a reference-data interface](023-reference-data-interface-for-fixtures-party-and-effects.md) moves them.
- Blocked by 009 because both rewrite the baseline arms in `main.rs`.
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 4m, active 4m, user 0s, wait 17s, blocked 0s | implement 1m, audit 2m (2 rounds) | tools 35 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 102k | cost $0.93 sonnet-5-5 + $0.01 haiku-5-5

Done. `generate --spells --panel <path>` reads the panel from disk (default `data/baseline/spell-panel.json` in the checkout found by walking up from the current directory); `generate`, `generate --spells` and `panel` fail outside a checkout with an error naming the expected path and write nothing. `status`/`check` take `--tables <dir>` to read the committed tables from disk; shipped commands still read the embedded ones (ADR 0013). The help text no longer says to rebuild, and the verify skill's regen order drops the rebuild between panel and spell lift. CLI tests cover the missing panel, the outside-a-checkout path and `--tables`. Scratch run: `generate --spells --panel <copy> --fights 1 --out <scratch>` gave 116 spells with no rebuild. Council: APPROVE round 2 (claude 8, gemini 9). Report: [assets/010-generators-read-their-inputs-from-disk-report.md](../assets/010-generators-read-their-inputs-from-disk-report.md).
