# Baselines

The committed reference tables in `data/baseline/` (`curve.json`, `spell-panel.json`, `spell-lift.json`) are embedded in the binary and stamped with the engine version, policy version and input hashes. `bench baseline status` says whether each table still matches the engine, and `bench baseline generate` rebuilds a table. Batch reports compare against these tables, so a stale table quietly weakens every report.

## Sub-features

- `baseline-status` reports `current`, `reasons`, `rows {total, stale}` and `stale_rows` for the curve, the spell panel and the spell baseline.
- `baseline-check` prints the same report as `status` and exits 2 with `stale_baseline` when a table has a stale row. It is the freshness gate before a batch merge.
- `baseline-incremental` a generator reuses current rows in `--out`, runs only stale or missing ones and says how many.
- `baseline-verify` re-simulates committed rows and demands bit equality.
- `baseline-generate` writes a curve table to `--out` with fingerprints and cell counts.
- `baseline-fingerprints` a fresh table's `inputs` equal the committed ones (bar `engine_version` and `adopted_from`) when the curve is current. Row fingerprints also carry the fight count, so a 1-fight table differs there.
- `baseline-safe` verification never changes `data/baseline/`.
- `baseline-refusals` `--seed` is refused with `--spells`.

## How to get to it (user POV)

- `bench baseline status [--spells]` (read-only report, exits 0) and `bench baseline check [--spells]` (the same report, a gate).
- `bench baseline generate [--spells] --out <file> --fights <n> --threads <n>` and `bench baseline panel --out <file> --fights <n> --threads <n>`, used by maintainers. Both reuse the current rows already in `--out` and run only the stale or missing ones, printing `N rows reused from the committed table, M ran`; `--full` runs every row again. `--fixture <id>...` (curve), `--spell <id>...` (with `--spells`) and `--level <n>...` (panel) limit a run to those rows and keep the rest of `--out`; an unknown id is `not_found`, and a selector for another table is `invalid_argument`. `--dry-run` prints `would_run`, `reused` and `fights` and runs nothing. A spell run pools every spell's panel-member jobs on `--threads`, so one heavy spell uses every thread.

## Driving it with vb

Preconditions:

- A current run from `$V new <label>`.
- `$V doctor` shows no baseline job running and load at or below 20.

- **Status.** `$V run bl-status -- baseline status --spells`, then `$V check bl-status '.status=="ok" and .data.current==true and .data.rows.stale==0 and .data.spell_baseline.rows.stale==0'`. PASS on a current main. When it is red, `.data.stale_rows` names the rows; that is the regen list.
- **Check.** `$V run bl-check -- baseline check --spells`, then `$V check bl-check '.status=="ok"'`. Exit 0 on a current main; exit 2 with `.error.code=="stale_baseline"` and the report in `.error.details` when a table has a stale row.
- **Scratch copy.** A selector reruns only its unit and keeps the rest of `--out`, but a missing `--out` makes every row missing. Copy the committed table first: `$V sh bl-seed -- 'mkdir -p out && cp "$VB_REPO/data/baseline/spell-lift.json" out/'`.
- **Dry run.** `$V run bl-dry -- baseline generate --spells --spell bane --fights 2 --dry-run --out out/spell-lift.json`, then `$V check bl-dry '.data.units==(.data.would_run|length) and ([.data.would_run[]|select(startswith("bane:"))]|length)==54 and ([.data.would_run[]|select(startswith("control "))]|length)==54'`. `--fights 2` differs from the committed 100, so bane's rows are stale and only their jobs are listed (108 units: the 54 panel-member jobs behind bane's 9 rows and their 54 control runs). At `--fights 100` it lists nothing: the rows are current.
- **One-spell regen into scratch.** `$V run --heavy bl-one -- baseline generate --spells --spell bane --fights 2 --threads 4 --out out/spell-lift.json`, then `$V check bl-one '.status=="ok"'`. About 2 s. The stderr line reads `445 rows reused from the committed table, 9 ran`. Prove only bane moved: `$V sh bl-one-diff -- 'diff <(jq -S ".spells|map(select(.id!=\"bane\"))" out/spell-lift.json) <(jq -S ".spells|map(select(.id!=\"bane\"))" "$VB_REPO/data/baseline/spell-lift.json") && echo "other spells unchanged"'`. Exit 0.
- **Stop and resume.** Restore the scratch copy, then `$V sh bl-stop -- 'timeout -s INT 2 "$BENCH" baseline generate --spells --spell bane bless --fights 20 --threads 4 --out out/spell-lift.json >/dev/null 2>stop.err; echo "exit $?"'` (exit 124, the table untouched). Run the same command without `timeout`: it finishes in about 4 s with `436 rows reused from the committed table, 18 ran`. The journal at `<out>.journal.jsonl` saves each panel-member job of a spell as it finishes, so a stop inside a spell reruns only the jobs that had not finished (`N rows reused from the journal` counts the jobs reused on a spell pass).
- **Exact rows.** `$V run --heavy bl-rows -- baseline verify --threads 4 --rows "$(for l in $(seq 1 20); do printf 'curve ogre level %s,' $l; done)lift sleep at level 1 for party level 1,panel hezrou single level 5"`, then `$V check bl-rows '.status=="ok" and .data.verified==22'`. The ogre's 20 cells, the sleep row and the hezrou panel member; about 2 s in release. It replaced the three `cargo test` regeneration tests.
- **Canary.** `$V run --heavy bl-verify -- baseline verify --sample 3 --seed 1 --threads 4`, then `$V check bl-verify '.status=="ok" and .data.verified==9'`. About 7 s. It exits 3 and names the rows when one moved.
- **Repo untouched.** `$V sh bl-untouched -- 'test -z "$(git -C "$VB_REPO" status --short data/baseline)" && echo "data/baseline untouched"'`. Exit 0.
- **Refusal.** `$V run bl-spells-seed --expect-exit 1 -- baseline generate --spells --seed 3 --out out/x.json`, then `$V check bl-spells-seed '.error.code=="invalid_argument"'`. PASS.

## Gotchas

- Without `--out`, `baseline generate` writes `data/baseline/*.json` relative to the working directory. Always pass `--out`, and never start a `--full` run to verify.
- `generate` and `panel` default to `min(cores, 4)` threads. Pass `--threads 4` or lower.
- A full regen takes about 17 min at 4 threads (estimated from 1-fight passes). Verification uses a one-spell selector into scratch. Report the stale rows instead (SKILL.md section 7).
- `bench baseline status` reads the embedded tables. After editing a data file, run `$V build` first or status describes the old embed; `status --tables data/baseline` reads the files on disk.
