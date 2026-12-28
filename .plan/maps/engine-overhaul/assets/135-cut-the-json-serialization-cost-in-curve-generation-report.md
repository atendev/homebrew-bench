# Ticket 135 report

## Result

`Template::start` (`bench-core/src/encounter.rs`) now calls `engine::step_events` instead of `engine::step`. `step` turns the whole encounter state into a JSON value (the response digest), and `start` threw it away, once per batch fight. The curve pass at the committed 100 fights per cell is 20% faster (144.6 s to 115.9 s at 4 threads; see `timings.md`).

## The four callers

Stacks re-read from ticket 109's "after" curve profile (`--fights 1`, 33,309 samples, 25.3% with `serde_json`).

| Caller in the ticket | What it serializes | Do batch runs need it? | Outcome |
|---|---|---|---|
| `engine::step` (8.6%) | The whole `EncounterState`, as `StepResponse.digest`. Only reached from `Template::start` rolling initiative. | No. The response is dropped. | Cut. |
| `Template::start` (1.9%; 2.6% by my grouping) | Nothing of its own: it is the drop of that same digest value. | No. | Gone with the cut. |
| `StatBlockSnapshot::from_stat_block` (8.2%) | Each stat block, to compute its snapshot hash. Reached from `encounter::setup` via `add_snapshot`. | Yes. The hash is part of the saved state, and `add_snapshot` and `engine/summoned.rs` compare it to tell same-id blocks apart. | Left. |
| `tamper_hash` (2.8%) | The bytes of that stat block value. These samples sit inside `from_stat_block`. It is not a separate caller: the batch path never hashes the whole state. | Yes, as above. | Left. The function is untouched. |

## Why the snapshot hash is left

`setup` runs once per fixture and party level, when the template is built, and the fights of that cell clone it. Its share in the profile (about 11% with the hash) is a `--fights 1` figure. At the committed 100 fights per cell it is paid once per 100 fights, so on the order of 0.1% of the pass. A cache across cells or a lazy hash would add state or change a stored type for that.

`tactics` also calls `add_snapshot` on a cloned state when it prices a summon (`engine/query.rs::state_with_summon`). It does not appear in the curve profile's `serde_json` stacks, so it is not touched.

## Checks

Before = ded3ffcb, after = with the change.

- Equality pass at `--fights 1 --threads 4`: curve, panel and spells tables byte-identical.
- `bench baseline verify --sample 20 --threads 4` (release, after): 60 rows, 26,390 fights, seed 1798441421, all verified.
- `bench baseline check --spells`: exit 0.
- `cargo test --no-fail-fast`: 1,562 passed, 0 failed, 6 ignored.
- `cargo clippy --all-targets`: only warnings, none from the changed line.
- No test added: behaviour does not change, and no simulation test changed, so `slow-tests.sh` was not run.
- No rules epoch bump or rules vintage step: no outcome can move.

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| How to drop the digest | call `step_events`; add a flag to `step` | `step_events`, which already exists for batch runs | agent (auto mode) |
| Snapshot hashing | cache across templates; lazy hash; leave | leave | agent (auto mode) |

## Audit

Council APPROVE in round 1. claude (claude-opus-5-6) 9, gemini (gemini-4-neon) 10, no problems raised, none declined. gpt skipped: 17 Copilot credits left, at or under the 20 floor.
