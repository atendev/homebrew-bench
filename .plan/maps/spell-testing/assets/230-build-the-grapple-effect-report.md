# 230 Build the grapple effect: decision report

The design choices are [182's](182-grapples-landed-by-attacks-report.md). These are the choices made while building and auditing.

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Does a batch turn change release grapples? (council round 1) | release there too; live turns only | release in `finish_turn` and `start_next_turn`, with a test | agent |
| Spell-cast grapple is marked by spell id but planned by ability id | align the ids; record as a limit | ADR 0005 known limit; no shipped spell grapples | agent |
| A 5 to 34 foot pull can end an Engaged hold | track feet; record as a limit | ADR 0005 known limit | agent |
| A multi-target save with `holds` is valued for every target | count free holds across targets in the planner; record as a limit | ADR 0005 known limit; the engine still lands no more than `holds` | agent |

## Audit

`council-audit`, approved in round 2.

| Round | claude (claude-opus-5-6[1m]) | gemini (gemini-4-neon) | gpt |
| --- | --- | --- | --- |
| 1 | 7, disapprove | 8, approve | skipped, Copilot credits 17 |
| 2 | 8, approve | 10, approve | skipped, Copilot credits 17 |

Minor problems declined: the spell id and ability id mismatch (ADR known limit, no shipped spell grapples); planner over-value of a multi-target save with `holds` (planner estimate only, no shipped entry reaches it; 231 gives Whelm `holds: 2`, so check it there).

## Not run

`scripts/slow-tests.sh`: the 24 grapple tests together take under 1 s. No regen, as the ticket requires.
