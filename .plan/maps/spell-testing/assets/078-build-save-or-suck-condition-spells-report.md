# 078 Build save-or-suck condition spells: decision report

Branch `t3/build-save-or-suck-condition-spells-1` (continues `t3/build-save-or-suck-condition-spells` at `5548e45`). Audit: APPROVE in round 2 of 5, two-seat auto mode (claude 8, gemini 8, gpt skipped: Copilot credits 18 <= 20).

## Decisions

1. **Which of the twelve spells to model.**
   - Options: model all twelve with new vocabulary; model only those the vocabulary expresses.
   - Choice: six modelled (Banishment, Hideous Laughter, Irresistible Dance, Blindness/Deafness, Color Spray, Sunbeam); six left out (Phantasmal Killer, Flesh to Stone, Eyebite, Divine Word, Maze, Bestow Curse). Maker: implementer, per the ticket Notes ("do not invent vocabulary"). A test pins the six absences.
   - Missing pieces (surfaced): Phantasmal Killer, repeating damage on a failed repeat save (same gap as Weird, ticket 106); Flesh to Stone, a three-save count; Eyebite, retargeting each turn with a choice of effects; Divine Word, Hit Point bands (`hp_gate` is never read by the engine); Maze, an Intelligence Study-action escape (the escape vocabulary is Strength or Dexterity only); Bestow Curse, a choice among four curses.
2. **Condition holds and repeat saves.**
   - Choice: Banishment holds Incapacitated for concentration (the demiplane removal is an agent clause); Hideous Laughter holds Prone and Incapacitated with a concentration-tied repeat save; Blindness/Deafness holds Blinded until its repeat save; Irresistible Dance holds Charmed, Speed 0 and Disadvantage on attack rolls and Dexterity saves until its Wisdom repeat save. All reuse the existing repeat-save and concentration-tied durations (tickets 053, 057, 058). Maker: implementer.
3. **Irresistible Dance repeat save cost.**
   - Options: charge the target an action for the repeat save (SRD); roll the save free at turn end.
   - Choice: free save at turn end, disclosed in the CHANGELOG. The engine cannot spend a target's action on a save. Maker: implementer. Surfaced as a later ticket.
4. **Irresistible Dance "dance in place".**
   - Choice: Speed 0 stands for "uses all its movement to dance in place". Council: claude seat raised it as minor in round 1; declined, since Speed 0 is the in-engine effect of the SRD text. Maker: implementer.
5. **Blindness/Deafness choice and duration.**
   - Choice: the engine applies Blinded (the version that changes combat rolls); Deafened is an agent clause. The SRD 1-minute duration has no engine cap (`until_save` has no round cap), so the condition lasts until a repeat save succeeds; a second agent clause and the CHANGELOG say so. Council: claude seat raised the undisclosed cap as blocking in round 1; fixed in `3e9d59f`, and the seat approved it in round 2. Maker: implementer, after the council.
6. **Area spells.**
   - Choice: Color Spray is a 15-foot cone from the caster that blinds until the end of the caster's next turn; Sunbeam is a 5-by-60-foot line from the caster with 6d8 radiant (half on a success) that blinds until the start of the caster's next turn. Sunbeam's later Lines (a new line each turn) are an agent clause. Single-target spells (Banishment, Hideous Laughter, Blindness/Deafness) carry a cap of 1 and gain one target per slot above their base. Maker: implementer.
7. **Hideous Laughter damage-triggered repeat save.**
   - Choice: the SRD repeat save with advantage after taking damage is not modelled; the turn-end repeat save is. Surfaced. Maker: implementer.
8. **Engine version and regeneration.**
   - Choice: engine 0.1.79 with CHANGELOG; baseline regenerated once for the batch at `--threads 4`. Curve moved only in `engine_version`; panel moved in `engine_version` and its effects fingerprint; spell lift is 108 spells (6 new, 26 rows: 19 measured, 7 never cast, none old moved). No fixture or party member casts the new spells, so no old cell moved. `bench baseline status --spells` reads current on the release build; `cargo test --workspace --no-fail-fast` passes. Maker: implementer.

## Audit

- Round 1: claude DISAPPROVE 7 (one blocking: Blindness/Deafness 1-minute cap undisclosed; one minor: Irresistible Dance Speed 0). The gemini seat hung and was cancelled, no verdict. The blocking problem was fixed in `3e9d59f` with an agent clause and CHANGELOG words.
- Round 2: claude APPROVE 8, no problems. Gemini (first reply) APPROVE 8, one minor.
- Minor problems declined (2):
  - Irresistible Dance Speed 0 approximates "dance in place": Speed 0 is the in-engine effect of the SRD text.
  - Irresistible Dance test does not assert level, target count or first save ability (gemini): the data-pinning test covers the other five spells and the test is already tied to the repeat-save shape; the gap restates data and a test edit would be unaudited code. Left as is.

