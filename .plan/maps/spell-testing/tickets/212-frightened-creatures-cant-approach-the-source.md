---
id: 212
title: Frightened creatures can't approach the source
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

How should the engine stop a Frightened creature from moving closer to the source of its fear?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [162](162-forced-dash-of-a-frightened-creature.md).

## Resolution

**The engine refuses the move, and the batch planner doesn't plan it.** One shared check answers both: `mover` has a Frightened condition whose `source` is that creature, and the move ends in a nearer range band to it than the pair holds now. Resolved in auto mode: a sonnet grilling subagent decided 13 questions in one round. Report: [212 report](../assets/212-frightened-creatures-cant-approach-the-source-report.md). Evidence: [prototype patch](../assets/212-prototype.patch), [probe](../assets/212-probe.py), output at [1000](../assets/212-probe-output.txt) and [4000 fights](../assets/212-probe-output-4000.txt).

**What "closer" means.** Near to engaged, far to near, or far to engaged. An engagement on either side reads as engaged. Otherwise the stored band counts, and a missing or leftover "engaged" band reads as near, as the planner already reads it.

- Legal: staying engaged with the source, moving within a band, moving away, and the source coming to the creature. Dash and Disengage change nothing. An Opportunity Attack on the way out is unaffected.
- Legal, as a known approximation: engaging a third creature that is itself engaged with the source. The move changes only the band to that third creature, so the engine records no change in distance to the source. From far this can really bring the creature closer. In live the DM decides.
- An untargeted move to near is checked against every source. If one is far, the whole move is refused.
- **Sight doesn't matter.** Only the Disadvantage part of the condition has a line-of-sight clause.
- **Each instance bars only its own source.** An instance with no source bars nothing, and the move logs an `ASSUMPTION` line when it closes on anyone. This differs on purpose from the Disadvantage part, which then applies against everyone: a field left out of an override shouldn't freeze a melee creature.
- The rule holds while the source is in the encounter, alive or not, as the Disadvantage part does.
- Only a willing move is barred. Forced moves and teleports use other code and keep working. A `move_then_attack` at a source the mover isn't engaged with is refused.

**Live.** The refusal comes before any Opportunity Attack, movement or state change. It names the source, says `--target <other id>` moves toward someone else, and says a move against the creature's will is set by override.

**Batch.** A melee-only plan skips a barred target and tries the next opponent. Ranged and thrown plans are unchanged. Strike plans and the no-plan fallback are the only places the planner moves a creature toward another; area, zone, heal and modifier plans carry no such move. With no plan, the creature closes on the highest-ranked opponent it may approach, and stays put if there is none. No Dodge ([171](171-dodge-as-an-action-any-creature-can-take.md)). Frightened stays priced at 0.25 of threat.

**Measured** with the prototype, same seeds, 4000 fights a row, party win rate:

| Monster with an at-will 60-foot cone of fear | Frightened for | Rule off | Rule on |
|---|---|---|---|
| Hydra, party level 5 | one turn | 70.0% | 67.2% |
| | until a save | 65.1% | 60.9% |
| Tyrannosaurus Rex, level 5 | one turn | 94.4% | 93.1% |
| | until a save | 93.4% | 91.1% |
| Stone Giant, level 4 | one turn | 19.1% | 19.2% |
| | until a save | 15.9% | 15.8% |

The four Hydra and Tyrannosaurus rows pooled lose 2.6 points, 95% interval about 1.8 to 3.5 treating all eight samples as independent. The Stone Giant rows show no detectable effect (each row is good to about 1.7 points). The probe monsters are fixture copies with the fear added, written to a scratch folder; the committed fixtures have no modeled fear.

Without the fear ability, the three monsters' results are the same with the rule on and off. Spell win lift (6000 fights) barely moves: Fear as it is today -0.1 to 0.0 points, Fear with [162](162-forced-dash-of-a-frightened-creature.md)'s lost action +4.4 to +4.2, Conjure Fey +0.0 both ways. Each difference is well inside the 95% intervals.

**Versioning.** A new last rules vintage step, `FearApproach`, gates the check in the engine and the planner. A new `frightened` feature in `RULES` starts at epoch 1, detected on any `condition` effect that lands Frightened, in spells and in stat block abilities. No `RULES_EPOCH` or `POLICY_VERSION` bump. Expected stale: the Fear and Conjure Fey spell-lift rows only, because a scan of every effect tree in `data/spells`, `data/fixtures` (all 341 monster stat blocks) and `data/party` finds Frightened in those two entries alone, no fixture or standard party member uses either spell, and fixtures' own fear is prose.

**Records.** The build amends ADR 0017 (the rule, and why sight and a missing source are read differently from the Disadvantage part), 0012, 0035 and 0036. No new ADR and no new glossary term.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build the can't-approach rule**: task, AFK, regen, blocked by [Build Fear's lost turns](211-build-fears-lost-turns.md), because both regenerate Fear's row. Everything above, plus the live skill text (`.agents/skills/homebrew-bench/references/live-mode.md`). Skills: `tdd`, `domain-modeling`, `code-review`. The patch is a sketch behind an environment variable, not code to merge. Tests:
   - each closer band pair is refused, and each legal move above passes;
   - an untargeted move with one source far; two instances with two sources; no source; a dead source; an unseen source;
   - the `frightened` feature is detected on a stat block ability (action, trait, aura zone) and on a spell, nested effects included, because no fixture models one and `status` would not show a gap;
   - a refused move spends nothing and opens no reaction window; `move_then_attack` is refused;
   - a pull still works, and so does the source engaging the creature;
   - batch: a melee-only creature goes to the next opponent, stays put against a lone source, and a creature with a ranged attack uses it;
   - an encounter below `FearApproach` still allows the move, and replays to the same hashes.

   If `bench baseline status` names more than the two rows, stop and ask. Then run `bench baseline verify --sample 40 --threads 4`, and `scripts/slow-tests.sh` if a simulation test was added.

Timing: wall 15m, active 13m, user 0s, wait 2m, blocked 0s | grill 2m, research 6m, audit 6m (3 rounds) | tools 58 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 187k | cost $2.78 opus-5-6 + $0.02 haiku-5-5 + $0.09 sonnet-5-5
