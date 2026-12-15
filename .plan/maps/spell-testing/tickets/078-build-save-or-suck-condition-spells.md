---
id: 078
title: Build save-or-suck condition spells
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Model the highest-ranked SRD spells that apply a condition on a failed saving throw, with repeat saves where the text has them: Banishment, Hideous Laughter, Irresistible Dance, Blindness/Deafness, Phantasmal Killer, Flesh to Stone, Eyebite, Divine Word, Maze, Bestow Curse, Color Spray and Sunbeam.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket, as above. Repeat-save and concentration-tied durations already exist (053, 057, 058).
- Leave out and surface any spell the vocabulary cannot express: the Maze escape check, the Flesh to Stone three-save count, Divine Word hit-point thresholds, Eyebite per-turn retargeting, and Phantasmal Killer disadvantage are the likely ones.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-save-or-suck-condition-spells`, SHA at write time: see `git log -1` (last code commit 3e9d59f). Child of wayfinder-master, auto-mode, tag `wfm-spell-testing-078-1797223462`. Runner overrides: no Jev, no map.md edit, commit without asking, skip CI, write decision report to `assets/078-build-save-or-suck-condition-spells-report.md`, no unslop on it, never merge, push without force and open PR against `wayfinder/spell-testing-master` if the repo uses PRs.

Done: six spells in `data/spells/effects.json` (banishment, hideous-laughter, irresistible-dance, blindness-deafness, color-spray, sunbeam), five tests in `bench-core/src/spell.rs` (46 spell tests pass), engine 0.1.79 (Cargo.toml and Cargo.lock), CHANGELOG entry. Left out and to surface: phantasmal-killer (repeating damage on failed repeat save, fold into the Weird ticket 106), flesh-to-stone (three-save count), eyebite (retarget each turn, choice of effects), divine-word (`hp_gate` is never read by the engine), maze (Int Investigation Study-action escape, escape vocabulary is Str/Dex only), bestow-curse (choice of four curses). Also surface: a repeat save that costs an action (Irresistible Dance, free save modelled), a damage-triggered repeat save with advantage (Hideous Laughter), Sunbeam's later Lines.

Audit: two-seat auto (claude, gemini; gpt skipped, Copilot 18 credits). Round 1 used. Claude seat DISAPPROVE 7: blocking = Blindness/Deafness 1-minute cap undisclosed (FIXED in 3e9d59f with a clause and CHANGELOG words); minor = Irresistible Dance speed 0 is an approximation (decline: "dance in place" is Speed 0). Gemini seat hung 30 min with no output and was cancelled, no verdict. Diff file for seats: `assets/078-audit-diff.patch` (regenerate with `git diff 8bfe789 HEAD -- data/spells/effects.json bench-core/src/spell.rs CHANGELOG.md Cargo.toml`; delete it before the final commit or leave it out of the commit).

Left, in order:
1. Round 2: re-check with claude (dissenter) on the clause hunk, and gemini again (retry once; if it fails twice, drop it as skipped). Brief files above.
2. Regenerate baselines once: `nice -n 19 cargo run --release -p bench -- baseline generate --spells --threads 4` plus the curve/panel per 077's commit b0b1d22 (touched data/baseline/curve.json, spell-lift.json, spell-panel.json). Then `nice -n 19 cargo test --workspace --no-fail-fast` (the cli test `baseline_check_with_spells_compares_the_embedded_spell_table` fails until the regen) and `bench baseline status --spells`.
3. Write the decision report, set ticket status closed and Resolution, run the Timing close (`python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug spell-testing --ticket 078 --name 'Build save-or-suck condition spells' --ticket-file <this file>`), delete this Handoff section, commit, push, return DONE with the report format.

Read first: this ticket, `assets/077-build-plain-save-damage-spells-report.md`, `git show 3705ad8 --stat`.
