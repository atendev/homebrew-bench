# 203: unmodeled abilities in a summon template

Auto mode, child of wayfinder-master. Engine 0.1.109, batch policy v19. Council: two-seat auto mode, APPROVE in round 1 (claude 9, gemini 9, gpt skipped: Copilot credits 17 <= 20). No problems raised, none declined.

## Decisions (all by the main thread / implementer)

| Question | Options | Choice and reason |
|---|---|---|
| Refuse, or ask for assumptions? | Refuse at load; add assumption paths for template abilities | Refuse. The spell's `agent_clauses` already ask the same question, and one check covers batch, live and intake. |
| Where to check | `Summon::check` (spell load and saved-state check); at batch and live start | `Summon::check`, next to the other template rules. |
| What counts | Same rule as monster abilities (`unmodeled` or any agent clause); require `kind: modeled` | Same rule, now `AbilityEntry::needs_resolution`. `inert` stays allowed. |
| `default_resolution` on a template ability | Honor it; refuse anyway | Refuse: no report lists findings for template abilities. |
| Saved encounters with such an entry | Gate by rules vintage; refuse at load | Refuse. It is a load rule, as the other summon refusals are. |
| Epoch or vintage bump | Bump; none | None. No outcome of a loadable input changes and every SRD template passes. |

## Evidence

- New test `a_template_ability_that_needs_an_assumption_is_refused` failed before the fix; `cargo test` passes after.
- `target/fast/bench spell hb-drake --spell ok.json` exits 0; with one agent clause on the template's `rend` it exits 1 and names the ability.

## Skipped gates

Requirements and implementation confirmation (runner override). Commit gate: auto. CI: the master runs it.

## Surfaced

A `summon` effect written directly in a monster's stat block gets none of the `Summon::check` rules: only the spell loader calls `check_summons`. Read from the code, not run.
