---
id: 067
title: Build spell-cast reaction effect pricing
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the decision from [Spell-cast reactions that counter nothing](052-spell-cast-reactions-that-counter-nothing.md): batch scores each spell-cast reaction as `p × V + E` and takes the option with the best net over reserve, use and cost (policy v10).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 052 first ("The rule", "Build", "Acceptance", "Records"), then its decision report: [../assets/052-spell-cast-reactions-that-counter-nothing-report.md](../assets/052-spell-cast-reactions-that-counter-nothing-report.md).
- Blocked by [Build shared-pool counter pricing](064-build-shared-pool-counter-pricing.md): both edit `decide_counter` and the policy version, and 052's net uses 051's `use` term.
- The build first confirms what the engine does with a melee reaction attack on a caster the reactor is not engaged with, as the Build paragraph of 052 says.
- Acceptance: baselines regenerated with no win change in any cell. This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063, 064).
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/spell-cast-reaction-effect-pricing-1` (pushed), build commit `e11df54` on base 142addc. Tag `wfm-spell-testing-067-1796825492`. Council rounds used: 0. Context at handoff: 127k (2nd thread).

**Done and verified:**
- Engine 0.1.70 (`action_refusal`, `reaction_refusal`) and policy v10 (`decide_counter` with `S = p × max(V,0) + E`, `reaction_effects_value`), as the first handoff described.
- 9 new unit tests in `tactics.rs` (all of 052's Acceptance list: damage-only taken/held, cheaper rider no longer hides Counterspell, Counterspell + rider adds E, E>0 priced against a cast worth 0 while pure counter holds, equal-net keeps cheapest key, limited non-counter pays cost+use, cast reaction scores on caster, heal scores negative and is not taken, refused option never taken) and 1 engine test (melee reaction attack on an unengaged caster resolves; event kind `attack`).
- Baselines regenerated with `nice -n 19 target/release/bench baseline generate --threads 4`, then `baseline panel`, then `generate --spells`, rebuilding between. Diff vs old: curve 0 cells moved, 0 wins changed; panel and lift only `policy`, `policy_version` 9→10, `engine_version` 0.1.69→0.1.70. Control cells (Lich, Mage, Archmage) unchanged. Old copies in the scratchpad `old/`.
- ADR 0019 as-built bullet, CHANGELOG entry, `batch-mode.md` (v10, effects term, `+ effects` reason line) written. No "unmeasured" report warning exists to drop (grep hits are unrelated spell_lift code).
- Full `nice -n 19 cargo test -- --test-threads 4`: all pass (766 lib, 39 + 10 + 10 + 10 + 5 integration).

**Left, in order:**
1. Council audit round 1 of 5 (`council-audit`, auto mode; read `~/.claude/skills/council-audit/SKILL.md`). Give seats file paths, not diffs: `git diff 142addc -- bench-core docs .agents CHANGELOG.md`, the 052 Resolution and its report. Judge against 052's Rule, Build and Acceptance.
2. Decision report to `.plan/maps/spell-testing/assets/067-build-spell-cast-reaction-effect-pricing-report.md` (no unslop). Decisions: value an unengaged melee reaction attack as resolved (engine has no check, ADR limit, surfaced engine grilling ticket); the policy asks the engine's own refusal predicate; no new constant; ties by cheapest key then first offered; refused option dropped unscored.
3. Commit with the report, push without force, PR against `wayfinder/spell-testing-master`, link it. Skip CI.
4. Timing close, resolution into this ticket (delete this Handoff), commit, report DONE.

**Surfaced:** Engagement on a reaction melee attack | grilling | blocked by Build spell-cast reaction effect pricing.

**Read first:** this file, `git diff 142addc --stat`, 052 Resolution.
