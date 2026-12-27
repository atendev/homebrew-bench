Ticket question: Is damage on a failed repeat save, tied to the fear effect (SRD 5.2.1 Weird), worth adding to the closed effect vocabulary (ADR 0005), and how would the effect express it? This is a design ticket: it decides vocabulary and cost and surfaces build tickets; it writes no engine code. Done when: the Resolution section answers both halves (worth it? how expressed?), with the reason, and names the build tickets with blocking links.

Notes and decisions:
- Map notes: closed effect vocabulary with agent clauses (ADR 0005); homebrew never gets a default, an entry that can't be modeled is refused; regen tickets regenerate the spell baseline and run one at a time; the report compares a spell with same-level SRD spells.
- 038/053: `until_save {ability, dc?}`; a condition or timed modifier that is a direct element of a save's `on_failure` with no dc takes that save's DC; instances sharing source, source_ability, ability and DC roll once (bench-core/src/engine.rs:3032 `grouped_repeat_saves`; Duration at bench-core/src/effect.rs:368-411; SavingThrow at effect.rs:259-275).
- 054/057: with settings.end_of_turn_repeat_saves every until_save rolls at the end of the bearer's own turn; no per-instance timing.
- 058: `until_save` takes `concentration: true`.
- 077 left Weird out (test pin bench-core/src/spell.rs:987-992); 078 left Phantasmal Killer out for the same gap; ticket 115 asks the same question for Phantasmal Killer.
- 096: Conjure Elemental's 4d8 on a failed (start-of-turn) repeat save waits on this ticket; its build ticket is blocked by 106.
- Upcast `extra_dice {dice, damage_type?}`: bench-core/src/spell.rs:25-40.
- SRD 5.2.1 text: Weird: Wis save, fail 10d10 Psychic + Frightened for the duration, success half only; a Frightened target saves Wis at end of each of its turns, fail 5d10 Psychic, success ends the spell on it. Phantasmal Killer: Wis save, fail 4d10 Psychic + disadvantage on ability checks and attack rolls, success half and the spell ends; end of each turn Wis save, fail takes the Psychic damage again, success ends; +1d10 per slot above 4. Conjure Elemental: fail 8d8 + Restrained; start of each turn repeats, fail 4d8, success ends Restrained; +1d8 per slot.

Evidence: the work is the `## Resolution` section of .plan/maps/spell-testing/tickets/106-weird-fear-plus-repeating-damage.md (committed as eab5eaf; `git show eab5eaf` shows the diff). Judge round 1 against the Done-when line above first.
