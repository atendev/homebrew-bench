---
id: 133
title: Build on-hit damage riders
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build 125's builds B1 to B3 vocabulary: the `extra_damage` timed-modifier rider (`from: source` marks and `from: bearer`), crit doubling, `extra_dice` reaching the rider's dice, the `weapon` and `melee_weapon` attack filters, the Hex and Hunter's Mark entries, mark-before-Action, the recast rule, and batch valuation of a mark. Follow 125's Resolution for the shape, order, tests, ADR and policy bump.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [125 On-hit damage riders: Hex, Hunter's Mark and Divine Smite](125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite.md) (report: ../assets/125-on-hit-damage-riders-hex-hunters-mark-and-divine-smite-report.md) (build B1).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-on-hit-damage-riders-3` (from `17d0ecc`), SHA: see `git log -1`. Handoff 3 of this ticket. The build, docs, regen and tests are done; only the audit tail and the paperwork are left. Full `nice -n 19 cargo test --no-fail-fast` passes (986 bench-core tests, baselines current). Audit rounds used: 1 (claude/haiku 7, gemini 7, gpt skipped: Copilot credits 18).

**Done this thread:** policy 17, engine 0.1.84, CHANGELOG, ADR 0012 amendment, ADR 0031, CONTEXT terms "damage rider" and "mark", one regen (curve, panel, spell lift; 166 of 435 old spell-lift rows moved, none by more than 0.05 win lift; hex and hunters-mark rows new), then the round 1 fix commit.

**Round 1 ledger** (brief at `assets/133-audit-brief.md`; both seats got the full diff against b8ca2ff)
1. blocking, claude+gemini: the repeat path set `by_spell` false, so a `weapon` rider fired on a repeated spell attack. Also zone moments and delayed effects. FIXED: `resolve_spell_effect` helper (engine.rs, used by zone.rs and delayed.rs) and `replace(&mut state.by_spell, repeated.is_some())` at engine.rs:422; tests `a_repeat_is_a_spell_attack_so_a_weapon_rider_skips_it` (fails without the fix) and `an_attack_a_spell_makes_outside_its_cast_never_carries_a_weapon_rider`.
2. minor, gemini: no test for a save or a 0-HP hit. FIXED: two tests in riders.rs.
3. minor, claude+gemini: policy passes `a.reach.is_some()` as `engaged` (tactics.rs ~2258). REBUTTED/documented: known bias in ADR 0031; no shipped entry uses `weapon`/`melee_weapon`.
4. minor, claude: `AttackFilter::matches` ignores by_spell. DECLINED: no caller sets `weapon`; one seat.
5. minor, claude: weak Necrotic assertion in batch.rs. FIXED.

**Left, in order**
1. Round 2 council (claude `haiku` + gemini `gemini-4-neon`, `runtimeMode: auto-accept-edits`, file-read-only brief; cancel gemini after 10 min). Give each the round 1 reply, its ledger rows and the fix hunks: `git diff 17d0ecc..HEAD -- bench-core docs` (write it to an untracked `.audit-133-r2.diff` in the worktree and delete it after). Both seats must drop problem 1.
2. Decision report `assets/133-build-on-hit-damage-riders-report.md` (no unslop): decisions (vocabulary per 125, the `by_spell` flag in `EncounterState`, `resolve_spell_effect`, mark valuation top-opponent only, version numbers 0.1.84/ADR 0031/policy 17 chosen by the master), audit verdicts, declined minors.
3. `python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug spell-testing --ticket 133 --name 'Build on-hit damage riders' --ticket-file <this file>`, then write the resolution (delete this section), commit, push without force, PR against `wayfinder/spell-testing-master` if the repo uses PRs, return DONE.
4. Surfaced follow-ups to return: "Move a Hex or Hunter's Mark mark after its target drops" (blocked by 094 closed, this ticket); "Value a mark across every target the Action plan hits" (the top-opponent-only bias).
