# Ticket 004: User-facing batch speed defaults, decision report

Grilling ticket, resolved in auto mode. The main thread wrote the questions and recommendations from the code and audits. A grilling subagent (Sonnet) stood in for the user and answered. The council audited the result. No Rust, test or ADR file changed. The ADR 0020 wording below is agreed for ticket 020 to add when it lands.

## Facts checked in the code (worktree at 00f271e)

- `bench/src/main.rs:361-363`: `bench batch --threads` defaults to the literal 4, and its help says a monster batch ignores it. The generators use `default_threads()` = `min(cores, 4)` (`main.rs:1199-1201`).
- `rng.rs:114` `derive_fight_seed(master_seed, fight_index)` is SHA-256 of the two. `batch::play` gives fight i at party level L the global index `fight_index(L, i, fights) = (L-1)*fights + i` (`batch.rs:763`, seed at `batch.rs:833`). So the seed depends on level, i and the fight count, never on the thread count. At every level above 1 it does depend on the fight count, and a lift row runs one party level (1, 3, ... 17).
- `batch::Invocation` records monster, party, assumptions, assume, assume reason and spell files. It has no thread count, so the JSON can stay identical across thread counts.
- `spell_lift.rs` `measured_row` and `member_lift` read only `win` and `casualty` from each control `FightRecord`, and the sample pick reads `win` and `index` (`!c.win && s.win`). The sample replay re-runs the spell fight, not the control. So a stored control needs two bits per fight, and the fight's index is its position.
- ADR 0033 already names a control run as a row kind, with its control spell level and its level's panel members in the fingerprint. `CONTEXT.md:216` lists it. No vocabulary change is needed.
- Ticket 008's `ControlCache` shares controls in memory within one generator run. Nothing is stored today.

## Decisions

Who made each decision: the main thread proposed every option and a recommendation, and the grilling subagent decided. Every decision took the recommendation unless noted.

### Point 1: threads for a monster batch

| # | Question | Options | Decision |
|---|---|---|---|
| 1 | Honor `--threads` in `bench batch <monster>`? | yes; no | **Yes.** Output is identical by construction, and wall time drops about 4x. |
| 2 | Default for `bench batch` (monster and `--test-spell`)? | `min(cores, 4)` via `default_threads()`; literal 4; 1 | **`default_threads()`**, the generators' policy. It never uses more threads than cores and keeps the CPU cap. |
| 3 | Thread count in outputs? | stderr only; record in invocation | **stderr only.** JSON, `report.txt`, logs and replay commands never carry it. 021 requires byte-identical output across thread counts. |
| 11 | ADR for point 1? | none; new ADR | **None.** It changes speed only. 021 updates the help text, the default and the skill docs it already lists. |
| 15 | May 021 split threads locally if 017 slips? | keep 017 dependency; local split | **Keep the dependency.** One pool and one thread policy (A6). |

### Point 2: stored control outcomes for a spell test

| # | Question | Options | Decision |
|---|---|---|---|
| 4 | Store per-fight control outcomes? | yes, with live fallback; no | **Yes.** It halves a user spell test and lets a one-spell regen run zero control fights. |
| 5 | Where? | `controls` section of `spell-lift.json`; bits in `spell-panel.json`; new `spell-controls.json` | **`controls` section of `spell-lift.json`**, one row per control and panel member, each with an ADR 0033 fingerprint. One generator output, one journal, one atomic rename. The panel file cannot hold the four cantrip controls, and it would tie control staleness to panel cells, which ADR 0033 keeps apart. |
| 6 | When may a run use a stored row? | fingerprint from the run's own inputs matches; stored row fresh against committed data | **Two gates, both per row.** (1) The ADR 0033 fingerprint computed from the run's own inputs matches the stored row's: party, spell closure, lighting, round cap, seed, fight count and panel members. (2) The run carries no assumption that can reach the control. Stored rows ran with none, and ADR 0033 keeps assumptions out of the fingerprint for that reason, so this is a separate check: every assumption must be a clause of a spell outside the control's spell closure. The other option gives wrong numbers for a custom party or a policy-constant assumption. Gate (2) and the closure wording came from the council (Gemini seat, round 1). Round 1 put assumptions inside the fingerprint and exempted "the tested spell's clauses", which fails when a panel fixture or another party member can cast the tested spell. |
| 7 | Fight count | serve `--fights N` up to the stored count from the first N outcomes; reuse only at the stored count | **Reuse only at the stored count** (changed in round 3, decision 16). Round 1 chose prefix reuse, but the council's round 1 asked for evidence, and `batch.rs:763` shows a fight's index, and so its seed, depends on the fight count at every level above 1. The fight count is already a fingerprint input, so the fingerprint match alone decides. Any other count runs live. |
| 8 | Fallback reporting | stderr only, output unchanged; add `control_source` to the JSON | **stderr only.** JSON, `report.txt` and logs are the same as with stored controls. A live control is current, so it never counts as a stale row in the report. |
| 9 | Forcing a live control | hidden `--live-control`; library option only; env var | **Hidden `--live-control`** mapped to a library option, which also gets Rust tests. The verify skill drives the release binary, so it needs a CLI switch. |
| 10 | ADR placement | "as built" note in ADR 0020; new ADR | **"As built" note in ADR 0020.** ADR 0033 needs no change: control runs are already rows. |
| 12 | Fallback granularity | per control row; all or nothing | **Per control row** (one control and one member). A party edit at one level sends only that level's rows live. |
| 13 | Fallback line count | one summary line; one line per row | **One summary line per run**, only when some ran live: "N of M control runs ran live: <first two or three reasons>". This follows ADR 0033's report wording. A custom `--party` would otherwise print 78 lines. |
| 14 | ADR 0020 wording | see below | **Amended by the grilling subagent** in round 2 (seed added to the inputs) and again in round 3 (prefix rule replaced, fight count added to the inputs). |
| 16 | Prefix reuse after the `fight_index` finding | reuse only at the stored count; prefix at party level 1 only | **Stored count only.** A level-1 special case adds a rule for one row in nine, and the default `--fights` (100) already matches. |
| 17 | ADR sentences for the fight count | see below | **Accepted with an amendment** to the reason clause. |
| 18 | Does thread independence still hold? | yes; no | **Yes.** The index depends on level, i and fight count, not on the thread. 021's `--threads 1` vs `--threads 4` comparison stays. |

## Agreed ADR 0020 note

To be added by ticket 020 as a new bullet after "The row's own control, as built":

> - **Stored control runs, as built (engine-overhaul ticket 020).** `spell-lift.json` stores each control run as a row: one per control (a party level and the spell level taken off the caster) and panel member. The row holds each fight's win and casualty bits, the only part of a control fight a lift row reads, and an ADR 0033 fingerprint. `bench batch --test-spell` and the spell generator use a stored control run only when the fingerprint computed from the run's own inputs matches the stored row's. Those inputs are the ADR 0033 fields: the party, the control's spell closure, lighting, the round cap, the seed, the fight count and the panel members. Stored rows run with no assumptions, so a run also needs every assumption it carries to be a clause of a spell outside that control's spell closure. A run at another fight count runs its controls live, because a fight's seed comes from its index within the whole level range, and that index depends on the fight count. Any other control that fails either check also runs live, as before, and the run prints one summary line saying how many control runs ran live and why. The output is the same either way: a live control is current, so it never counts as a stale row. The hidden flag `--live-control` makes every control run live, so the two paths can be compared. The control and its seeds are unchanged. Only where its outcomes come from has changed.

## Effect on the follow-on tickets

- [Monster batch honors --threads](../tickets/021-monster-batch-honors-threads.md): confirmed, unchanged in scope. Add to its work: switch the `bench batch --threads` default to `default_threads()` and fix the help text at `main.rs:361`.
- [Stored control outcomes for spell tests](../tickets/020-stored-control-outcomes-for-spell-tests.md): confirmed. Decisions 5 to 9, 12 to 14, 16 and 17 fix its storage place, reuse rule, fight-count rule, fallback line and forced-live flag. Its Notes item "check whether per-fight seeds are prefix-stable" is answered: they are not, so reuse is at the stored count only. It adds the ADR 0020 note above.

## Audit

Council auto mode, two seats: Claude (Haiku) and Gemini (gemini-4-neon). GPT was skipped because Copilot had 18 credits, at or under the 20-credit floor. Deslop was skipped because the diff holds no code.

- Round 1: Claude APPROVE 8, three minor problems. Gemini DISAPPROVE 6, three blocking problems and one minor.
- Round 2: Claude APPROVE 8, one minor problem. Gemini APPROVE 8, one minor problem. **COUNCIL APPROVE, round 2.**

| Problem | Seat | Status | Fix or reason |
|---|---|---|---|
| ADR note was conditional on a prefix guard test | Claude, minor | fixed | Prefix reuse dropped, so the wording has no condition. |
| Prefix claim unverified | Claude, minor | fixed | Checked the code and found the claim false (`batch.rs:763`). Decision 7 changed in round 3. |
| Fights are in the fingerprint, so prefix matching contradicts ADR 0033 | Gemini, blocking | fixed | Same fix: reuse only at the stored count. |
| "The tested spell's clauses" exemption fails when a fixture or other member can cast it | Gemini, blocking | fixed | Every assumption must be a clause of a spell outside the control's spell closure. |
| Assumptions placed in the fingerprint contradict ADR 0033 | Gemini, blocking | fixed | Assumptions are a second gate outside the fingerprint. ADR 0033 is unchanged. |
| "Effects file" instead of spell closure | Gemini, minor | fixed | The note says "the control's spell closure". |
| Subagent stood in for the user | Claude, minor | declined | Auto mode by design. The master reports to the user. |
| Sample-pick claim not found in `spell_lift.rs` | Claude, minor | rebutted | `spell_lift.rs:660` picks `!c.win && s.win`, and `:662` replays the spell fight with `replay_fight`. |
| Input list reads as all ADR 0033 fields but is a subset | Gemini, minor | declined | It lists the inputs a user run can vary. When 020 adds the note it should say "include, among the ADR 0033 fields," so the list does not read as complete. |
