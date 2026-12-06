---
id: 021
title: Target caps on non-attack spells
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Bless, Bane and similar spells take every target passed, so `extra_targets` on them is documentary. Who enforces a spell's target count: the engine, or the agent that builds the cast?

Decide:

- Whether the engine refuses a cast that passes more targets than the spell allows at its cast level, for live casts, batch swaps and stat block actions alike
- How the count scales with upcasting, and where the cap is written in the entry
- What happens to existing SRD and homebrew entries, and whether any replay fingerprint moves

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: the map's old fog item, carried from the [archived map](../../../archive/homebrew-bench-map.md) (Target caps on non-attack effects).
- Related: [Cast card](009-cast-card.md) already refuses a wrong target count for live `bench action`; check how far that goes.
- [ADR 0005](../../../../docs/adr/0005-closed-effect-vocabulary-with-agent-clauses.md) and [ADR 0022](../../../../docs/adr/0022-live-spell-casts-reuse-bench-action.md).
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

The engine enforces a spell's target count. The count is written once per entry, and `extra_targets` makes it scale.

- **Field.** A spell entry takes an optional spell-level `target_count: N`. It caps the effects that today take every id passed: SavingThrow, Damage, Condition, Heal, TimedModifier on a target, ForcedMove, a Teleport of a target. Attack and Area keep their own counts. An entry whose `target_count` is below some Attack count fails to parse. A higher cap is legal, for example an attack on one target and a buff on up to three. An entry with an Area effect takes no spell-level cap, and one that has both fails to parse, because the Area's own count governs. The effect vocabulary does not change (ADR 0005).
- **Absent cap.** An entry with no `target_count` takes every id passed, as today. This covers saves that hit each creature in an area but carry no Area shape. The cast card keeps "takes 1 or more target ids" for them.
- **Who refuses.** The engine's cast path refuses a cast whose id count is above the cap at its cast level. The same check covers live `bench action`, batch swaps and any stat block action that casts, including a monster's. The refusal is an engine error with the cast card's sentence ("casts bless at level 1, which takes 1 to 3 target ids; 4 given"). Nothing resolves and no slot is spent. In batch it is an error, never a silent skip. The new refusal checks only the spell-level cap. Attack and Area counts keep today's rules on every ability, cast or not. Live `bench action` already refuses an over-count through `check_action_targets`, and the engine still truncates to the count (engine.rs:540, :792). Batch needs that truncation: `area_plan` sizes its list from `policy.area_counts` plus caught allies, so it can pass more ids than an Area's `target_count` (tactics.rs:1202-1210). Monster and area numbers do not move.
- **Fewer ids.** A capped cast takes 1 to N ids, because the SRD says "up to". Zero ids stays refused for a spell with a target effect. The card reads "takes 1 to N target ids", or "takes 1 target id" when N is 1. The cap counts the ids passed, never the caster. Self effects take no id, as now.
- **Upcast.** `extra_targets` on an effect with no count of its own raises the spell-level cap by `count` per slot above the spell's level. On Attack or Area it still raises that effect's own count. The card and the refusal both read the cap through `engine::cast_effects` at the level `engine::cast_level` gives, so they cannot disagree. An entry with `extra_targets` on an open effect and no `target_count` fails to parse and names the missing field, for SRD and homebrew alike. Cantrips get no target scaling.
- **SRD backfill.** Every SRD entry whose rules text names a creature count gets a cap, read from `data/srd/2024` text. This covers the nine entries with documentary `extra_targets` (bane, bless, charm-person, command, hold-person, invisibility, charm-monster, hold-monster, and chain-lightning at 4, its first target plus three leaps), and counted spells with open effects such as cure-wounds, healing-word, mass-healing-word, mass-cure-wounds, prayer-of-healing and haste. Magic Missile gets a cap of 1, because the engine applies every dart to every id, so three ids dealt nine darts. Splitting darts stays an agent clause. Fireball, lightning-bolt, shatter and burning-hands stay uncapped.
- **Homebrew.** Intake writes `target_count` whenever the pasted text names a count, and flags it when inferred, which the flag list already allows. A homebrew file with no cap keeps working. A file with `extra_targets` on an open effect and no cap now fails, with a message naming the field. A homebrew entry's own fingerprint hashes the entry, so it moves only when the entry changes. The replay header's engine version moves with the build, as it does on every engine bump.
- **Fingerprints.** The backfill edits `effects.json`, so the `effects` fingerprint in `spell-lift.json` moves. `curve.json` does not fingerprint the effects file. Batch lift numbers are expected not to move, because tactics never pass more than one id to an open-effect spell and every cap is at least 1. This is a prediction until the build checks it. The build regenerates the spell baseline and asserts that every measured row's numbers match the old file. The regeneration doubles as proof that batch did not move. Engine-version stamping follows earlier build tickets.
- **Records.** A new ADR 0023 records spell-level target caps and amends ADR 0022's Targets bullet. The cast card, `spell-intake.md` and the live-mode guide stop saying the agent enforces "up to three".

Surfaced tickets, for the master to number and add:

- Build spell target caps (build, blocked by none): the field and parse rules, the engine refusal, upcast, the SRD backfill, card wording, skill docs, ADR 0023, and the spell baseline regeneration with a row-equality assertion.
- Batch targets up to a spell's cap (grilling, blocked by Build spell target caps).
- SRD area spells without an area shape (grilling, blocked by none): fireball, lightning-bolt, shatter and burning-hands are plain saves, so batch reads them as single-target.

Why: one rule in the engine holds on every path. Writing the count once per spell matches the SRD wording and leaves monster effects alone. Batch keeps one target per plan for now, so the cap changes no numbers. Filling targets up to the cap is a policy decision for its own ticket.

Decided in auto mode by the grilling subagent over three rounds, with every recommendation accepted. Decision report: [assets/021-target-caps-on-non-attack-spells-report.md](../assets/021-target-caps-on-non-attack-spells-report.md).

## Handoff

Branch `t3/target-caps-non-attack-spells`. Context limit hit during audit round 1.

Done: three grilling rounds with a sonnet subagent (Q1-Q14, all recommendations accepted). The Resolution above and the decision report `assets/021-target-caps-on-non-attack-spells-report.md` are written. Round 1 fixes are applied: the refusal checks only the spell-level cap, an Area entry takes no spell-level cap, the fingerprint claim is a prediction, the surfaced tickets are listed in the Resolution, and the homebrew fingerprint wording is fixed.

Council round 1 (full mode):
- gpt: APPROVE 8. One minor (homebrew replay fingerprint wording), fixed.
- claude (haiku): DISAPPROVE 7. Blocking: cast Attack/Area refuse or truncate was ambiguous; fixed, see "Who refuses". Minor: surfaced tickets not named in the Resolution; fixed. Minor: "should not move" stated as fact; fixed.
- gemini: still running at handoff. Read its reply with t3_thread_read on thread `thread:delegated-task:command%3Amcp%3Af7a66560-983a-4a31-9e9b-b712c49f82a4%3Adelegate-task%3A9ff82021-8443-4281-9f0d-4f72943324bc`, and triage it against the fixed text.

Left, in order:
1. Triage gemini's round 1 reply.
2. Run round 2: claude (dissenter) and gemini if it dissents, then a confirming round for gpt on the changed hunks. Brief: `assets/021-audit-brief.txt`. Regenerate `assets/021-audit-diff.patch` and add the ledger rows. The last round used is 1.
3. On APPROVE, fill the report's Audit section and delete `021-audit-brief.txt` and `021-audit-diff.patch`.
4. Commit, then run the Timing close, delete this section, commit, push, and return DONE with Questions answered (Q1-Q14 from the report table).

Read first: this ticket and the report.
