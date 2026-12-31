# Decision report: build target sight on saving throws (276)

Ticket: [276 Build target sight on saving throws](../tickets/276-build-target-sight-on-saving-throws.md). The design was settled by [272](../tickets/272-effects-only-on-a-creature-that-can-see-them.md); these are the choices made while building.

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| Where the shared "does this target see it" helper lives | `rules.rs`; `engine/sight.rs` | `target_blind_reason` in `engine/sight.rs`, beside the user's rule | builder |
| A `"user"` save whose user is no longer in the fight | seen; not seen | Not seen, so the target is skipped with a reason | builder |
| How `save_skips` and the engine share the reason | a second copy in the engine; one function that returns why | `rules::save_skip` returns why, and `save_skips` asks it | builder |
| A reaction used through `bench action` | refuse for sight; only skip | Only skip. The older immunity and `target_has` refusals of a reaction are unchanged | council (Gemini), from 272 |
| Cast card warning | include the caster; leave it out | Leave it out, as the other card warnings do | builder |
| `code-review`, named in the ticket's Notes | run it too; council only | Council only, as the runner's one audit gate | builder |

## Audit

Approved in round 2 of 5. GPT was skipped: Copilot credits were at 17, under the limit of 20.

- Round 1: Claude (claude-opus-5-6) APPROVE 8, Gemini (gemini-4-neon) DISAPPROVE 7. One blocking problem (the reaction refusal) and one minor (a dice-stream check that proved nothing, raised by both). Both fixed.
- Round 2: Claude APPROVE 9, Gemini APPROVE 9. No problems.

Minor problems declined: none.
