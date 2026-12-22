---
id: 067
title: Feature hooks for turn start and turn end
type: task
mode: AFK
status: done
blocked_by: [044, 057]
claimed: true
---

## Question

Feature logic for summons, zones, delayed effects and repeats is written inline in the engine's generic turn code. Every new feature edits those generic functions. Move it behind per-feature hooks, called from one fixed list in today's order.

## Done when

- [ ] `on_turn_start` and `on_turn_end` hooks exist in the summon, zone, delayed and repeat-save modules. One fixed list calls them.
- [ ] `finish_turn` and `start_next_turn` name no feature. A grep for `summon`, `zone`, `repeat` and `delayed` inside those two functions finds only the hook list.
- [ ] Equality pass on all three tables, and a canary sample passes.
- [ ] Tests are unchanged and pass.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: Q12 (first half).
- Sites at 1177f6e: `finish_turn` resets summons and repeats (`engine.rs:2654-2659`); `start_next_turn` runs zone and delayed logic (`engine.rs:2785-2857`). After ticket 042 both are in `engine/turn.rs`.
- Risk: hook order must match today's inline order exactly, or RNG use shifts and fights change. Write the list in the order the code runs today, and say in the report how the order was read off.
- Needs a quiet window against the `spell-testing` map: its tickets add feature logic to these same functions.
- Baseline: moves no numbers. No regen.

## Resolution

`finish_turn` and `start_next_turn` now call `run_hooks` at eleven named `TurnPoint`s; the summon, zone, repeat-save and delayed modules each hold `on_turn_end` (summon only end) and `on_turn_start` hooks, listed in `ON_TURN_END` and `ON_TURN_START` in `engine/turn.rs`. Order is read off the old inline code point by point. Equality pass (`--fights 1 --threads 4`, fast binary before and after): panel, curve and spells byte-identical; `verify --sample 20` 60 rows ok; 1142 bench-core tests and the bench tests pass. Council round 1: claude 9, gemini 8 APPROVE, three minor declined. Report: `assets/067-feature-hooks-for-turn-start-and-turn-end-report.md`.

Timing: wall 20m, active 18m, user 0s, wait 1m, blocked 0s | implement 10m, audit 6m (1 round), implement-tests 3m | tools 30 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 114k | cost $1.01 sonnet-5-5 + $0.01 haiku-5-5
