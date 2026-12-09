---
id: 064
title: Build shared-pool counter pricing
type: task
mode: AFK
status: open
blocked_by: [066]
claimed: true
---

## Question

Build the decision from [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): a counter from a per-day pool shared with a reserve-priced reaction also pays a use cost equal to the reaction reserve (policy v9).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Read the Resolution of 051 first ("The rule", "Fallback", "Acceptance yardstick", "Records"), then its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md) and the evidence file [../assets/051-counter-ab-evidence.md](../assets/051-counter-ab-evidence.md).
- Edit `decide_counter` and the reason line. Bump the policy to v9 and the engine version. ADR 0019 gets the "as built" bullet 051 describes.
- Acceptance is the same-engine A/B yardstick in 051, with the gated rule first and the ungated fallback if it misses. If the fallback also misses, stop and surface a grilling ticket on counter pricing instead of tuning a constant.
- This is a regen ticket: do not batch it with the other regen tickets (048, 050, 062, 063). [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) waits for it because both edit `decide_counter` and the policy version.
- Regenerate baselines with `nice -n 19` and `--threads 4` or lower, and diff every cell.

## Stopped

The A/B yardstick missed after the fallback. See [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md) and [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md). Not resolved; branch t3/shared-pool-counter-pricing-auto holds the gated build, tests green.

## Resolution

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3A63737091-d8d5-4147-a69d-687ead28757a%3Adelegate-task%3Ab09c8237-2bbc-49f3-b646-49b06e833203 | branch t3/shared-pool-counter-pricing-auto

## Handoff

Branch t3/shared-pool-counter-pricing-build (new branch from 3dbed93; the old -auto worktree is retired). Council round 0 (no audit yet). Tag wfm-spell-testing-064-1796825492; context hit 152k.

Done (all committed in the wip commit that carries this section): gated use charge; cast origin (`Reactions.origin`, `WindowTrigger::SpellCast.origin`, set in the action loop in engine.rs and restored); `cast_value` returns `(f64, bool)` with the 1x redo rule and the `revive 1 round` reason tag; unit tests in tactics.rs and engine.rs; ADR 0019 as-built bullet; batch-mode.md; CHANGELOG entry; A/B evidence appended to assets/064-counter-ab-evidence.md; regenerated curve, spell-panel and spell-lift (binary rebuilt, `baseline status` fresh).

Results: gated counters-on equals variant A (Mage 53, 548, 816; Archmage L5-8 317, 447, 530, 823). Yardstick passes with the gated rule, no fallback: Mage -3, +3, -7; Archmage L5-9, 11, 12 +3, +17, -6, +21, +7, +18, +14. Lich cell L16 moved (3 to 4 wins); Lich A/B L15-17 = -2, +5, -57, in bound. The curve moves 3 fixtures (Mage 7 cells, Archmage 15, Lich 1).

Left, in order:
1. Two failing tests in `cargo test --workspace -- --test-threads 4`:
   a. `live::tests::a_state_saved_before_srd_clause_events_replays...` (bench-core/tests/data/pre-srd-clauses.json). Command 0 now diverges: the pending spell-cast window serializes `origin`, so the state hash changes. Check `game_hash` input; likely make `origin` `#[serde(skip)]` (or exclude it from the hash) so old saves replay. Then confirm the live prompt still works.
   b. `batch::tests::a_countered_party_cast_counts_as_a_cast_and_as_countered` (batch.rs ~1727): Mage L5, 20 fights now counters no party cast under v9. Widen (more fights or another level) so a counter occurs; do not change policy.
2. Rerun full tests (nice -n 19, --test-threads 4); rebuild release and confirm `baseline status` still fresh if serde change alters nothing. Scripts: scratchpad ab.sh (may be gone).
3. Skill docs check; report at assets/064-build-shared-pool-counter-pricing-report.md (existing file is the old STOPPED report; rewrite it, no unslop), decisions: origin on window, 1x gate via ability_ready, nested actions keep outer origin, legendary casts keep 2x, no fallback needed.
4. Council audit, 5 rounds max, from round 1.
5. Commit, push (no force), PR against wayfinder/spell-testing-master, link_pull_request. Skip CI. Timing close (wf-time.py), record Resolution in ticket (delete this section), commit, push, return DONE.

Files to read first: bench-core/src/tactics.rs (cast_value, decide_counter), engine.rs (origin in action loop), reaction.rs.
