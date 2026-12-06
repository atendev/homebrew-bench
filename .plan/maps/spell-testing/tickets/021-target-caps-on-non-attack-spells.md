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

- **Field.** A spell entry takes an optional spell-level `target_count: N`, with N at least 1 or the entry fails to parse. It caps the effects that today take every id passed, the open set in `TargetCount::of` (cast_card.rs:38-50): SavingThrow, Damage, Condition, Heal, ForcedMove, CounterSpell, TimedModifier on a target, a Teleport of a target, and TempHp when ids are passed (engine.rs:717-724 applies it to every id, or to the caster when none are passed). No SRD entry uses TempHp today. Attack and Area keep their own counts. The parse checks every cast level from the spell's level to 9, reading the cap and each Attack's count through `engine::cast_effects`. If the cap is below some Attack count at any of those levels, the entry fails to parse. A higher cap is legal, for example an attack on one target and a buff on up to three. An entry with an Area effect takes no spell-level cap, and one that has both fails to parse, because the Area's own count governs. The effect vocabulary does not change (ADR 0005).
- **Absent cap.** An entry with no `target_count` takes every id passed, as today. This covers saves that hit each creature in an area but carry no Area shape. The cast card keeps "takes 1 or more target ids" for them.
- **Who refuses.** The engine's cast path refuses a cast whose id count is above the cap at its cast level. The same check covers live `bench action`, batch swaps and any stat block action that casts, including a monster's. The refusal is an engine error with the cast card's sentence ("casts bless at level 1, which takes 1 to 3 target ids; 4 given"). Nothing resolves and no slot is spent. In batch it is an error, never a silent skip. The new refusal checks only the spell-level cap. Attack and Area counts keep today's rules on every ability, cast or not. Live `bench action` already refuses an over-count through `check_action_targets`, and the engine still truncates to the count (engine.rs:540, :792). On a capped entry, `TargetCount::of` takes the spell-level cap as its max and 1 as its min, even when every effect would read 0 alone (a TempHp-only or empty-effects entry), so the live check and the engine refusal accept the same counts. In a mixed entry, such as an attack on one target and a buff on up to three, the cap allows 3 ids. The Attack hits the first 1 by the existing first-N order, and the buff lands on all 3. That order is the defined rule, not a mismatch, and the card states it ("takes 1 to 3 target ids; the attack hits the first 1"). No SRD entry mixes a top-level Attack with an open effect today, so this applies to homebrew only. Batch needs that truncation: `area_plan` sizes its list from `policy.area_counts` plus caught allies, so it can pass more ids than an Area's `target_count` (tactics.rs:1202-1210). Attack and Area resolution code does not change, so monster and area numbers are expected not to move. That is a prediction, which the build's row-equality assertion checks (see Fingerprints).
- **Fewer ids.** A capped cast takes 1 to N ids, because the SRD says "up to". The engine refusal checks both bounds on a capped cast, so it refuses zero ids as well as N+1. An uncapped spell keeps today's zero-id rule, which live `bench action` refuses through `check_action_targets` (cast_card.rs:93-95). The card reads "takes 1 to N target ids", or "takes 1 target id" when N is 1. The cap counts the ids passed, never the caster. Self effects take no id, as now.
- **Upcast.** `extra_targets` on an effect with no count of its own raises the spell-level cap by `count` per slot above the spell's level. An entry may hold at most one scaling rule with `extra_targets` on an open effect, so two buff effects cannot raise the cap twice. A second such rule fails to parse. Each of the nine SRD entries has exactly one (`scaling[0]`). On Attack or Area it still raises that effect's own count. The card and the refusal both read the cap through `engine::cast_effects` at the level `engine::cast_level` gives, so they cannot disagree. An entry with `extra_targets` on an open effect and no `target_count` fails to parse and names the missing field, for SRD and homebrew alike. Cantrips get no target scaling.
- **SRD backfill.** Every SRD entry whose rules text names a creature count gets a cap, read from `data/srd/2024` text. This covers the nine entries with documentary `extra_targets` (bane, bless, charm-person, command, hold-person, invisibility, charm-monster, hold-monster, and chain-lightning at 4, its first target plus three leaps), and counted spells with open effects such as cure-wounds, healing-word, mass-healing-word, mass-cure-wounds, prayer-of-healing and haste. Magic Missile is the one cap not read from SRD text. It gets a cap of 1 because the engine applies every dart to every id, so three ids deal nine darts today. The SRD lets the darts go to "one creature or several", and the entry cannot model that, so a split cast is refused rather than resolved wrong. The split stays an agent clause under ADR 0005: the agent casts at one target and applies the other darts' damage by hand with `bench override` and a reason (ADR 0006). Batch never splits darts, and its plans pass one id, so batch numbers do not change. Fireball, lightning-bolt, shatter and burning-hands stay uncapped.
- **Homebrew.** Intake writes `target_count` whenever the pasted text names a count, and flags it when inferred, which the flag list already allows. A homebrew file with no cap keeps working. A file with `extra_targets` on an open effect and no cap now fails, with a message naming the field. A homebrew entry's own fingerprint hashes the entry, so it moves only when the entry changes. The replay header's engine version moves with the build, as it does on every engine bump.
- **Fingerprints.** The backfill edits `effects.json`, so the `effects` fingerprint in `spell-lift.json` moves. `curve.json` does not fingerprint the effects file. Batch lift numbers are expected not to move, because tactics never pass more than one id to an open-effect spell and every cap is at least 1. `plan_for`, `modifier_plan` and `heal_plan` put one id in `targets` (tactics.rs:837, 923, 1106, 1139). `area_of` looks through casts but finds only Area effects (tactics.rs:1863-1869). `prose_area` matches only an ability whose own effects are a lone SavingThrow (tactics.rs:1873-1876), so a stat block action that casts, whose effects are a `Cast`, never reaches it, on the panel, the curve or a spell-lift swap. This is still a prediction until the build checks it. The build regenerates the spell baseline and asserts that every measured row's numbers match the old file. The regeneration doubles as proof that batch did not move. The engine refusal is a rules change, so the build bumps `ENGINE_VERSION`. That moves the `engine_version` fingerprint in both `spell-lift.json` (spell_lift.rs:609) and `curve.json`. The spell baseline regeneration re-stamps the first. The curve reports itself stale through `Baseline::stale_reasons` until its next regeneration, as ADR 0016 did.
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
- gemini: DISAPPROVE 6. It judged the text before the round 1 fixes, so re-check each point against the fixed text:
  1. blocking: the text contradicted itself on Attack/Area casts with no cap. Probably fixed by the "Who refuses" rewrite.
  2. blocking: `extra_targets` on an Attack can raise its count above a static spell-level cap. Define the order (check the cap against Attack counts at each cast level, or scale both) and what happens when several open effects carry `extra_targets` (sum them, or allow only one).
  3. blocking: "tactics never pass more than one id" is shown only for spell-lift swaps. A panel or curve caster's stat block action whose `desc` triggers `prose_area` could pass several ids. Check how prose_area handles a `cast` action (tactics.rs:1873 matches a lone SavingThrow only, so it likely cannot fire on a cast) and cite it.
  4. blocking: the list of capped open effects leaves out CounterSpell (cast_card.rs:23-52).
  5. minor: engine-version stamping is left to "earlier tickets", but engine_version sits in the curve and spell-lift fingerprints, so say plainly that it moves.
  6. minor: require `target_count >= 1` at parse time, and say whether the engine (not only live) refuses zero ids.

Left, in order:
1. Triage gemini's round 1 reply.
2. Run round 2: claude (dissenter) and gemini if it dissents, then a confirming round for gpt on the changed hunks. Brief: `assets/021-audit-brief.txt`. Regenerate `assets/021-audit-diff.patch` and add the ledger rows. The last round used is 1.
3. On APPROVE, fill the report's Audit section and delete `021-audit-brief.txt` and `021-audit-diff.patch`.
4. Commit, then run the Timing close, delete this section, commit, push, and return DONE with Questions answered (Q1-Q14 from the report table).

Read first: this ticket and the report.
