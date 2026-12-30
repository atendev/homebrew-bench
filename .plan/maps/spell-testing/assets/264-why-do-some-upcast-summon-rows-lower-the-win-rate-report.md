# 264 report: why upcast summon rows lower the win rate against groups

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Who does the research? | A further subagent; this thread | This thread: its brief made it the research sub-agent | master's brief |
| How to prove the cause? | Read the code only; run a probe | A probe that moves the guard, plus paired fight replays | agent (auto mode) |
| Commit the fix? | Fix here; a build ticket | A build ticket: it changes fight outcomes and needs a regen | agent (auto mode) |
| Guard or price in the fix? | Same ban as other concentration casts; a price on the lost hold | Recommend the ban: it matches every other cast | agent (auto mode) |

## Audit

Council: APPROVE, round 1. Claude (`claude-opus-5-6`) 8, two minor problems, both fixed: the findings now name the ADR 0035 vintage step, and give the commands to rerun the fight pair. None declined. Skipped for quota: Gemini (5-hour window 7% left) and GPT (17 Copilot credits left).

## Not run

No code changed, so no full test run. With the probe patch, the 329 `tactics` lib tests passed.

The `research` and `diagnosing-bugs` skills the ticket names were not loaded; this thread did the research itself.
