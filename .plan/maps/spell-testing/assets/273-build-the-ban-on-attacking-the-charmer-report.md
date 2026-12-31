# Report: Build the ban on attacking the charmer (273)

Auto mode, child of wayfinder-master. The rules themselves were decided in ticket 262.

## Build decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Do Hit Point bands count as harm? | always, or by what the band does | always | build agent |
| Unsaved modifiers other than marks | bar, or leave legal | legal; their `on_end` and `on_turn_start` are not read | build agent |
| Multiattack with options | judge all, or the picked ones | the picked ones | build agent |
| Delayed or zone attacks at a charmer | separate rule, or skip any attack at it | skip any attack; the data has none | build agent |
| Mutual-charm fight test | which duration | `until_save` | build agent |
| New harmful aura with the charmer engaged | refuse the cast; or cast it and leave the charmer out | cast it, leave the charmer out for as long as it stands (`ZoneInstance.spared`); `bench zone enter` is the way round | build agent |

The shell guard held an `effects.json` edit in the first session (user: run it) and a branch `reset --hard` in the second (user: skip it; a fast-forward merge was used).

## Council audit

Verdict: APPROVE, round 2. claude (claude-opus-5-6) 9, gemini (gemini-4-neon) 10. gpt skipped: Copilot credits 17, at or under 20. The first gemini round 2 run failed on its quota and the one retry passed.

| Problem | Raised by | Kind | Outcome |
| --- | --- | --- | --- |
| Running-zone test never fired the zone | claude, gemini | blocking | fixed |
| Skipped-attack message named the downed creature as charmer | gemini | blocking | fixed |
| Reaction windows and legendary refusal untested | claude, gemini | minor | fixed |
| Entered dice carry-over unasserted | claude, gemini | minor | asserted that skips draw none; `live/prompt.rs:162` resets the dice |
| Charm entry notes missing | claude, gemini | minor | fixed |
| A Multiattack slot aimed at two creatures is skipped whole | claude | minor | declined: a step is one use, refused whole, and a single-target attack only took the first target |
