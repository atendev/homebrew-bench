---
id: 064
title: Reaction decider behind a rules-owned interface
type: task
mode: AFK
status: closed
blocked_by: [042, 048]
---

## Question

The rules side calls the policy: the engine asks a reaction decider, and the decider forwards to `tactics::decide_reaction`. That makes a cycle (encounter to reaction to tactics to engine) and blocks any crate split. Make the decider an interface the rules side owns, with two adapters: the policy in batch, the prompt in live.

## Done when

- [ ] The engine, `encounter.rs` and the reaction types import nothing from `tactics`. A grep proves it.
- [ ] `reaction.rs` is gone: its eight public types live with the engine, and the decider is the new interface.
- [ ] Equality pass on all three tables.
- [ ] Live saves load and replay as before. The verification skill's live journey passes, including a reaction window.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A8 (first pre-move), A12 (`reaction.rs`), the seam survey in the architecture audit.
- Sites at 1177f6e: `encounter.rs:520` holds `Reactions` with `ReactionDecider::Policy(PolicyConstants)`; `reaction.rs:88, 101` call `tactics::decide_reaction`; `engine.rs:2477-2479` calls the decider.
- Watch the save format. `EncounterState` is serialized and it holds the decider today. A trait object cannot be serialized, so keep a serializable tag in the state and resolve the adapter at run time. Committed saves must still load.
- The decider must be asked at the same points with the same inputs, so RNG use does not shift.
- Baseline: moves no numbers. No regen.

## Resolution

Done. `reaction.rs` is gone. Its eight public types (`WindowTrigger`, `ReactionOption`, `ReactionWindow`, `ReactionAnswer`, `Decision`, `ReactionDecider`, `Reactions`, `ReactionFault`) live in `engine/decider.rs`, re-exported from `engine`. `ReactionDecider` is now a trait the engine owns, with three adapters: `PassAll` (engine default), `PolicyConstants` (`tactics/reaction.rs`, batch) and `PromptAnswers` (`live/prompt.rs`, live queue; an Opportunity Attack window still waits). The engine, `encounter.rs` and the types import nothing from `tactics`; engine test modules may still name `PolicyConstants`. `Reactions` was never serialized, so the save format is unchanged. Curve, panel and spells at `--fights 1 --threads 4` are byte-identical to the base binary. 1,210 workspace tests pass. Live journey with take, decline and replay passes. No regen. Report: `assets/064-reaction-decider-behind-a-rules-owned-interface-report.md`.

Timing: wall 39m, active 38m, user 0s, wait 57s, blocked 0s | implement 28m, audit 6m (3 rounds), fix 3m | tools 61 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 123k | cost $1.64 sonnet-5-5 + $0.03 haiku-5-5
