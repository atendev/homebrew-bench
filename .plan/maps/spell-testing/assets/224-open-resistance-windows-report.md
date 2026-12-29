# 224 Open resistance windows for add and override saves: decision report

| Question | Choice | Other options | Who |
|---|---|---|---|
| How are the two commands held? | A held prompt carries either an engine step or the `add`/`override` command, and reruns it. | New engine step requests. | implementer |
| Old saves | New `AddOverrideWindows` rules vintage step. No epoch bump: batch never runs these commands. | No step, and let old replays diverge. | implementer, ADR 0035 |
| Override that needs a prompt while one is open | Refused; answer the open prompt first. | Resolve without a window; queue prompts. | implementer |
| PC save dice in ask mode | Asked, as for any command. | Keep the engine rolling them silently. | implementer |
| A held party newcomer is not a combatant yet | `asks_party` reads its side off the held command. | Leave its window hidden. | gemini (blocking) and claude (minor), fixed |
| `bench remove` | Not changed; surfaced as a ticket. | Widen this ticket. | implementer |

Also fixed on the way: `bench override` rebuilt the state by serializing it, which dropped the reaction decider and player dice.

Audit: council round 2, claude (claude-opus-5-6) 9 APPROVE, gemini (gemini-4-neon) 10 APPROVE. gpt skipped (Copilot credits 17).

## Declined minor problem

- gemini, round 1: no replay or undo test for a held override. Its setup edits state directly, so the history cannot replay; the add test covers replay and undo of a held command.

## Not checked

- The real `bench` binary was not driven through an add or override window; the live tests run the same `execute` path.
