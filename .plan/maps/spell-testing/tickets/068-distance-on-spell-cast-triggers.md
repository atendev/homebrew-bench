---
id: 068
title: Distance on spell-cast triggers
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Should a spell-cast trigger carry a distance filter, given that ADR 0019 reads "within 60 feet" as any combatant and so a homebrew "within 5 feet" reaction opens a window against any enemy caster?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Spell-cast reactions that counter nothing](052-spell-cast-reactions-that-counter-nothing.md), which names it as a known limit: batch overstates such reactions until this is decided. See its decision report: [../assets/052-spell-cast-reactions-that-counter-nothing-report.md](../assets/052-spell-cast-reactions-that-counter-nothing-report.md).
- This is about the trigger, not the reaction's effect. Whether the effect is legal against a far caster is the engine's legality predicate that [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) adds.

## Resolution

Yes. The `spell_cast` trigger gains an optional `within_feet`, read through ADR 0017, and the engine filters each spell-cast reaction option by it when it lists windows. Live and batch both honor it. Resolved in auto mode, with a grilling subagent answering in two rounds. Decision report: [../assets/068-distance-on-spell-cast-triggers-report.md](../assets/068-distance-on-spell-cast-triggers-report.md).

- **The key.** `trigger: {spell_cast: {caster: enemy, within_feet: <n>}}`. `n` is a positive integer copied from the text, measured from the caster to the reactor. If the key is absent, the reaction reaches the whole encounter, as it does today. The loader refuses 0. Under ADR 0017, a value of 5 or less reads as engaged (`within_5_feet`: either combatant holds the other in its engagement list). Any longer value reads as anywhere. The loader accepts it and it filters nothing today. Homebrew entries written from now on carry their number, so a later positional model can read them without a new intake. The three SRD Counterspell entries would gain the key then (see Versions). The key is additive, so `schema_version` stays at 1.
- **Per option, read once.** `spell_cast_windows` keeps only the spell-cast reactions whose `within_feet` the caster meets. It does this before deciding whether the reactor has a ready option, so a reactor with no option left gets no window. Distance is read once, when the cast is held and the windows are listed. The window list is then fixed for that cast. In live mode an engagement change made while the cast is held does not open or close a window; the DM sets engagement before the cast (see Live mode). A reactor that has Counterspell (60 feet) and a homebrew "within 5 feet" reaction, and is not engaged with the caster, gets a window that lists only Counterspell.
- **One check.** Out-of-range options never reach a window. So the shared legality predicate from [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) never sees one and needs no distance check of its own. The batch policy is unchanged.
- **Versions.** The engine version moves. The policy version and the fixture-set and party fingerprints stay, because no shipped entry uses the key. The SRD Counterspell entries for the Mage, Archmage and Lich stay as they are, since their "within 60 feet" reads as anywhere. A later ticket that makes distances past 5 feet readable adds `within_feet: 60` to those three entries in the same change.
- **Intake.** When a spell-cast reaction's text says "within N feet" of the reactor, the agent copies N into `within_feet`. "A creature you can see within 5 feet" also gets 5, and sight stays unread. That is the reading ADR 0019 already gives every spell-cast reaction, including the shipped Counterspell, whose casting time is itself sight-gated ("when you see a creature within 60 feet", `data/srd/2024/5e-SRD-Spells.json:2670`). Refusing homebrew for a sight clause would hold it to a stricter rule than the SRD entries. Sight for all reactions belongs to the later sight ticket ADR 0019 names. "Adjacent" or "touching you" gets 5. Text with no distance leaves the key out. The agent never writes 0. Shapes measured from somewhere else, such as "casts a spell targeting an ally within 5 feet of you", or an ally's cast, are refused as unmodelable under the never-a-default rule.
- **Live mode.** A reactor out of range gets no prompt. Engagement is the one position record. It already governs Opportunity Attacks, close combat and Prone. When the scene and the record differ, the DM corrects engagement before the cast, and the correction applies to every rule at once. This adds no new override and no new flag. The DM never changes engagement only to open or close this window. The live-mode docs say why the prompt did not appear.
- **Known limits.** The batch planner does not value standing engaged with an enemy caster so that a 5-foot reaction can fire. Such a reaction fires only where engagement already puts the reactor, so it reads a little weaker than it plays. The hit trigger gets no distance key; "a creature within 5 feet hits you" stays approximated by `attack: melee`. Target-relative shapes stay unmodeled and are refused at intake.
- **The 052 limit.** When the build lands, the overstatement recorded by [Spell-cast reactions that counter nothing](052-spell-cast-reactions-that-counter-nothing.md) is lifted for caster-to-reactor distance. ADR 0019 gains a bullet that amends its "within 60 feet" line, says the filter is caster-to-reactor only, and says target-relative shapes are refused at intake. ADR 0017's line "No reaction trigger reads the 'within N feet' reading yet" is updated.
- **Delivery.** One AFK build ticket, Build distance on spell-cast triggers, blocked by nothing. It is independent of 067's pricing. Scope: the key on `ReactionTrigger::SpellCast`, the loader refusal of 0, the JSON schema, the filter in `spell_cast_windows`, and the ADR 0019, ADR 0017, ADR 0005 and CONTEXT.md updates. It also covers the homebrew intake docs (the copy rule above) and the live-mode docs line, and an engine version bump. Tests: engaged and not-engaged windows with a 5-foot option, the mixed Counterspell-plus-5-foot case, a 60-foot option that still opens unengaged, absent-key behavior unchanged, and the loader refusing `within_feet: 0`.

Timing: wall 7m, active 5m, user 0s, wait 1m, blocked 0s | grill 2m, audit 4m (3 rounds) | tools 64 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 132k | cost $2.51 opus-5-5 + $0.02 haiku-5-5 + $0.08 sonnet-5-5
