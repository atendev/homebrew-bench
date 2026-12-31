# Per-feature rules epochs

With one rules epoch (ADR 0033), a change to one feature's behaviour re-runs every row. The user asked for engine-overhaul ticket 058, so each feature now has its own epoch.

## Decisions

- **`RULES` lists the features and their epochs**: `core`, `zones`, `summons`, `repeat_saves`, `reactions`, `counterspell`, `restrained`, `behavior_tables`, `save_marks`, `frightened`, `kill_bands`, `marks`, `grapples`, `repeat_damage`, `save_advantage`, `charmed`, `granted_advantage`. `core` is `RULES_EPOCH` and is in every row.
- **A row's features come from its inputs, not from a list kept by hand.** A walk over the effect trees (`Effect::children()`) reads the fixture, the party the row fights, the panel members it fights, and every spell in its spell closure, including delayed effects and summon templates. The match over effects has no wildcard, so a new effect has to name its feature.
- **An epoch at 0 is left out of the fingerprint.** So adding the table moved no committed fingerprint, and no re-stamp, regen or hand edit was needed. A row reads a feature's epoch from its first bump on.
- **What a feature covers is what the walk detects.** `zones` is a `zone` effect. `summons` is a `summon` effect. `repeat_saves` is an `until_save` duration, repeat-save damage or a save count. `repeat_damage` is a save with `repeat_damage`. `reactions` is an entry under `reactions` or a spell with a reaction casting time. `counterspell` is a `counter_spell` effect or a spell-cast trigger. `restrained` is a `condition` effect that lands Restrained. `behavior_tables` is a `behavior_table` modifier target. `save_marks` is a source-only `extra_damage` modifier on the target in a saving throw's failure list, Hit Point bands and `choose_one` options included. `frightened` is a `condition` effect that lands Frightened. `charmed` is a Charmed condition that no Incapacitated sits beside in the same effect list with the same duration and `ends_on_damage`, since such a bearer never acts against its charmer; Charmed in a grapple's `also` list counts too. `kill_bands` is a Hit Point band that holds `dies` or `drop_to_zero`, the `otherwise` list not counted. `marks` is a source-only `extra_damage` modifier, wherever it sits. `granted_advantage` is an `attacks_against` modifier with `advantage` borne by the target, as Faerie Fire's is; one the user of the ability bears, as Reckless Attack's, is not. Opportunity Attacks, modifiers that take Reactions away, death saves and everything else are `core`.
- **Bump a feature only when the change cannot reach a fight whose inputs lack it.** Any doubt bumps `core`. A change to the batch tactics policy follows the same rule: one confined to a feature raises that feature's epoch, and any other raises the policy version. The policy version stays one number in every fingerprint.
- **When the canary runs.** The author picks the feature by hand, which is computing a dependency by hand, so the canary is the guard. After a feature bump and its regen, run `bench baseline verify --sample 40 --threads 4`: the sample is drawn from every row, so it reaches rows the bump left alone, and those rows are the claim being checked. A batch merge that touches the engine or the policy runs it too. A failure means the wrong epoch was bumped: raise `RULES_EPOCH` and rebuild in full.

## Consequences

- A feature bump stales only the rows that use it, and `status` names the feature and both epochs on a stale curve row.
- A journal is discarded after any bump, as before.
- A new feature needs a `Feature` variant, a `RULES` entry at 0 and a detection rule. That moves no fingerprint.
- Live saves are unaffected. They keep their rules vintage (ADR 0035).
