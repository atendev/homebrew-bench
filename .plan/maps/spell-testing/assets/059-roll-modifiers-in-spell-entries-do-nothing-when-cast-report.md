# Decision report: Roll modifiers in spell entries do nothing when cast

Ticket: [059](../tickets/059-roll-modifiers-in-spell-entries-do-nothing-when-cast.md). Type: grilling, run in auto mode as a child of wayfinder-master. One grilling round with a `sonnet` grilling subagent, then the council audit.

## Facts found before grilling

- `roll_modifier` is `{lighting, disposition, target}`. The engine reads it only at roll time, by walking the roller's traits (`bench-core/src/engine.rs` ~3160). The cast arm ignores it (`engine.rs` ~794).
- Stat blocks already refuse one anywhere but the top level of a trait (`stat_block.rs` `trait_entries`, `checked_entries`, `refuse_roll_modifier`; ADR 0005).
- Spell entries check only dice and repeat-save DCs (`spell.rs` `checked_effects`, `checked_delayed`). A `roll_modifier` loads silently.
- `timed_modifier` already carries `advantage` and `disadvantage` with a duration, bearer, `ends_on_damage` and `on_end`.
- `Effect::holds_roll_modifier` does not walk a `timed_modifier`'s `on_end`, so stat blocks have the same gap there.
- No SRD spell entry holds a `roll_modifier`. No JSON under `data/` or `bench-core/` holds one under `on_end`.
- The glossary already says a roll modifier is a trait's standing effect with no duration, and tells authors to use Modifier for timed ones.

## Decisions

| # | Question | Options | Choice | Made by |
|---|----------|---------|--------|---------|
| 1 | Apply or refuse | A refuse at load; B apply on cast as a lighting-gated modifier for the spell's duration; C silently rewrite to `timed_modifier` | A. The error points to `timed_modifier` with `advantage`/`disadvantage`; lighting-gated spell text goes in `agent_clauses` | Main thread recommended, grilling subagent accepted |
| 2 | Where the refusal reaches | top level only; every position | Every position: `effects`, `on_hit`, `on_failure`, an area's effect, a `timed_modifier`'s `on_end`, each `delayed` effect. `holds_roll_modifier` walks `on_end`, which also tightens stat blocks | Main thread; subagent added that the build tests the stat block side |
| 3 | Who it applies to | homebrew only; every entry; gated by a setting | Every entry, ungated, whole-entry failure, no migration, as with the `until_save` refusal | Main thread; subagent added "no partial load" |
| 4 | Lighting checks inside a spell | run the `unspecified` check too; one rule | One rule: "no roll modifier in a spell" fires first | Raised and settled by the grilling subagent |
| 5 | Error text | — | Names spell id and path (`effects[1].on_hit`, `delayed[0]`), says it is a trait effect, points to `timed_modifier` | Main thread; subagent added the nested path |
| 6 | Records | new ADR; extend ADR 0005 | No new ADR. The build extends ADR 0005, adds a glossary sentence and a skill intake line | Main thread, subagent accepted |
| 7 | Pre-cast note from ticket 039 | — | Moot once refused; `pre_cast.rs` unchanged | Grilling subagent |
| 8 | Build shape | — | One build ticket, test-first, no flag, no policy change, engine version bump, no baseline move expected | Main thread; subagent named the test cases |

## Audit

Council, auto mode (full, three seats), round 1: APPROVE. Claude (haiku) 8, Gemini (gemini-4-neon) 8, GPT (Copilot default) 9. No blocking problems, and no problem raised by two seats.

| Problem | Seat | Status | Handling |
|---------|------|--------|----------|
| The report link may point to a missing file | claude | fixed | This report is committed with the ticket |
| No build ticket file in the diff | claude | rebutted | As a wayfinder-master child, this runner returns surfaced tickets to the master, which creates them and adds them to the map |
| The engine version bump is asserted, not shown | claude | declined (minor) | It is a build-time instruction, and the build ticket follows repo convention |
| "`pre_cast.rs` needs no change" has no evidence | gemini | rebutted | `grep -n -i roll bench-core/src/pre_cast.rs` matches only line 83, "once initiative is rolled". The file has no roll-modifier code |

Repo rules: `AGENTS.md` defines no ticket loop, so this runner's council audit was the gate.

## Surfaced

- Build roll modifier refusal in spell entries (task, build). Blocked by nothing.
