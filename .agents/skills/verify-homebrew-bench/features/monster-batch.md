# Monster batch

A user's agent runs `bench batch` on a homebrew stat block or an SRD fixture to see how it fares against the standard party: an effective CR, a comparison against its claimed CR, an HTML report, and sample fight logs that replay byte for byte.

## Sub-features

- `batch-report` returns `effective_cr`, `comparison`, `samples` and `engine_version`, and writes `report.html` and `logs/`.
- `batch-replay` reruns one sample from its `replay` command and reproduces its log exactly.
- `batch-errors` refuses an unknown monster with an error envelope (exit 1) and an unknown flag with plain stderr (exit 2).

## How to get to it (user POV)

- `bench batch <stat-block.json> --levels <n or a-b> --fights <n> --seed <n> --out <dir>` (homebrew-bench batch-mode.md).
- `bench batch <srd-fixture-id> ...` for an SRD monster.
- `bench batch <monster> --seed <n> --fight <index> --fights <n>` to replay a sample.

## Driving it with vb

Preconditions:

- A current run from `$V new <label>`.
- `$V doctor` exits 0.

- **Run the batch.** `$V run batch -- batch ogre --levels 5 --fights 20 --seed 1 --out out/batch`. Exit 0 in about 0.1 s.
- **Check the payload.** `$V check batch '.status=="ok" and .data.effective_cr != null and .data.engine_version != null and (.data.samples|length) > 0 and (.data.log_paths|length) > 0'`. PASS.
- **Check the files.** `$V sh batch-files -- 'test -s out/batch/report.html && ls out/batch/logs'`. Exit 0 and lists `ogre-level-5-fight-<index>.txt` files.
- **Replay a sample.** `$V sh batch-replay -- 's=$("$VB" out batch); f=$(jq -r ".data.samples[0].file" "$s"); r=$(jq -r ".data.samples[0].replay" "$s"); echo "$r"; ${r/#bench/$BENCH} | jq -j .data.log | diff - "out/batch/$f" && echo "replay log identical to $f"'`. Exit 0 and the last stdout line reads `replay log identical to logs/ogre-level-5-fight-80.txt` (seed 1).
- **Unknown monster.** `$V run unknown-monster --expect-exit 1 -- batch no-such-monster --levels 5 --fights 2 --seed 1`, then `$V check unknown-monster '.status=="error" and .error.code=="not_found"'`. PASS.
- **Parse error.** `$V run parse-error --expect-exit 2 -- batch ogre --bogus`. Exit 2, empty `.out`, and `.err` starts with `error: unexpected argument '--bogus' found`.
- **Keep the report.** `$V keep out/batch/report.html`.

## Gotchas

- The sample's `replay` string starts with `bench` and drops `--levels` and `--out`; the fight index alone selects the fight. Replace the leading `bench` with `$BENCH`, as above.
- A replay prints the log in `.data.log`; it writes no file. Compare with `jq -j` (no trailing newline added).
- Without `--seed` every run differs. Without `--out` reports go to `reports/<monster>-seed-<seed>/` under `$BENCH_HOME` or `./.bench`.
- Monster batch honors `--threads` (default 4, or the core count if lower). The thread count never changes the JSON, report or logs, so `--threads 1` and `--threads 4` runs of one seed must match byte for byte.
- Fewer than 100 fights per level adds a `Thin data` warning. That is expected for verification runs.
