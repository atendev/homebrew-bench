# 235 six-member panels: build report

## What was built

- Up to six members per shape, kept while in the band. `bench baseline panel --repick` picks all of them again.
- The two shapes weigh the same in win lift, casualty change, control win rate and interval. Plain mean inside a shape.
- A row stores the member it leans on when leaving it out moves the win lift by more than 0.05, and the report prints it for the tested spell and its neighbours.
- The report counts a shape short of six. ADR 0020, `CONTEXT.md`, the spell-batch guide and the changelog say so.

## Regen

- Panel: repicked from current cells, no fights. Six groups at every level; singles 6 at levels 1 to 11, 3 at 13, 2 at 15, 5 at 17.
- Before the lift regen, `bench baseline status --spells` named all 448 lift rows that store a control win rate stale.
- Lift table: 520 rows and 147 control runs ran in about 14 minutes at 4 threads. 384 measured, 64 never cast, 72 not measured.
- Against the old table: 380 rows with a lift on both sides, median move 0.005, largest 0.068, none over 0.1.
- No row leans on one monster. The largest pull recomputed for Fireball, Banishment and Hideous Laughter is 0.042 (adult gold dragon, Banishment, level 13), which matches 234.

## Checks

- `cargo test`: 1676 pass. The new keep test fails when the old members are not passed in.
- `bench baseline status --spells`: current, 0 stale.
- `bench baseline verify --sample 40`: 120 rows verified.
- Clippy: warnings only in lines this change did not add.
- `scripts/slow-tests.sh`: no lib or cli test over 10 s.

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Plain `--full` on every level | keep members, pick afresh | picks afresh, since it starts from no prior panel; stated in the help and ADR 0020 | build |
| Unit of the "leans on" figure | 234's example `+0.01`, the report's percentage points | points, `+1.0`, like every other lift in the report | build |
| Order of members | kept first, nearest 60% | nearest 60%, so selecting again gives the same panel | build |
| `--repick` with `--level` | all levels, chosen levels | chosen levels only | build |
| Version number | bump here, leave to master | left to the master | build |

## Audit

Council of one, round 1: Claude Opus 5.6 approved (8). Gemini was skipped (5-hour window at 1%) and GPT was skipped (17 Copilot credits). Four minor problems, all fixed: the `--full` help text, a test that a stale level keeps its members, tests of the new report lines, and one out-of-date sentence in ADR 0020. None declined.
