# Decision report: Ignored assumption on a modeled ability does nothing

Ticket: [065](../tickets/065-ignored-assumption-on-a-modeled-ability-does-nothing.md). Grilling ticket, auto mode, run as a child of wayfinder-master.

## Evidence gathered by the main thread

- `resolve_assumptions` (`bench-core/src/batch.rs:346`) stores any `abilities.<id>` value with no check on the id or the ability's kind.
- The resolution map feeds only `unresolved()` (the refusal, `batch.rs:440`) and `findings()` (the report label, `batch.rs:449`). The engine plays `effects` and never reads an assumption value, which `spell-batch.md:20` already states.
- So on a `modeled` ability, `ignored` only prints "Ignored by assumption" (`batch.rs:1548`) while the ability keeps firing. On a `partly_modeled` ability it resolves the clauses and the effects still run, under the same label.
- Spell clause paths naming no loaded clause are already refused (`batch.rs:707-710`, `spell_lift.rs:543-546`). Ability paths have no matching check.
- The CR curve passes `ignored` only for `unresolved()` ids (`baseline.rs:385-397`, ADR 0011), so a refusal of paths with nothing to resolve cannot touch it.
- Spell lift forwards the user's assumptions into every panel member's batch spec (`spell_lift.rs:358-359`). An `abilities.` path there is a no-op today, and with a batch-side check it would fail mid-run on the first member lacking the id.
- The 051 case: the Mage's reaction is `protective-magic-counterspell`, kind `modeled` (`data/fixtures/mage.json:137-138`).

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | What should `ignored` do on a modeled ability? | refuse; switch the ability off for the run; run with a warning | Refuse before any fight, naming the edit-a-copy route | Main thread recommended, grilling subagent accepted |
| 2 | Which assumptions does the refusal cover? | any value on an ability with nothing to resolve; only `ignored` on `modeled` | Any value; predicate is kind `unmodeled` or non-empty `agent_clauses`, so `modeled`, `inert` and clause-less `partly_modeled` are refused; a `default_resolution` does not block an assumption | Main thread recommended, grilling subagent accepted and tightened |
| 3 | `abilities.<id>` naming no ability of the monster? | refuse; leave | Refuse, naming the monster, as spell clause paths already are | Main thread recommended, grilling subagent accepted |
| 4 | What does the report show for `ignored` on a partly modeled ability? | true note and label, same kind; leave | Kind stays `ignored`; note "Modeled effects run; agent judgment left out by assumption"; label "Clauses ignored by assumption" | Main thread recommended, grilling subagent accepted |
| 5 | `abilities.` paths in `--test-spell`? | refuse; own ticket | Refuse every one in `spell_lift::run` before any job | Main thread recommended, grilling subagent accepted; main thread placed the check up front after reading `spell_lift.rs:358` |
| 6 | Shape of the work | one build ticket, no ADR; plus an ADR; split engine and skill | One build ticket, not blocked; engine bump only; skill and `CONTEXT.md` lines land with the code; builder greps committed assumptions first | Main thread recommended, grilling subagent accepted and added the grep step |

## Audit

Council audit (council-audit skill, auto mode, full three seats). APPROVE in round 2: claude 8, gemini 8, gpt 9.

- Round 1: gpt APPROVE 10; claude APPROVE 8 with one minor; gemini DISAPPROVE 7 with two blocking problems and one minor.
- Fixed: the Why paragraph said an edited stat block is fingerprinted. That was false, because batch reports fingerprint homebrew spells and the policy, not the monster (raised by claude and gemini). It now cites the 051 evidence file instead.
- Fixed: the lift refusal sat only in `spell_lift::run`, and `spell_lift::replay_fight` skips it (gemini, blocking). One lift-level check now serves both, and today's spell-clause check moves into it.
- Fixed: `render_html` picks a label from `Finding.kind` alone, so "Clauses ignored by assumption" could not be told apart from the other case (gemini, minor). The `ignored` label is now "Left out by assumption", and the note says what was left out.
- Round 2 sent the dissenter re-check and the confirming check together, to stay under the context limit. Every seat approved.
- Declined (claude, minor): the claim that the curve is untouched has no cited line. The Acceptance list already has a test that `ignoring_unresolved` on every committed fixture passes the new check.
- Declined (gemini, minor): `spell_lift::member_fights` is a third caller of `batch_spec` that the resolution does not name. The resolution already has the builder grep every caller of `batch_spec`, and the seat said so itself.

## Surfaced

- Build refusal of ability assumptions that resolve nothing | task (build) | blocked by: none
