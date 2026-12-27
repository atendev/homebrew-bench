# 054 main.rs: one file per command group: decision report

Branch t3/main-one-file-per-command-group. Auto mode, single-mode council (Claude seat).

## Decisions

1. **Where the moved code goes.** Options: follow the ticket's line table, or place by current function names (the file drifted after tickets 017, 021, 022). Chose current names. Implementer.
   - `cli.rs`: all clap types and `BatchArgs`.
   - `encounter_cmd.rs`: `coded`, `read_stat_block`, the `parse_*` helpers, `run` (the dispatcher), `prune`, `check_rule`, `open`, `run_spell`, `step`.
   - `batch_cmd.rs`: `batch_error` through `run_party`.
   - `reference_cmd.rs`: `write_reference` through `stamp_curve`.
   - `schema_cmd.rs`: `run_schema`, `command_catalog`.
2. **The ticket's baseline arms.** Already moved by ticket 017 (`run_baseline` is a thin dispatcher); only the helpers remained in `main.rs`. Moved them as `reference_cmd.rs`. Implementer.
3. **Where `run` goes.** It is a 180-line dispatcher across all groups. Options: keep in `main.rs` (breaks the 150-line goal), or put in `encounter_cmd.rs`. Chose `encounter_cmd.rs`, since most arms are encounter commands and the rest delegate. `main.rs` keeps `main`, `ok`, `cwd`, `config` (68 lines). Implementer.
4. **Moves are pure.** Text cut by script (`mv.py`, line ranges), not retyped. Only additions: `pub(crate)` on moved items, `pub(crate)` on fields of moved structs, `use` headers. One commit per cluster, each compiled alone.
5. **Import repointing.** `generate.rs`, `verify.rs`, `reference_cmd.rs` now import from the real modules instead of through `main.rs`.
6. **Duplicates removed** (separate commit):
   - The local `write` closure in `run_batch` is gone; `write_text` serves both.
   - One `write_logs(dir, logs)` helper replaces both log-write loops (create `logs/`, write each, return paths).
   - One `invocation(args, monster)` helper replaces both `Invocation` literals.
   - `"monsters"` in `parse_entrant` is `batch::MONSTER_SIDE`.
   - Behaviour note: `run_batch` now writes the logs before `report.html` (was after). Same files, same JSON.
7. **Not done:** `"monsters"` at `bench-core/src/pre_cast.rs:427` is in bench-core, owned by no ticket here, outside this ticket's text. Left alone.

## Verification

- `bench help --json` before (release build at the start) and after: byte-identical (cmp).
- `cargo test -p bench`: 70 pass, 0 fail (includes the skill-docs test).
- Journeys with `vb`, release build: monster batch (report, files, replay, unknown monster, parse error), spell lift (rows, files, replay) and live encounter (start to end, undo, replay): all PASS.
- `main.rs`: 1,592 -> 68 lines.

## Audit

See the ticket file and the final report for the verdict.
