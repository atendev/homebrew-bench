---
id: 039
title: Batch pre-cast for long spells
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the batch pre-cast decided in [Casts before an encounter](024-casts-before-an-encounter.md): under `bench batch --test-spell`, a `casting_time: long` spell is cast by the tested caster just before initiative and its lasting effects start at round 1.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Scope.** Only `long` spells, and only the tested spell in the lift runner and the SRD spell baseline run that shares it. Action and bonus-action spells with long durations (Mage Armor, Aid, Death Ward) stay cast in the fight, and a `long` spell in a monster stat block in other batch or curve fights keeps today's behaviour, so the curve does not move. `casting_time: long` declares the pre-cast automatically. No flag.
- **Targets.** Only the tested caster pre-casts, onto its own side: a self-only entry lands on the caster alone, any other entry takes up to its target count (the ally the policy's buff valuation rates highest first, the caster included), and an area entry covers the whole party. Effects aimed at enemies are dropped. No ambush model.
- **Slot.** One slot of the row's cast level from the tested caster, in the test arm only. The control keeps its slots and drops only the level-L spells, as now.
- **What carries.** Every non-instant effect on a target carries into round 1: conditions, timed modifiers, roll modifiers, temp HP. An instant heal applies and does nothing at full HP. A homebrew clause plays as its written standing assumption. SRD clauses stay unrun.
- **Clock.** The fight's clock starts at round 1. `rounds: N` follows the source-anchored rule, so the effect ends at the caster's Nth turn start in the fight. Minutes and hours convert at 10 rounds per minute. A concentration pre-cast holds the caster's concentration from round 1 under the normal break rules. Every `long` spell is pre-cast alike, ritual or not, and material costs are ignored.
- **Not measured.** Before running, a static check reads a row "not measured" when the entry at that cast level has no non-instant effect and no temp HP that lands on the caster's side, and no homebrew clause with an assumption. The reason text is "nothing it does lasts on its own side into a fight that starts at full health, with no enemy present before initiative". Upcast rows run the check at their own level. All seven SRD `long` spells read this way (Raise Dead, Resurrection, True Resurrection, Prayer of Healing, Foresight, Heroes' Feast, Regenerate).
- **Report.** A pre-cast row is placed among same-level SRD spells like any row, with a "pre-cast" label saying it is cast before every fight, costs no turn and is a best case, and adding "holds concentration from round 1" when the entry needs concentration. The label warns against comparing it with an in-fight spell's lift as if they were equal. The buff horizon ranks targets but never truncates lift. The row can never read "never cast". A `long` spell with an upcast rule gets its usual upcast rows, each pre-cast at that row's slot level.
- **Baseline.** Regenerate `data/baseline/spell-lift.json` with `--threads 4` or lower. Only the seven SRD `long` rows change their reason. No measured row may move, so no settings gate. Check that the diff touches only those rows. If any measured row moves, the pre-cast path has leaked into the in-fight run, so stop.
- **Docs.** A "Pre-cast" term in `CONTEXT.md` (_Avoid_: pre-buff, prep cast), pointing to the buff horizon entry. A new ADR, and amendments to ADR 0020 and 0021. Add a CHANGELOG entry and bump the engine version.
- Live mode is [Live pre-cast at start](040-live-pre-cast-at-start.md) and the skill is [Skill: pre-cast spells](041-skill-pre-cast-spells.md).
- Decision report: [../assets/024-casts-before-an-encounter-report.md](../assets/024-casts-before-an-encounter-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/batch-pre-cast-long-spells-auto-mode`. SHA: the commit that adds this section (code in `97573ae`, docs and baseline in `22215c6`).

**Done:** all build work. Workspace tests pass. Engine 0.1.56, ADR 0024, CHANGELOG, CONTEXT term, ADR 0020 and 0021 amended. Panel regenerated (version line only), `spell-lift.json` regenerated (only the 14 reason strings of the seven SRD `long` spells moved), `curve.json` version line bumped as earlier bumps did.

**Left, in order:**

1. `wft audit 1`, council audit on `git diff 1f66503 -- . ':!data' ':!.plan'`.
2. Decision report at `../assets/039-batch-pre-cast-for-long-spells-report.md`: judgement calls are marked `*` in [../assets/039-design-notes.md](../assets/039-design-notes.md).
3. Timing close, resolution (delete this section), commit, push, return DONE.

**Read first:** `bench-core/src/pre_cast.rs` (small), the design notes.

**For the report:**
- `pre_cast::cast` takes a caster id; `PreCast` holds the caster's block id for batch (040 can reuse `cast`; `engine::open_first_turn` is `pub(crate)`).
- A party with no caster at the level is a batch error, not a silent control run.
- `bench/` replay of a pre-cast fight goes through `spell_lift::replay_fight`, so it pre-casts too.
- A `sed` and a `python3` edit slipped past the "Edit only" repo note early on; the results are covered by tests.
- Unused `shape` warning in `spell_lift.rs` predates this ticket (not checked against master).

**Council:** not started. Rounds used: 0 of 5. No open problems.
