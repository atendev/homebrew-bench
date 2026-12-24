# 095 Skill: summon spells, decision report

Council: single Claude seat (haiku), auto (single): Gemini weekly quota used up, Copilot at 17 credits. Round 1 DISAPPROVE 6, round 2 DISAPPROVE 7, round 3 APPROVE 8. Docs only. No regen, no engine change, no CI run.

## Decisions (all by the implementer unless noted)

| Question | Options | Choice |
|---|---|---|
| Where the summon and repeat text lives | Inline in `spell-intake.md`; a new reference | New `references/spell-summons.md`, reached from intake step 2, as `spell-zones.md` is. Only some spells need it. |
| Conjure zone family | Restate zone rules; point to `spell-zones.md` | Point to it. |
| Long-cast summon at intake | Accept and flag; refuse | Refuse. A pre-cast of a `long` summon started concentration and made no creature on this build. |
| Upcast on a summon whose numbers are formulas | Add an `upcast_clause` to force upcast rows; state the limit | State the limit. A clause the formulas already apply would make the live agent apply it twice. |
| Abilities in a summon template | Allow `unmodeled` or agent clauses; require `modeled` | Require `modeled`, with leftovers in the spell's `agent_clauses`. Batch asks for assumptions on spell clauses only. |
| How live names a repeat's action cost | "The cast card shows it"; name the six SRD spells | Name them. The card does not print `repeat`. |
| Skill text for live mode | Intake only; also live | Also live: summon turns, `command`, `repeat`. |
| Ticket Notes ask for `code-review` | Run it apart; fold into the council | Folded in: the council brief asked for a standards axis and a spec axis. No separate two-agent review ran. |

## Checked on the build (engine 0.1.106, fast profile)

A homebrew summon entry loads; dropping any of `source`, `schema_version`, `alignment`, `initiative`, `proficiency_bonus`, `speeds`, `type`, `size` or `senses` fails. `command` works on the cast turn. `repeat` is refused on the cast turn and works later. A `long` summon pre-cast makes no creature. Spell batch upcast rows come from `has_upcast_rule` (`bench-core/src/spell_lift.rs`), read from the code, not run.

## Audit problems

- Round 1, blocking: the stat block bullet omitted required keys. Fixed.
- Rounds 1 and 2, minor: live win check, initiative slot and cast-turn attack unevidenced. Rebutted with ADR 0026 and command output.
- Round 2, minor: key list unverified. Rebutted: it matches `required` in `bench schema monster`.
- Round 3, minor, declined: `actions` not shown to be a schema property. The SRD summon templates all use it and load.

## Gates

Commit gate: auto, no question (child of wayfinder-master).
