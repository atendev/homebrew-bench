# Decision report: Swallowed creatures (232)

Ticket: [232 Swallowed creatures](../tickets/232-swallowed-creatures.md). Resolved in auto mode: the main thread wrote 26 questions with recommendations over two rounds, and an opus grilling subagent decided them.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Shape | extend `seal`; own effect; modifiers and conditions | Own `swallow` effect |
| 2 | Dependency | wait for 098's predicate; build it first | Blocked by 098; the SRD switch also waits for 231 |
| 3 | Who affects whom | strict text; swallower can't hit its contents | Contents reach swallower and each other; the swallower only through its damage each turn (a ruling) |
| 4 | Landing | always needs a grapple; a key | Required `needs_grapple` key, overruling the recommendation, for homebrew that swallows from a hit; 0 Hit Points allowed |
| 5 | Conditions | fixed; a list | A list under a swallow mark; being inside never read from conditions |
| 6 | Damage each turn | per effect; shared struct | Shared `each_turn` with three moments; ticks at 0 Hit Points |
| 7 | Regurgitate | per creature; pooled | Per creature per turn, one save, releases all |
| 8 | Exit | engaged; Near | Prone, engaged with nobody, Near to the swallower, its bands to others |
| 9 | Swallower dies | corpse movement; release at once | Release at once, movement a clause |
| 10 | Teleport | sight ignored; `needs_sight` | `needs_sight` refused while inside, overruling the recommendation; `no_teleport` for the tarrasque |
| 11 | Bite ban | clause; `blocks` | `blocks` |
| 12 | Giant Frog | `releases_after`; clause | Clause, overruling the recommendation |
| 13 | Fight end | swallowed side loses; fights on | Fights on, never a win by seal |
| 14 | Shambling Mound | swallow; grapple | Grapple with `each_turn` and `carries` |
| 15 | Gelatinous Cube | now; later | Its own grilling ticket |
| 16 | Batch value | several terms | Ticks over rounds left plus new conditions, less blocked abilities, capped after the ability's own damage |
| 17 | Records | ADR; bullets | ADR 0005 bullets, `CONTEXT.md` term now, `Swallows` feature, no epoch |
| 18 | Kraken's damage order | after the swallow; before | Before, through `damage_first`, amending the recommendation |
| 19 | Grapple stated twice | drop `target_has`; require it | Loader requires `target_has` under a save |
| 20 | Escape chance in a grapple's value | one exponent; by moment | By moment, amending the recommendation |
| 21 | Teleport out in batch | value it; score 0 | 0 until an entry needs it |
| 22 | `carries` | details | Bands follow, no Opportunity Attacks, Engaged read as Near |
| 23 | Prone on exit | at 0 too | Yes, immunity respected |
| 24 | Live rescue | new command; override | `bench override`; `bench escape` explains |
| 25 | Build split | three; four | Four build tickets and two grilling tickets |
| 26 | Attacks inside | special rule; usual | Usual Disadvantage |

## Audit

Approved in round 2 of 5. GPT was skipped both times: Copilot credits were at 17, under the limit of 20.

- Round 1: Claude (claude-opus-5-6) APPROVE 8, Gemini (gemini-4-neon) DISAPPROVE 7. Two blocking problems, both fixed: the reach predicate had to be directed, since contents reach the swallower but not the reverse, and a creature that vanishes inside kept its place. Four minor problems, all fixed: the glossary ignored `no_teleport`, release inside a sealed or swallowed swallower, the tick on a Stable creature, and how the cost of `blocks` is counted.
- Round 2: Claude APPROVE 9, Gemini APPROVE 9, no problems.

Minor problems declined: none.
