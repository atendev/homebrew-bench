# Decision report: Blinded casters and spells that need sight (258)

Ticket: [258 Should a Blinded creature be able to cast spells that need sight?](../tickets/258-should-a-blinded-creature-cast-spells-that-need-sight.md). Resolved in auto mode: the main thread wrote 23 questions with recommendations over two rounds, and an opus grilling subagent decided them.

| # | Question | Options | Choice |
| --- | --- | --- | --- |
| 1 | Block it at all | live and batch; agent clause; live only | Live and batch |
| 2 | Which causes | Blinded only; the whole sight rule | The whole sight rule: Blinded, Invisible, Darkness |
| 3 | Which abilities | spells; spells and stat blocks | Both, reactions included; a spell cast by an ability keeps its own key |
| 4 | Shape of the key | boolean; `needs_sight` with values; read the text at run time | `must_see: target / point / nothing`, renaming the recommended `needs_sight` |
| 5 | Teleports | keep 232's key; replace it | Keep `teleport.needs_sight`; refused only beside `must_see: "point"`, narrowing the recommendation |
| 6 | Targeting yourself | refused; allowed; refused only when unable to see at all | The last one, recorded as a ruling |
| 7 | "See or hear" and side clauses | key; no key | No key |
| 8 | Several targets, some unseen | refuse all; drop silently | Refuse all, naming each |
| 9 | When it is checked | cast; cast and repeats; always | Cast and each repeat, before anything is spent |
| 10 | Reactions | unread; triggering creature | The creature the sight clause describes; both windows filter |
| 11 | Homebrew | guidance; loader check with a flag; loader check with an explicit value | Explicit value, overruling the flag; never on a save load |
| 12 | Shipped data | by hand; with a text test | Text test with pinned exceptions; stat blocks through the importer |
| 13 | Planner, and pricing Blinded higher | price now; later | One shared check now; pricing is a later ticket |
| 14 | Target must see the caster | here; later; never | One low-priority grilling ticket |
| 15 | Vintage and epoch | with a `sight` feature; without | Vintage steps, no feature, no epoch, overruling the recommended feature; the audit added a step for the shipped spell keys |
| 16 | Regen | at once; shared | Shared with 218 or 210; the user is asked first |
| 17 | Records | new ADR; amendments | Amend 0017, 0019, 0005 and 0021; new term "Must see" |
| 18 | Build split | three; four; five | Two engine tickets, two data tickets and one regen |
| 19 | Multiattack | refuse the action; skip the step | Refuse a picked step, skip a fixed one, overruling a refusal for both |
| 20 | Swallowed casters | accept; exempt the swallower | Accept; a known limit in 255 |
| 21 | A repeat that needs no sight | known limit; second key | Known limit, with a flag for homebrew |
| 22 | Whose sight clause on a reaction | any; trigger only | The clause decides, not whom the effect lands on |
| 23 | Anything left open | none | Nothing; the exception lists are for the build tickets |

## Audit

Approved in round 2 of 5. GPT was skipped both times: Copilot credits were at 17, under the limit of 20.

- Round 1: Claude (claude-opus-5-6) DISAPPROVE 7, Gemini (gemini-4-neon) APPROVE 8. One blocking problem, fixed: a save reads SRD spell entries from the binary, so the keys on shipped spells need their own vintage step, `ShippedSight`, and must land in one ticket. Misty Step's key therefore moved out of 256. Four minor problems, all fixed: the first engine ticket was too large, the 17 creatures with Blindsight had no stated total, ADR 0017's Darkness sentence was not quoted, and the homebrew check missed "you see".
- Round 2: Claude APPROVE 9, Gemini APPROVE 9, no problems.

Minor problems declined: none.
