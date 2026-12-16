# 132 Skill: zones in live mode and batch reports: decision report

Branch t3/skill-zones-live-batch-reports-2 (from cb794f2). Docs only: live-mode.md, spell-batch.md, spell-zones.md under `.agents/skills/homebrew-bench/references/`. No engine change. Gate used: wayfinder-runner under wayfinder-master; the repo has no ticket-loop override. Auto mode, two council seats (claude, gemini; copilot under 20 credits).

## Decisions

1. **Where live-mode text lives.** Options: a new reference file, or a "Zone spells" section in live-mode.md. Chose the section (main thread): the steps share the live loop's commands and read in order after "Read `digest.active_turn`".
2. **Live-mode shape.** Six steps: cast, let moments fire, move an aura's members by moving them, enter/leave by hand, watch it end, read the clauses. The cast step says `digest` lists no zones, so the agent takes the zone id and roster from the `ZONE ... begins` line (verified with a built bench 0.1.83). (main thread)
3. **Enter/leave by hand.** The engine drops a placed-zone member itself on `bench move`, a forced move or a teleport (ADR 0025, zone.rs `after_change`), so `bench zone leave` is for departures the engine did not see: a ruling, or the zone moved off a creature. A `with_caster` zone has no move command; the agent leaves and enters per creature. Refusals listed from zone.rs:578-594. (main thread; round 2 gemini blocking item fixed)
4. **Endings.** Concentration end, round duration, bearer's death, placed zone outliving a downed caster, each backed by ADR 0025 Endings and zone.rs `end_zone` call sites. (main thread; round 1 claude blocking item rebutted with the ADR)
5. **Batch row reading.** One "Zone spell" entry under Reading a row with five bullets: per cast, members, once per turn, never cast, left out. Per cast: only the cast step's damage counts, so Spirit Guardians reads 0.0 while its lift is measured and a placed zone with `appear` reads 13.3 (both from real bench 0.1.83 batch runs). (main thread)
6. **Never-cast diagnosis.** Round 2's gemini seat showed an unchosen plan leaves no DECISION line. The bullet now lists the zero-value cases (aura at `far`, ally-only zone), the no-second-cast guard (same zone held, or another concentration zone while concentrating) and says to read the cause from positions and what the caster held; the `reason: zone, <note>` line is described only for a cast that happened. (council seat; fixed)
7. **spell-zones.md.** A pointer line to both new texts. (main thread)
8. **Out of scope.** `while` and `actions: none` are not documented, per the brief.

## Audit

Handoff 1 held round 1 (claude only, DISAPPROVE 6: endings, turn moments and never-cast strings "unevidenced" because it read only the diff files). Round 2 (this attempt): claude DISAPPROVE 6, gemini DISAPPROVE 6. Round 3: claude APPROVE 8, gemini APPROVE 8, gpt skipped (Copilot 18 credits). Both seats got the diff, the two ADRs, and the engine lines in an evidence file.

Round 2 fixed: gemini's three blocking items (never-cast replay, "holding that zone", `zone leave` after engine moves) and three minors; claude's minors 5-6 (placed members leave on move; re-pick conditions). Rebutted with source: the ask-mode `PROMPT ... enter 3 d8 faces` flow (live.rs:899-911), the zone command refusals (zone.rs:578-594), the begin/skip/reason formats (zone.rs:196, 252; tactics.rs:979).

Round 3 minor problems declined (3), all checked against source: claude's three (partial leave is zone.rs:615-620 `continue` when not a member; force-move and teleport reach `after_change` per ADR 0025; death removal is `prune`). Gemini's two minors were fixed after the round (concentration-zone wording, the full `projected` note) as wording-only edits and were not re-sent to the seats.

## Surfaced

None.
