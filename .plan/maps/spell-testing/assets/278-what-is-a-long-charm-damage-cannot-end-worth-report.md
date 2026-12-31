# Decision report: What is a long charm that damage can't end worth?

Ticket: [278](../tickets/278-what-is-a-long-charm-damage-cannot-end-worth.md). Auto mode. The main thread ran the probe and wrote the questions; an opus grilling subagent decided them in one round. Nothing was marked "needs the user".

## Round one

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | The fix | price 1.0; more rounds at 0.5; leave it | More rounds at 0.5 | accepted |
| 2 | How many rounds | 3; 4; all left | 4, cut to the rounds left | accepted; subagent: its own constant, recorded as fitted |
| 3 | Which conditions | Charmed only; all of the shape | All of the shape | accepted; subagent asked for a probe of Stunned and Divine Word in the build |
| 4 | What counts as the shape | see the ticket | 3 rounds or more, no concentration, save, damage end | subagent added: no `escape`; `rounds: n` is in |
| 5 | Held by concentration | keep 2; count 4 | Keep 2 | accepted; subagent: read the spell's flag too |
| 6 | Advantage damage | keep 2; count 4 | Keep 2 | accepted |
| 7 | Epoch | new feature; `RULES_EPOCH` | New feature, `lasting conditions` | accepted; subagent: constant out of `PolicyConstants` |
| 8 | Records | ADR 0012; more | ADR 0012 only | accepted; subagent added the biases |
| 9 | Build order | low priority; ordered | Low priority, blocks nothing | accepted |

**Corrected by the subagent.** The questions said no SRD spell has the shape. Divine Word does: it lands conditions for 10, 100 and 600 rounds.

**Decided by the main thread afterwards.**

- Ran the Stunned and Divine Word probe now instead of leaving it as a gate in the build. Stunned gains; Divine Word's row is identical.
- Left out the conditions a grapple lands. The first patch gave them 4 rounds in the non-charm runs, because they are written as permanent. With them, conditions with an `escape` and conditions held by concentration all left out, the `rounds 4` lifts rose, by up to 7 points for Restrained at level 3. The two causes were not separated.

## Probe

Tables: [278-probe-results.md](278-probe-results.md). The patch was built with the `fast` profile and reverted; no engine code changed. Limits: the copies have no creature type limit; one target at first, one more per slot, so from party level 7 they reach four or more targets.

## Audit

Round 1: approved. Claude (claude-opus-5-6) scored it 8. Gemini was skipped (weekly quota used up) and so was GPT (17 Copilot credits left), so one seat judged this. It found no blocking problem and three minor ones. All were fixed and none declined:

- The rise in casualties at party level 5 is now among the known biases.
- A `save_count` now has a rule: it keeps two rounds. The main thread decided this after the grilling round.
- The gain at 3 rounds is now stated exactly.
