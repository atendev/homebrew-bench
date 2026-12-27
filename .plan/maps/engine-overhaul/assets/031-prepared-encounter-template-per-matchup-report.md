# Prepared encounter template per matchup: decision report

| Question | Options | Choice | By |
|---|---|---|---|
| What is the template? | Whole pre-initiative `EncounterState`; or only entrants | `encounter::Template`: the `setup` state plus its `InitiativeOptions`. `setup` draws no RNG (only `RollInitiative` does), so the template is seed-free. | implementer |
| What varies per fight? | Anything beyond id and seed | Only `state.id` and `state.rng = RngState::new(seed)`, then the same `RollInitiative` step and the same `player_dice`/`reactions` reset as the old `build`. Draw order is unchanged. | implementer |
| Keep `build`? | Remove it; or keep it as `prepare` + `start` | Kept as `prepare(spec)?.start(id, seed)`, so live and tests use one path. | implementer |
| Template per what? | Per fight, per cell, per level | Per party level, built in `play`, `run_with_threads`, `run_fights`; `replay_fight` builds only its level. `BatchSpec` fixes monster, copies and party variant for a run. | implementer |
| Edits to `spell_lift.rs`? | Change `batch_spec`/`member_fights` | None needed: they call `batch::run_fights`, which now builds templates. | implementer |
| Proof the template draws nothing? | Assertion in code; unit test | Unit test `a_template_draws_nothing_and_starts_like_a_fresh_build`: template cursor is 0, and `start` equals `encounter::build` (serde equality) for two seeds with 2 monster copies. | implementer |

Equality, replay and timings: `assets/timings.md`, section `### 031`. 1052 bench-core tests pass.

Ticket 087: both clone sites it names (the `Entrant` blocks built in `fight`, and `add_snapshot`'s clone) are now off the per-fight path; they run once per level. `Template::start` still clones the state, which includes the snapshot blocks, so one block copy per fight remains. The master can close 087; a further cut would need shared (`Arc`) snapshots, which the 1000-fight timing does not call for.

Audit: single-mode Claude seat, round 1, APPROVE score 8. Two minor problems declined: (1) the serde-based equality test cannot see `#[serde(skip)]` fields, and the byte-identical table and log passes cover them; (2) the 1-fight passes show no speedup, which is by design and stated, the gain being at many fights per matchup. Gemini and GPT seats skipped (out of quota).

Repo gates used: repo `AGENTS.md` rules and the runner's audit gate; commit gate answered by the master's brief (commit, no question); CI steps 6 and 7 skipped by the master's brief.
