# Decision report: What is Charmed worth to the batch planner?

Ticket: [274](../tickets/274-what-is-charmed-worth-to-the-batch-planner.md). Auto mode. The main thread ran the probe and wrote the questions; an opus grilling subagent decided them in one round. Nothing was marked "needs the user".

## Round one

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Price | 1.0 alone, else 0.5 x q; 1.0 alone, else 0; 0.5 always; measured drop | 1.0 alone, else 0.5 x q | accepted; subagent kept the 0.75 floor for lost actions and asked for "much smaller", not "fixed" |
| 2 | Second round x q, and a free first target, when alone | both; one; neither | Both | accepted; subagent: one shared check, not `engine::charmers()` |
| 3 | Who counts as someone else to attack | any Active opponent; only those in reach | Any Active opponent | accepted |
| 4 | Charmers in the threat average | leave out per ability; keep | Leave out, `attack_share_of` too | accepted; see below |
| 5 | Wake cost | same price; own price | Same price | accepted |
| 6 | Escape | same price; flat 0.5 | Same price | accepted; subagent: read before removal, and in the grapple branch |
| 7 | Dance, Compulsion, Dominate | the rule; special prices | The rule | accepted; subagent: 1.0 for them too when alone |
| 8 | Known biases | record; fix now | Record | accepted; subagent added a follow-up ticket for the long charm |
| 9 | Epochs | `charmed` feature to 2; `POLICY_VERSION` | Feature to 2 | accepted; subagent: compare Hypnotic Pattern's rows directly |
| 10 | Build order | blocks 261, before 259 and 275 by preference; no order | As recommended | accepted |
| 11 | Records | ADR 0012; new ADR | ADR 0012 | accepted; subagent added the hold chance paragraph |

**Not taken (main thread).** The subagent asked that the price, wake cost and escape read a copy of the bearer without Charmed, because an alone bearer's threat becomes 0. No extra copy is needed. A new charm is priced while the condition is not yet on the target, so its threat is still whole. The wake cost already uses a copy without the damage-ended conditions. A lasting charm left on that copy gives an alone creature 1.0 before and after, so waking it costs 0 either way. The escape's plan already comes from the freed state.

## Probe

Tables: [274-probe-results.md](274-probe-results.md). `274-probe.patch` was built with the `fast` profile and reverted; no engine code changed. Limits: the copies have no creature type limit; the patch drops the 0.75 floor; its second-round fix looked only at the caster, not at other recorded charmers; it leaves `attack_share_of` and the escape alone; no row tests a `q` between 0 and 1 with more than one cast.

## Audit

Round 1: approved. Claude (claude-opus-5-6) scored it 8. Gemini was skipped (weekly quota used up) and so was GPT (17 Copilot credits left), so one seat judged this. It found no blocking problem and three minor ones. All were fixed and none declined:

- "0 when alone if damage ends it" is now listed as excluded, and the answer says the probe can't tell it apart from the decided rule.
- `concentration_keep` is now among the readers the build changes.
- `damage_events` now shares the check for an alone bearer.

The main thread decided the last two after the grilling round, so the subagent did not see them.
