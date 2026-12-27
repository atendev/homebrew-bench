# 026 decision report

| Decision | Options | Choice | By |
|---|---|---|---|
| Shared lock path | `target/.heavy-job.lock` per checkout; `<git-common-dir>/heavy-job.lock` | The git common dir, resolved with `realpath`. `vb` and `clean-target.sh` use it; `regen.sh` inherits it through `vb build`. | implementer |
| Doctor row counts | reasons only; `rows.stale of total` | Print `N of M rows stale` for the curve and spell baseline. The panel has no row count in `status` (085 owns the row type). The "known stale on main" note is removed: main is green. | implementer |
| One-spell journey | `--spell bane` into an empty `--out`; into a copy of the committed table | Copy first. A selector with no prior `--out` leaves every other row missing, so all run. `--fights 2` makes bane's rows stale (54 units, 9 rows) and nothing else. | implementer |
| Stop and resume evidence | claim the journal reuses rows after an interrupt; document what ran | The interrupted run (exit 124) left the journal empty: it saves finished spells, and the two-spell pool interleaves. The docs say so. The rerun finished with 435 reused and 18 ran. | implementer |
| Regen trigger wording | whole-table rebuild; "the rows status names" | The rows status names. A rule change that moves no input bumps `RULES_EPOCH` (ADR 0033). | implementer |
| AGENTS.md | keep the paragraph; five bullets | Five bullets: stale rows only, the script and cap, no hand edits and the canary, the epoch, the lock. | implementer |
| Out of ownership | edit "ignores --threads" lines | Left alone; 021 corrects them. | implementer |

Audit: council single-mode (claude), round 1, APPROVE 8. Two minor problems fixed: the 54 units versus 9 rows wording, and a note that `regen.sh` takes the shared lock through `vb build`. None declined.

Evidence: scratch run `.bench/verify/20261217-004140-baselines` (status, dry run, one-spell run, stop and resume, `verify --sample 3 --seed 1` verified 9 rows, `data/baseline` untouched). It holds one FAIL line for an exploratory step with a bad fixture id. `cargo test -p bench --test skill`: 5 passed.
