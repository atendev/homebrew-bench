# Baselines

The committed reference tables in `data/baseline/` (`curve.json`, `spell-panel.json`, `spell-lift.json`) are embedded in the binary and stamped with the engine version, policy version and input hashes. `bench baseline status` says whether each table still matches the engine, and `bench baseline generate` rebuilds a table. Batch reports compare against these tables, so a stale table quietly weakens every report.

## Sub-features

- `baseline-status` reports `current` and `reasons` for the curve, the spell panel and the spell baseline.
- `baseline-generate` writes a curve table to `--out` with fingerprints and cell counts.
- `baseline-fingerprints` a fresh table's `inputs` equal the committed ones (bar `engine_version` and `adopted_from`) when the curve is current. Row fingerprints also carry the fight count, so a 1-fight table differs there.
- `baseline-safe` verification never changes `data/baseline/`.
- `baseline-refusals` `--seed` is refused with `--spells`.

## How to get to it (user POV)

- `bench baseline status [--spells]` (read-only).
- `bench baseline generate [--spells] --out <file> --fights <n> --threads <n>` and `bench baseline panel --out <file> --fights <n> --threads <n>`, used by maintainers. Both reuse the current rows already in `--out` and run only the stale or missing ones, printing `N rows reused from the committed table, M ran`; `--full` runs every row again. `--fixture <id>...` (curve), `--spell <id>...` (with `--spells`) and `--level <n>...` (panel) limit a run to those rows and keep the rest of `--out`; an unknown id is `not_found`, and a selector for another table is `invalid_argument`. `--dry-run` prints `would_run`, `reused` and `fights` and runs nothing. A spell run pools every spell's panel-member jobs on `--threads`, so one heavy spell uses every thread.

## Driving it with vb

Preconditions:

- A current run from `$V new <label>`.
- `$V doctor` shows no baseline job running and load at or below 20.

- **Status.** `$V run bl-status -- baseline status --spells`, then `$V check bl-status '.status=="ok" and .data.current==true and .data.spell_panel.current==true'`. PASS.
- **Known stale spell table.** `$V check bl-status '.data.spell_baseline.current==false and (.data.spell_baseline.reasons|length)==2' 'known stale spell table on main'`. PASS on main today. After the spell table is regenerated, check `.data.spell_baseline.current==true` instead.
- **Tiny curve regen into scratch.** `$V run --heavy bl-regen -- baseline generate --fights 1 --threads 4 --out out/curve.json`, then `$V check bl-regen '.status=="ok" and .data.fixtures==341 and (.data.path|endswith("out/curve.json"))'`. PASS in about 5 s.
- **Fingerprints match.** `$V sh bl-fingerprints -- 'diff <(jq -S '\''.inputs | del(.engine_version, .adopted_from)'\'' out/curve.json) <(jq -S '\''.inputs | del(.engine_version, .adopted_from)'\'' "$VB_REPO/data/baseline/curve.json") && echo "scratch inputs match committed curve"'`. Exit 0. A diff here with a current curve means the committed stamps and the engine disagree.
- **Repo untouched.** `$V sh bl-untouched -- 'test -z "$(git -C "$VB_REPO" status --short data/baseline)" && echo "data/baseline untouched"'`. Exit 0.
- **Refusal.** `$V run bl-spells-seed --expect-exit 1 -- baseline generate --spells --seed 3 --out out/x.json`, then `$V check bl-spells-seed '.error.code=="invalid_argument"'`. PASS.

## Gotchas

- Without `--out`, `baseline generate` writes `data/baseline/*.json` relative to the working directory. Always pass `--out`.
- `generate` and `panel` default to every core. Always pass `--threads 4` or lower.
- Do not run `generate --spells` or `panel` as routine verification: even at `--fights 1` a spells pass is about 68 CPU-seconds and the panel about 28. Run one only when the change is about that generator, with `--heavy --threads 4`.
- A full regen takes about 3 CPU-hours, nothing checkpoints, and background jobs die at 2 hours. Never start one to verify; report the stale table instead (SKILL.md section 7).
- `bench baseline status` reads the embedded tables. After editing a data file, run `$V build` first or status describes the old embed.
