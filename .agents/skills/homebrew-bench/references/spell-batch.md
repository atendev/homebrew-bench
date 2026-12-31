# Spell batch

Spell batch testing measures a homebrew spell's **spell lift** and places it among the SRD spells of its level. Lift is the change in the party's win rate and casualty rate when the caster role's spells of one level are replaced by the tested spell, against a **control party** that has none of that level. The fights are against the **spell panel**, a fixed set of monsters for each party level, and the SRD spells' lifts on it are the committed **spell baseline**.

Start from a spell entry the user has confirmed through [spell-intake.md](spell-intake.md). A spell intake refused has no entry and no batch run. The report lists only the flags in `intake_flags`, so an entry with flags still in `notes` goes back through spell intake steps 3 and 4 first. Work the three steps in order. Each ends on a check; finish it before you move on.

Batch fills a capped spell's targets up to its cap, for the tested spell and for every SRD spell in the panel and baseline alike, so a Bless is measured on its three allies, not one. A row's per-cast diagnostic gives the target ids per cast; a figure below the cap means no valid extra target was left.

## 1. Resolve clauses

`bench batch` refuses to run while any clause of any loaded `--spell` entry has no standing assumption. A homebrew spell has no default. Each clause has a path:

- `spells.<id>.agent_clauses.<n>`, where `<n>` is the clause's index in the entry, counted from 0.
- `spells.<id>.upcast_clause`.

Walk each one with the user and settle it one of these ways:

- **Model it.** If the user's reading fits the effect vocabulary, rewrite it as `effects` or `scaling`, remove the clause, and repeat spell intake step 4 (validate and review). Removing an agent clause renumbers the ones after it.
- **Ignore it.** Record the path with the value `ignored`.
- **Assume an outcome.** Record the path with a short value naming the reading.

The engine never reads an assumption's value, and `--test-spell` refuses any `abilities.<id>` assumption because the panel is fixed. It stops the refusal and prints the value in the report. Only `effects` and `scaling` change the numbers, so an ignored clause and an assumed outcome fight the same way, in upcast rows too. A row note saying an upcast clause "is played as the standing assumption says" means the engine does not apply it. Tell the user which text the numbers leave out.

Write the assumptions to a file:

```json
[
  { "path": "spells.cinder-burst.agent_clauses.0", "value": "ignored", "reason": "User: the smoulder has no combat effect" }
]
```

Pass it with `--assumptions <file>`. A one-off can use `--assume <path>=ignored --assume-reason "<why>"`. Change `policy.<constant>` paths only when the user asks. A path that names no clause of a loaded entry is refused.

Done when every clause path is modeled away or has an assumption the user approved.

## 2. Run

```
bench batch --test-spell <id> --spell <file> --assumptions <file>
```

Leave out `--assumptions` when the entry has no clauses. There is no monster argument. Load only the tested spell's file, since every loaded entry's clauses need resolving. `--seed` is refused, since the panel's seeds are fixed. So is any `--levels` value but the default `1-20`, since the entry decides the rows.

| Spell | Rows |
|---|---|
| Level L with no upcast rule: no `scaling`, no `upcast_clause`, no summon formula naming `cast_level` | The headline row: party level 2L-1, cast at level L. |
| Level L with any of them | The headline row, and an upcast row for each cast level N above L, up to 9, at party level 2N-1. |
| Cantrip | Cantrip rows at party levels 1, 5, 11 and 17. |

A `casting_time: long` spell can't be cast in a fight, so batch **pre-casts** it, with no flag to pass. In every fight with the tested spell, its caster casts it just before initiative, spending one slot of the row's cast level and no turn. These carry into round 1:

- Temp HP and heals. A heal does nothing to a party at full health, so a spell that leaves only a heal, with no clause, reads "not measured".
- Timed modifiers on the caster's side. A modifier on a target that only harms it is dropped, unless the same entry also gives temp HP or a helpful modifier, which makes it that buff's drawback.
- The `invisible` condition, and no other.
- A `summon` listed directly in the spell's effects. Its creature is on the field from round 1, right after its caster in initiative, and its damage counts for the spell. A `bonus_action` creature starts uncommanded. An entry with a summon anywhere else, other than the `on_end` of a modifier that carries, stops the run with the reason.

A modifier or condition that is instant, ends with the turn or a triggering attack, or lasts zero rounds does not carry. Everything else is dropped. A self spell lands on the caster, an area spell on the caster's whole side, and any other on up to its `target_count` creatures on that side (1 with none), the caster among them, as the batch tactics policy picks. A summon takes no target. The report does not list what was dropped, so tell the user which of the entry's effects do not carry.

Run with the defaults: the standard party, 100 fights per panel member, a 20-round cap and `unspecified` lighting, which are what the spell baseline used. Pass `--fights`, `--max-rounds`, `--lighting` or `--party` only when the user asks, and expect warnings that the run no longer matches the baseline. With `--party`, the party needs members at every row's party level, and the tested spell goes only onto a member whose stat block id contains `caster` and none of `defender`, `striker` or `healer`; without one, nobody casts it. `--threads <n>` limits the cores used.

The run writes `lift.json`, `report.txt` and a `logs/` folder to the reports folder under `<id>-lift`, replacing the last run of that id. Pass `--out <dir>` to keep both when the user compares two versions of a spell.

House rules do not reach batch fights. Tell the user which active house rules the numbers leave out.

If the run errors with `unmodeled_ability_refused`, return to step 1 for each path in `error.details.spell_clauses`.

Done when the run returns `ok`.

## 3. Report

`data.text` is the report as `report.txt` holds it; `data.rows` holds the same numbers, with lifts as fractions where the text shows percentage points. Quote the numbers from there, then point to `text_path` and `report_path`.

1. Lead with what the numbers leave out or cast doubt on: every entry in `warnings`, every clause resolution in `findings`, every row note, every intake flag the report lists (the `Flag:` lines under "Homebrew entries", also in `data.homebrew_spells[].intake_flags`), and the active house rules from step 2.
2. Give `scope` as written: batch measures the spell as a party tool only.
3. Report every row, each on its own. A measured row has:
   - Win lift with its interval, and the single-monster and group columns, which show what an area or multi-target spell gains from several enemies. The win lift weighs the two columns equally. Its interval covers the dice only, not the choice of monsters.
   - A `leans on` line, when one monster moves the win lift by more than 5 points: quote it, and do the same for a neighbour that has one. A `Short panel` line: say that the shape has fewer than six members.
   - Casualty change with its interval. Below zero means fewer fights with a party death.
   - The control party's win rate, and whether it sits in the band the panel was picked for. Upcast and cantrip rows can fall outside it.
   - Casts, how many of them were countered, and damage and healing per cast. These are an ungraded diagnostic, not lift. The per-cast figures divide by every cast, countered ones included, and miss damage or healing that lands in later rounds, except a zone's firings, a summon's actions and a repeat spell's later attacks, which are credited to the spell. The policy puts no value on a summon's Hit Points when it decides to cast, though the fights count the hits a summon takes.
   - Its placement, read as below.
4. Show the `samples`, fights the spell turned from a loss into a win, each with its log file. A sample's `replay` string reprints that fight's log when run in the same working directory as the batch.

### Reading a row

- **Placement.** The count of same-level SRD spells measured, never cast and not measured in this row, then the percentile by mean lift, how many read above, level with and below, and the SRD range. Lift is signed and SRD spells can read below zero too, so give the sign with the placement beside it. Treat the percentile as rough and lean on the above, level with and below counts: new dice alone moved it by 10 points or more in over 40% of rows measured (ADR 0020).
- **Neighbours.** The nearest SRD spells by name. Each relation describes the SRD spell against the tested one: "Healing Word: above" means Healing Word reads above the homebrew.
- **Level with.** The two 95% intervals overlap. Report the pair as level with each other, whichever mean is higher.
- **Outside the range.** "Reads like level N" appears only on a headline or cantrip row where every measured SRD spell of the level reads on the same side of the tested spell. It is a rough guide: quote the report's line, with the party level and panel it compares against. The report may instead say that no higher or lower level holds the spell, or that the mean is past the range while the intervals still overlap.
- **Thin data.** Fewer than three measured SRD spells in the row, so there is no percentile and no range. Say so and give the neighbours it does list. The `Thin data` warning about fight counts is a different thing: the run used fewer than 100 fights per panel member.
- **Never cast.** The batch tactics policy cast the spell in no fight of the row, so the row has no lift. It is not a lift of zero, and the numbers do not say why. Offer to replay a fight to see what the caster did instead: `bench batch --test-spell <id> --spell <file> --assumptions <file> --row <party level> --member <fixture id>:single --fight 0`, with a fixture id and shape (`single` or `group`) from the row's `members`. Check the report's intake flags for a `bonus_action` or `reaction` cast time.
- **Pre-cast.** A measured row of a `long` spell has a `Pre-cast:` line (`pre_cast` in `data.rows`). Quote it beside the lift: the spell is cast before every fight, costs no turn and starts at round 1, so the number is a best case, and a concentration spell holds from round 1. Give the placement, and say that its lift does not compare as an equal with an in-fight spell's, the SRD spells in the row included. Casts counts the pre-casts, one per fight.
- **Clause-only pre-cast.** A homebrew `long` entry with a clause in play at the row's level is measured even when none of its effects carry. The engine never applies the clause's text, so the lift shows only what the pre-cast costs: the slot and, for a concentration spell, the caster's concentration. Say that the numbers do not measure what the spell does.
- **Not measured.** Batch could not run the row. Give the reason as written, such as a `long` spell with no clause in play whose effects leave nothing on its own side but a heal, or nothing at all. It is not a lift of zero.
- **Zone spell.** An entry with a `zone` effect (see [spell-zones.md](spell-zones.md)) is run with the rules below. Read its row with them, and quote the report's own figures.
  - **Per cast.** A zone's firings are credited to its cast whenever they happen (`appear`, `enter`, `start_turn`, `end_turn` and caster-turn moments), so Spirit Guardians' later damage is in the figure.
  - **Members.** An aura's members are read from engagement. A placed zone's members are the area pick at the cast, and no foe walks in afterward. A member leaves when it moves, is forced out, teleports or dies, and never walks out of a zone's reach on its own. A zone with `move: "with_caster"` picks again at the start of each of the caster's later turns, when the caster can move, and the cast turn's pick stands until then. A zone with `move: "action"` or `"bonus_action"` picks again only when the caster spends that action. So a placed zone's lift can read low (a foe that would have walked in) and high (a member that would have walked out) at once. Say so, and give the origin and area size from the entry.
  - **Once per turn.** One spell's zones affect a creature at most once per initiative turn. Text that fires more often reads as once, and the entry's flag says so. The replay logs show the skipped firings as `ZONE ...: <creature> was already affected by <spell> this turn, so <moment> does nothing`.
  - **Never cast.** A zone is planned as its `appear` value plus its other moments over the rounds left, weighted by the chance concentration holds. The planner values an aura at zero when no opponent is engaged or `near` its bearer (`bearer at far: no members`), and an ally-only zone (`spares: opponents`) at zero, so each shows as a row that never cast the spell. It also plans no second cast while the caster holds that zone, and no second concentration zone while the caster concentrates on one. A plan that is not chosen leaves no `DECISION` line, so read the cause from where the opponents stood and what the caster held when it acted. When the spell was cast, the caster's `DECISION` line reads `reason: zone, <note>; per firing ...`: the note is `read from engagement` or `projected: the size class closes in, one round of closing` for an aura, followed by the opponents and allies counted, or the area pick for a placed zone, and the line gives the value per firing.
  - **Left out.** The engine runs no agent clause: halved Speed, Difficult Terrain, obscurement, drift and any trigger with no moment are not in the numbers. Tell the user which of them the entry's `Flag:` lines and clauses name.
- **Stale spell baseline.** The spell baseline's rows were measured with inputs or run settings that differ from the run's. A different `--fights` or round cap is named as such; a rerun at the baseline's value clears that reason. Rows are listed only when their own inputs changed, and staleness is per row, so then only the listed rows are suspect. The placement is still shown; give the warning's reasons and say it may not hold. A `Stale spell panel` warning says the same of the lift itself. Do not regenerate: when rows are listed, tell the user which are stale and that a maintainer regenerates them.

Placement ranks the spell; it never passes or fails it. Report what the numbers show, with no grade such as "balanced" or "too strong" and no redesign advice unless the user asks. When they ask, keep advice tied to a number in the report.

Done when every row is reported with its lift or its reason for having none, along with every warning, clause resolution and active house rule left out.
