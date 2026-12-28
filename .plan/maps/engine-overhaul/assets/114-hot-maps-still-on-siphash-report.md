# Hot maps still on SipHash: decision report

## Which maps show

Read from ticket 109's "after" profiles (`assets/109-profile/after/`). A sample counts when its own function is a SipHash routine; it is credited to the calling line in `bench-core`. Shares are of all samples.

| Map | Where it shows | bane | curve 1 fight | Result |
|---|---|---|---|---|
| Embedded spell catalog | `SpellBook::get` | about 2.5% | about 2.1% | switched |
| `Resources` | `spend_slot` | 0.51% | 0.12% | switched |
| `StatBlock.saving_throws` | `save_success` | 0.24% | 0.10% | switched |
| `Combatant.ranges` | `band_between`, `set_band` | 0.16% | 0.06% | switched |
| `StatBlock.speeds` | `walk_speed` | 0.09% | 0.06% | switched |
| `StatBlock.skills` | no sample | 0 | 0 | stays on SipHash |

The serialized form does not depend on the hasher: the same keys and values are written. Key order in a std `HashMap` was random from run to run and is now the same every run.

## Decisions

1. **What counts as "shows".** Options: any SipHash sample, or a share floor. Choice: any sample, so only `skills` stays. Ticket 109 already said the maps show, and the change is one type per field. Decided by the agent in auto mode.
2. **The spell catalog.** Options: switch it here, or surface a ticket. Choice: switch it. The ticket's title list does not name it, but it is the largest SipHash user, it is not saved state and nothing iterates it into an output. Decided by the agent in auto mode.
3. **One shared alias.** `tactics.rs`'s private `FastMap` moved to `bench_core::FastMap`. Decided by the agent.
4. **Left alone.** `initiative_rolls`, `since_event`, the turn-local maps and the fingerprint closure cache: not in the ticket, and each is under about 0.2% or set-up work.

## Checks

- Equality pass, release binary before and after, `--fights 1 --threads 4`: curve, panel and spells tables `cmp` identical, and so is the bane 3-fight `bench batch` folder.
- `cargo test`: 1562 passed, 0 failed, 6 ignored.
- `baseline status --spells`: 0 stale. `baseline verify --sample 20`: 60 rows pass.
- Timing is in `timings.md`.
- `cargo clippy --all-targets` still prints its earlier warnings. None points at a changed line.

## Audit

Council approved in round 2. Claude (claude-opus-5-6) 9/10, no problems. Gemini (gemini-4-neon) 7/10 then 9/10. GPT skipped: 17 Copilot credits left, limit 20.

Gemini's round 1 blocking problem: test code was edited after the proof binary was built. A rebuild from the final tree gave a byte-identical binary, and every check passed again.

Minor problems declined: none.
