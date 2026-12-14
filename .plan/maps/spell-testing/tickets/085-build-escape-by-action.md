---
id: 085
title: Build escape by action
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the Condition `escape` key from 080: `{check: strength_athletics | dexterity_acrobatics | best, dc: spell}`. The creature spends its action on the check and ends only its own condition, using the stat block's `skills` entry or else the raw ability modifier. Add the live `escape` command and the batch rule (escape only when the condition factor 0.25 times the next-round plan value, the escape success chance and the chance of passing any zone save still due beats the best plan for the action).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- No shipped entry uses it, so no baseline regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/spell-testing-085-escape-by-action`; SHA is the `wip:` commit on top of 3e5336e. Audit round: 0 (no council yet). Tag `wfm-spell-testing-085-1797223462`. Jev audit is skipped (parent ran it).

**Done (compiles, 8 engine + 5 tactics tests pass):**
- `effect.rs`: `ConditionEffect.escape: Option<Escape>`, `Escape{check: EscapeCheck(strength_athletics|dexterity_acrobatics|best), dc: EscapeDc(spell|fixed(n))}`. `check_repeat_dc` refuses `spell` outside a save's `on_failure` and `fixed < 1`.
- `encounter.rs`: `ConditionInstance.escape`. `engine.rs`: `bind_escape_dc` in `resolve_save` turns `spell` into `fixed(save dc)`; `StepRequest::Escape{actor_id, condition}` -> `escape()` (action, d20 + `escape_modifier` vs `escape_dc`, skills entry matched case-insensitively else raw ability mod, ends the first escapable instance, events `escape` and `condition_end`). Tests in `engine/tests/escape.rs`.
- `live.rs` `Command::Escape{actor, condition}`; `bench/src/main.rs` `bench escape ACTOR [--condition NAME]`.
- `tactics.rs` `choose_escape` + `EscapePlan` + `check_success`; `batch.rs take_turn` calls it first in the Action section. Rule: factor x next-round plan score with condition removed x check chance x zone pass chance, must beat best plan score. `zone_pass_chance` returns 1.0 (zones not built; ticket 084).
- Decided: no engine version bump and no policy version bump (baselines pinned at 0.1.77, ticket says no regen). Master bumps at merge if wanted.

**Left, in order:**
1. Live test in `live.rs` tests (near `disengage_stops_provocation...`): `Command::Override` on `{GOBLIN}.conditions` with `[{"condition":"restrained","duration":"permanent","escape":{"check":"best","dc":{"fixed":1}}}]`, then `Command::Escape`; check line, undo, replay matches. A CLI test in `bench/tests/cli.rs` (pattern: `nimble_escape_disengages...`) with `bench override` then `bench escape`.
2. A batch test in `batch.rs` tests: take_turn logs `DECISION ... escape restrained` for a restrained creature with nothing in reach.
3. Docs: CHANGELOG.md Unreleased entry (no version number), CONTEXT.md term "escape", ADR 0005 note or a short new ADR 0026 if 084 has not taken it, `.agents/skills/homebrew-bench/SKILL.md` live command list, JSON schema file if one is committed (grep schemas for `ends_on_damage`).
4. Run `nice -n 19 cargo test --workspace`; fix any failure.
5. Council audit (`council-audit` skill; five rounds max), decision report at `.plan/maps/spell-testing/assets/085-build-escape-by-action-report.md`, resolution in the ticket, `wf-time.py close`, commit, push, open PR against `wayfinder/spell-testing-master`.

**Surfaced (for the master):** Wire the zone save chance into `tactics::zone_pass_chance` | task | blocked by Build zones (084). Known limits to put in the ADR: no ability-check dispositions (Poisoned), no Haste extra-action escape, `zone_pass_chance` is 1.0.

**Read first:** `bench-core/src/tactics.rs` (`choose_escape`), `bench-core/src/engine.rs` (`fn escape`), `bench-core/src/engine/tests/escape.rs`.
