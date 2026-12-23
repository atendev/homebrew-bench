# Spell lift

A user's agent runs `bench batch --test-spell <id>` to measure how much a spell raises the party's win rate against the spell panel, row by row, and where it places against SRD spells of its level in the committed spell baseline.

## Sub-features

- `lift-rows` returns one row per party level with `status`, `win_lift`, `control_win_rate` and `casts`.
- `lift-warnings` warns `Thin data` below 100 fights and `Stale spell baseline` when the rows it places against in `data/baseline/spell-lift.json` were measured with inputs that differ from the run's, `--fights` included. A different fight count is named as `this run's --fights is N`.
- `lift-files` writes `report.txt`, `lift.json` and sample logs.
- `lift-replay` reruns one sample with `--row`, `--member` and `--fight` and reproduces its log.

## How to get to it (user POV)

- `bench batch --test-spell <srd-id> --out <dir>` for an SRD spell.
- `bench batch --test-spell <id> --spell <file> --assumptions <file> --out <dir>` for a homebrew spell (homebrew-bench spell-batch.md).
- `bench batch --test-spell <id> --row <party level> --member <fixture>:single|group --fight <n>` to replay.

## Driving it with vb

Preconditions:

- A current run from `$V new <label>`.
- `$V doctor` shows the spell panel current. `--test-spell` still runs with a stale spell baseline and says so in `warnings`.

- **Run the lift.** `$V run --heavy lift -- batch --test-spell sleep --fights 2 --threads 2 --out out/lift`. Exit 0 in about 0.2 s.
- **Check the rows.** `$V check lift '.status=="ok" and .data.spell=="sleep" and (.data.rows|length)>=1 and (.data.rows|all(.status=="measured" or .status=="never_cast")) and (.data.rows[0].win_lift|has("mean") and has("low") and has("high") and has("fights")) and (.data.rows[0]|has("control_win_rate") and has("casts")) and (.data.warnings|any(startswith("Thin data")))'`. PASS.
- **Check the stale warning.** `$V check lift '.data.warnings|any(startswith("Stale spell baseline") and contains("--fights is 2 "))' 'expected: --fights 2 differs from the 100 the committed rows were measured at'`. PASS, on a current table too, so it says nothing about whether `spell-lift.json` needs a regen; `bench baseline status --spells` does ([baselines.md](baselines.md)). The same run at `--fights 100` on a current table has no such warning.
- **Check the files.** `$V sh lift-files -- 'test -s out/lift/report.txt && test -s out/lift/lift.json && ls out/lift/logs | head -3'`. Exit 0.
- **Replay a sample.** `$V sh lift-replay -- 's=$("$VB" out lift); f=$(jq -r ".data.samples[0].file" "$s"); r=$(jq -r ".data.samples[0].replay" "$s"); echo "$r"; ${r/#bench/$BENCH} | jq -j .data.log | diff - "out/lift/$f" && echo "replay log identical to $f"'`. Exit 0; the last line reads `replay log identical to logs/sleep-party-level-1-swarm-of-venomous-snakes-single-fight-0.txt`.

## Gotchas

- `--seed` is refused with `--test-spell`; the panel seeds are fixed.
- `--threads` defaults to 4. Keep it at 4 or lower.
- `sleep` has one row, so it is cheap. Heavier spells cost far more: shatter has 8 rows, and bane averages about 5 ms per fight at one thread. Stay with `sleep` unless the change is about another spell, and keep `--fights 2`.
- `.data.report_path` is `lift.json` and `.data.text_path` is `report.txt`.
- A `never_cast` row has no lift; it is not a lift of zero.
