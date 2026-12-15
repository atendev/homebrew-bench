---
id: 091
title: Build summoned combatants
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build creature summons from 081: a `summon` effect with an inline stat block template (numbers may name the cast level, spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus; the loader refuses any other reference or non-integer result), the 10-combatant cap checked at the largest input values, initiative slot directly after the summoner, `command: free | bonus_action`, the vanishing terminal state, the win check, no casualties, RNG order, live and batch control, per-cast diagnostic credit, CONTEXT.md terms and the ADR "Summoned combatants" at the next free number. Engine and live.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Baselines move only in version fields. No baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-summoned-combatants-auto-3`, code SHA 354b15d (handoff 3 of this ticket's children; a fourth means too big). Work in `bench-core/src`. ADR number is 0026 (084 takes 0025). Cargo with `nice -n 19`. Full `cargo test --workspace` passed before round 1 fixes; lib summon tests pass after.

**Done and committed**: engine steps 1 to 4, batch test, live (party summon takes user dice under Ask in `player_roll_in`, digest `summoner`/`summon_spell`/`summon_command`/`commanded`, live tests), no-summon RNG pin (`a_fight_with_no_summon_draws_as_it_did_before_summons`, captured at base 8bfe789), `docs/adr/0026-summoned-combatants.md`, CONTEXT.md terms (Summon, Summoned combatant, Vanished, Commanded), CHANGELOG entry. No version bump (precedent ticket 085; no shipped entry uses summon, so the engine stays 0.1.78 and baselines do not move).

**Audit**: round 1 used. Council is two-seat auto (claude haiku + gemini-4-neon; gpt skipped, Copilot credits 18 <= 20). Claude seat: DISAPPROVE 5. Gemini seat: no reply (cancelled at handoff). Ledger from claude:
1. blocking, batch never plays `command`: REBUT, that is ticket 092 "Batch policy for summons" (081 decision, blocked by this ticket).
2. blocking, `tag_summon` only entered Area: FIXED in 354b15d (now mirrors `check_summons`), test added.
3. minor, non-concentration spell duration not tracked: documented in ADR "Spell end"; decline with that reason.
4. minor, death-save death skipped `vanish_summons`: FIXED, test added.
5. minor, heal_amount doc comment misplaced: FIXED.
6. minor, dead `let _ = Inputs::LOW`: FIXED.

**Left, in order**
1. Run `cargo test --workspace` once.
2. Council round 2, fresh seats (claude haiku via Agent; gemini via delegate_task, cancel past 10 minutes). Brief: /tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-1e2fca59-15f5ab26cb059e2c/0324e8ed-940e-44ea-9019-035a3af5b426/scratchpad/brief1.txt (may be gone; rewrite from the ticket Question and 081 decisions 3 to 16). Give the full diff `git diff 8bfe789 -- . ':!.plan'` saved to a file, plus ledger rows. Tell them ticket 092 owns batch `command` planning. Rounds 2 to 5 left.
3. Write the decision report `.plan/maps/spell-testing/assets/091-build-summoned-combatants-report.md` (no unslop), run the timing close (`python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug spell-testing --ticket 091 --name 'Build summoned combatants' --ticket-file <ticket file>`), replace Resolution, delete this Handoff section, commit.
4. Push (no force), PR against `wayfinder/spell-testing-master`, link it, return DONE. No CI, leave map.md alone. Surfaced: none so far (092 exists).

**Read first**: ADR 0026, engine.rs `tag_summon`, `summon_action`, `vanish`, `roll_death_saves`; batch.rs tests `a_standing_summon...`.
