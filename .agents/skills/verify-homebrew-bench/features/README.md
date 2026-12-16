# homebrew-bench verification map

This directory is the maintained source for verifying what `bench` users see. Read this index before driving the CLI, then use the matching feature file as the recipe. Commands are literal; keep quoted ids and flags unchanged.

## Baseline preconditions

- Run from the repo root with `V=.agents/skills/verify-homebrew-bench/scripts/vb`.
- `$V build` reports the release binary current, and `$V doctor` exits 0.
- `$V new <label>` has made a run. Every recipe below assumes that run is current and starts with an empty scratch `BENCH_HOME` and working directory.
- The SRD fixtures `ogre`, `knight` and `mage`, the spell `sleep`, and the standard party at level 5 exist in the embedded data.

## Driving conventions

- Run bench only through `$V run <step> -- <bench args>`. Run file setup, diffs and file checks through `$V sh <step> -- '<shell>'`.
- Assert on JSON fields with `$V check <step> '<jq filter>'`, never on prose in `message` or `text` unless the recipe says so.
- Always pass `--seed` to `batch <monster>` and `start`, and `--out out/<name>` to every `batch` and `baseline generate`.
- Use `$V run --heavy` for anything that may take more than a few seconds (spell lift, baseline generate).
- Recipes can share one run. Step names must be unique within a run when you want to `check` them later.

## Proof and skip reporting

- CLI proof is the command, stdout, stderr and exit code, all saved by `vb` under `.bench/verify/<run-id>/evidence/`.
- A mutation proof includes a second read-only view: `state` after `action`, the log file after `batch`, the replay diff after a sample.
- Record the feature file and the entry point you used. Do not report an entry point as verified through a different path.
- Report a journey you could not run with the attempted command and the unmet precondition.
- Finish with `$V clean` and quote the counts from `evidence/summary.txt`.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph describing the user-visible behaviour, then exactly four H2 sections: `Sub-features`, `How to get to it (user POV)`, `Driving it with vb`, `Gotchas`. The driving section starts with `Preconditions:` and pairs each user action with an exact command and the observable result.

## Features

- [Monster batch](./monster-batch.md): a stat block report with effective CR, sample logs, byte-identical replay, and error envelopes.
- [Live encounter](./live-encounter.md): a turn-by-turn fight with move, action, state, undo, end-turn, replay, log and end.
- [Spell intake](./spell-intake.md): a homebrew spell file validated with a stat block, its cast card, the SRD id clash, and a cast in a live fight and a batch.
- [Spell lift](./spell-lift.md): `batch --test-spell` rows with lift intervals, warnings, report files and a replayed sample.
- [Baselines](./baselines.md): `baseline status --spells`, a tiny curve regen into scratch, fingerprints against the committed table, and `data/baseline/` left untouched.
