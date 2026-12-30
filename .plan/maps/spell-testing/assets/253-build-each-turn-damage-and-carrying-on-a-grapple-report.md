# Decision report: Build each-turn damage and carrying on a grapple (253)

Ticket: [253](../tickets/253-build-each-turn-damage-and-carrying-on-a-grapple.md). Built in auto mode. The design was settled by [232](../tickets/232-swallowed-creatures.md); these are the choices left to the build, all made by the main thread.

| # | Question | Options | Choice |
|---|---|---|---|
| 1 | How is a tick dealt? | the turn-start damage path; the plain `damage` effect | The `damage` effect, which is one event at every rules vintage |
| 2 | A move aimed at a carried creature | drag it away; close on it as usual | A move that closes on it works as before; any other leaves the pair's band alone |
| 3 | A held creature pushes its own carrier | break the hold; move both | Move both, so the pair's band stays |
| 4 | Who carries | any grappler; only one that can act | Only one that can act, since a stopped grappler lets go |
| 5 | A creature felled at the start of its turn | no tick; tick | Tick, as for any skipped dying or Stable creature |
| 6 | Policy value of the ticks | uncapped; capped | Capped at the target's Hit Points, and a Multiattack counts it once, like the grapple's conditions |
| 7 | Escape value | replace the condition term; add to it | Added: (condition worth x zone saves + damage stopped) x escape chance. The damage is up to two rounds, cut to the rounds the fight has left |

## Audit

Council round 1, one seat: Claude (claude-opus-5-6) APPROVE 8. Gemini skipped (5h quota 6% left), GPT skipped (17 Copilot credits left). No blocking problem. Two minor problems, both fixed: the Opportunity Attack check could not fail for the carried creature, and no test covered a third party's push.

Declined: none.
