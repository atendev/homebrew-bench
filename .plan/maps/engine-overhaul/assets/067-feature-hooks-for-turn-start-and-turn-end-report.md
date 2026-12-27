# 067 Feature hooks for turn start and turn end: decision report

## How the order was read off
I read `finish_turn` and `start_next_turn` top to bottom at HEAD (`engine/turn.rs`) and listed every call that touches a feature (summon link reset, repeat grant arm, zone fire/tick/new_turn, delayed end/pass_slots/skipped, repeat saves) together with the generic calls between them (`end_of_turn`, `decrement_durations`, `drop_unheld_modifiers`, `fire_ended`, `expire_long_durations`, `tick_source_rounds`, `end_source_turn`, `start_of_turn`, recharge, death saves). Each feature call became one named `TurnPoint` placed at exactly the line it came from, so the generic functions keep their sequence and the hooks run in place. The fixed lists are `ON_TURN_END = [summoned, zone, repeat_save, delayed]` and `ON_TURN_START = [zone, repeat_save, delayed]`. Where two features sit at one place in the old code, they have separate points in the old order (start: repeat saves at `StartBegin`, zone fire at `StartFire`), so list order never decides anything. No feature RNG runs inside a point shared by two hooks.

## Decisions
1. **Hook shape.** Options: one fn pointer per call site (many struct fields), or one hook fn per feature per phase that matches on a `TurnPoint`. Chose the second (main thread): the ticket asks for `on_turn_start` / `on_turn_end` in each module and one list.
2. **Summon has no `on_turn_start`.** It has nothing to do at turn start; an empty stub adds no value (main thread). Gemini raised it as minor (declined).
3. **Two lists, not one.** End and start run in different generic functions with different contexts; each list is fixed and in the order the code ran (main thread).
4. **`TurnCtx`** carries subject, passed slots, new_round, `fired` and `ended` so hooks hand back what the generic code used (`ended` for `fire_ended`, `fired` for the felled-creature check).
5. **`fire_ended` at turn start** is now called with an empty vec when `end_of_turn_repeat_saves` is on; `fire_ended` is a no-op on an empty vec, so behavior is unchanged.
6. **Not run: formal `deslop` skill.** The diff is about 150 lines of additions and the code was written to the style baseline; I checked it by reading instead.

## Proof
- Fast binary built before and after; `baseline panel`, `baseline generate`, `baseline generate --spells` with `--fights 1 --threads 4` to scratch: panel, curve and spells json byte-identical (`cmp`).
- `baseline verify --sample 20`: 60 rows verified, 26,890 fights, 0 moved.
- `cargo test -p bench-core` 1142 pass; `cargo test -p bench` all pass. `scripts/slow-tests.sh`: no test over 10 s.
- grep for summon, zone, repeat and delayed inside `finish_turn` and `start_next_turn` finds nothing (only the hook lists above them).
- No `RULES_EPOCH` bump, no regen, no baseline file touched.

## Audit
Council auto, two seats (gpt out of quota). Round 1: claude 9 APPROVE (no problems), gemini 8 APPROVE.
Declined minor problems (one seat each):
- Summon lacks `on_turn_start` and there are two lists: see decisions 2 and 3.
- `ctx.ended = ...` / `ctx.fired = ...` overwrite instead of extend/or: each point has exactly one hook that writes them, so there is no earlier output to lose.
- Only `bench-core` tests reported: `cargo test -p bench` also run, passes.

## Files
`bench-core/src/engine/{turn,zone,delayed,repeat_save,summoned}.rs`. No file owned by 066 or 098 touched.
