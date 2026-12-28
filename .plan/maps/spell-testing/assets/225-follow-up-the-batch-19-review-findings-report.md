# Decision report: ticket 225

| Question | Choice | Who |
| --- | --- | --- |
| Are items 1 and 2 bugs? | Yes, both failed a test first | agent |
| Where do the resistance stakes travel? | A second decider method, so other windows are unchanged | agent |
| How does the planner avoid a refused move-then-attack? | It asks the engine, passing planned feet and any step out of melee | agent, after council round 1 |
| Raise a rules epoch? | No, no data file uses either feature | agent |

Audit: COUNCIL APPROVE, round 2. claude (claude-opus-5-6) 8, gemini (gemini-4-neon) 10. gpt skipped: Copilot credits 17.

Declined minor problems:
- `tactics/turn_start.rs`: a save's own damage is valued without its failure list, so its spend decision can differ from the full save's. Pricing it on the full save needs the planner credit split apart. Small overestimate, no data file reaches it.
- No test for the summed movement cost of nested move-then-attacks, the `use_action` path or `Counter(None)`.

Not checked: `bench baseline status`, and no test forces the removed spell-cap case.
