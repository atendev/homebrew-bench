# Decision report: Should Charmed stop its bearer from attacking the charmer?

Ticket: [262](../tickets/262-should-charmed-stop-its-bearer-attacking-the-charmer.md). Auto mode. The main thread wrote the questions and recommendations; an opus grilling subagent decided them in two rounds. Nothing was marked "needs the user".

## Round one

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 1 | Follow the rule? | both modes; batch only; live only; a note | Both modes | accepted; subagent: check all targets before any roll, show it in the digest |
| 2 | What is barred? | harmful effects; attacks and damage only; everything | Harmful effects | accepted; subagent: follow casts and Multiattack steps, judge the picked option, add unsaved conditions and marks |
| 3 | Areas and zones | charmer left out; areas exempt; no area near the charmer | Charmer left out | accepted; subagent named the bias |
| 4 | Effects already running | run on; suppressed | Run on | accepted; subagent found that a plain filter would drop the charmer from a running zone |
| 5 | Reactions and legendary actions | barred; own turn only | Barred | accepted; subagent kept Shield legal |
| 6 | No recorded source | bars nothing; bars everyone | Bars nothing, with a log line | accepted |
| 7 | Downed or unseen charmer; its allies | ban holds, allies not protected | As recommended | accepted |
| 8 | Only charmers left | stay put; Dodge | Stay put | accepted; subagent added the fight-end tests |
| 9 | Multiattack retarget | skip charmers; hit the charmer | Skip | accepted; subagent found it would keep hitting the downed target |
| 10 | Confusion's random attack | leave charmers out; draw wins | Leave out | accepted; subagent added `owes_attack` |
| 11 | The entry errors | same build; new ending first; own ticket | Same build | accepted |
| 12 | The planner's 0.5 | own ticket; decide now | Own ticket | accepted; subagent added threat averaging and wake cost |
| 13 | Epochs | narrow feature; every Charmed; `RULES_EPOCH` | Narrow feature | accepted; subagent defined "paired" strictly |
| 14 | Build order | after 260 and before 261; after 261; before 260 | After 260, before 261 | accepted; subagent: 259 later too if possible |
| 15 | Ordering a dominated creature at its caster | barred; allowed | Barred | accepted |
| 16 | Monsters' Charmed effects | own ticket; this build; leave | Own ticket | accepted |
| 17 | Records | amend ADR 0017; new ADR | Amend | accepted |

The subagent also raised a charm landing partway through a Multiattack, several charmers, whom to approach, and vintage-gating every part. All are in the answer.

## Round two

| # | Question | Options | Choice | Who |
|---|---|---|---|---|
| 18 | A summon ordered at the charmer | legal; barred | Legal | accepted |
| 19 | Charmed partway through a Multiattack | skip with a log event; refuse in live | Skip | accepted; subagent withdrew its own refusal in live, which would undo earlier attacks |
| 20 | A use that mixes harm and help | refused whole; split by effect | Refused whole | accepted; subagent: only if the harm can reach the charmer |
| 21 | An area that can't avoid the charmer in live | the agent judges; always allowed | The agent judges | accepted |

## Audit

Round 1: approved by both seated reviewers, no blocking problem. Claude (claude-opus-5-6) 8, Gemini (gemini-4-neon) 8. GPT was skipped: 17 Copilot credits left. All five minor problems were fixed and none declined: the planner's price is now called a likely cause; the probe's limit is stated below; the `charmed` feature counts a grapple's `also` list; the barred list gained `break_concentration`, forced moves and Dodges, and delayed effects; the regen reason for landing before 261 is corrected.

## Probe

`262-probe.patch` was applied to engine 0.1.140, built with the `fast` profile, and reverted. It filters the planner's targets, the retarget and Opportunity Attacks only. With only the charmer left, its retarget still falls back to the downed creature, so the ban's lift is slightly understated and its casualty change slightly overstated. 200 fights per panel member. "Level" is the copy's own spell level; the copies have no creature type limit.

| Level | Ban | Ends on damage | Party level | Win lift | Single | Group | Casualties | Casts |
|---|---|---|---|---|---|---|---|---|
| 1 | no | no | 1 | -3.9 [-5.4, -2.4] | -7.7 [-10.6, -4.7] | -0.2 [-0.6, +0.2] | +3.5 [+2.1, +4.8] | 1460 |
| 1 | no | no | 3 | -3.1 [-4.8, -1.5] | -3.6 [-6.4, -0.7] | -2.7 [-4.3, -1.1] | +3.1 [+1.5, +4.7] | 2136 |
| 1 | no | no | 5 | -9.8 [-11.8, -7.9] | -10.3 [-13.2, -7.5] | -9.3 [-12.0, -6.7] | +8.9 [+7.0, +10.9] | 2313 |
| 1 | no | no | 7 | -2.9 [-4.0, -1.8] | -4.4 [-6.5, -2.3] | -1.3 [-2.0, -0.6] | +2.5 [+1.3, +3.7] | 562 |
| 1 | no | no | 9 | -2.9 [-3.8, -2.1] | -1.6 [-2.6, -0.6] | -4.2 [-5.6, -2.9] | +2.8 [+1.9, +3.7] | 409 |
| 1 | no | no | 11 | -2.2 [-3.1, -1.4] | -2.7 [-3.9, -1.4] | -1.8 [-2.9, -0.8] | +1.9 [+1.0, +2.8] | 512 |
| 1 | no | no | 13 | -1.7 [-2.7, -0.6] | -0.8 [-2.5, +0.8] | -2.5 [-3.8, -1.2] | +1.8 [+0.6, +2.9] | 492 |
| 1 | no | no | 15 | -1.1 [-1.9, -0.2] | -0.8 [-2.2, +0.7] | -1.4 [-2.2, -0.6] | +0.6 [-0.2, +1.5] | 194 |
| 1 | no | no | 17 | -0.2 [-0.3, -0.0] | +0.0 [+0.0, +0.0] | -0.3 [-0.7, -0.0] | +0.3 [-0.1, +0.6] | 34 |
| 1 | yes | no | 1 | +12.9 [+11.3, +14.5] | +25.0 [+21.9, +28.1] | +0.8 [+0.1, +1.4] | +2.2 [+0.8, +3.6] | 1460 |
| 1 | yes | no | 3 | +11.1 [+9.4, +12.8] | +18.5 [+15.6, +21.4] | +3.7 [+2.0, +5.4] | +1.0 [-0.7, +2.6] | 2132 |
| 1 | yes | no | 5 | +4.4 [+2.4, +6.3] | +9.2 [+6.5, +12.0] | -0.5 [-3.3, +2.3] | +5.6 [+3.6, +7.6] | 2358 |
| 1 | yes | no | 7 | +0.4 [-0.7, +1.4] | +1.4 [-0.6, +3.4] | -0.7 [-1.3, -0.1] | +2.2 [+1.1, +3.5] | 562 |
| 1 | yes | no | 9 | +1.7 [+0.9, +2.5] | +1.9 [+1.0, +2.9] | +1.4 [+0.2, +2.6] | +0.8 [-0.2, +1.7] | 409 |
| 1 | yes | no | 11 | +2.2 [+1.2, +3.1] | +3.2 [+1.6, +4.7] | +1.2 [+0.1, +2.3] | +0.6 [-0.3, +1.5] | 512 |
| 1 | yes | no | 13 | +2.3 [+1.3, +3.3] | +0.8 [-0.6, +2.3] | +3.8 [+2.3, +5.2] | +0.0 [-1.1, +1.1] | 492 |
| 1 | yes | no | 15 | +0.5 [-0.3, +1.2] | +0.0 [-1.4, +1.4] | +0.9 [+0.1, +1.7] | -0.1 [-0.9, +0.7] | 194 |
| 1 | yes | no | 17 | -0.1 [-0.2, +0.0] | +0.0 [+0.0, +0.0] | -0.2 [-0.4, +0.1] | +0.1 [-0.2, +0.3] | 34 |
| 1 | no | yes | 1 | -2.8 [-4.0, -1.6] | -5.5 [-7.9, -3.1] | -0.2 [-0.6, +0.2] | +1.9 [+0.8, +2.9] | 1199 |
| 1 | no | yes | 3 | -4.6 [-5.9, -3.3] | -5.2 [-7.3, -3.2] | -3.9 [-5.6, -2.2] | +3.0 [+1.7, +4.2] | 1715 |
| 1 | no | yes | 5 | -6.2 [-7.7, -4.8] | -2.8 [-4.0, -1.6] | -9.8 [-12.4, -7.0] | +4.6 [+3.1, +6.0] | 1477 |
| 1 | no | yes | 7 | -1.0 [-1.5, -0.5] | -0.8 [-1.5, -0.0] | -1.2 [-2.0, -0.5] | +0.8 [+0.2, +1.3] | 192 |
| 1 | no | yes | 9 | -2.1 [-2.8, -1.5] | +0.0 [+0.0, +0.0] | -4.2 [-5.6, -2.9] | +2.0 [+1.3, +2.7] | 258 |
| 1 | no | yes | 11 | -1.0 [-1.7, -0.4] | -0.3 [-0.9, +0.3] | -1.8 [-2.8, -0.7] | +1.3 [+0.6, +2.0] | 309 |
| 1 | no | yes | 13 | -1.1 [-1.8, -0.5] | +0.0 [+0.0, +0.0] | -2.2 [-3.5, -1.0] | +1.7 [+1.0, +2.4] | 348 |
| 1 | no | yes | 15 | -0.6 [-1.0, -0.2] | +0.0 [+0.0, +0.0] | -1.2 [-2.0, -0.5] | +0.6 [+0.1, +1.2] | 135 |
| 1 | no | yes | 17 | -0.2 [-0.3, -0.0] | +0.0 [+0.0, +0.0] | -0.3 [-0.7, -0.0] | +0.2 [-0.0, +0.5] | 31 |
| 1 | yes | yes | 1 | -2.4 [-3.6, -1.2] | -5.0 [-7.4, -2.6] | +0.2 [-0.4, +0.7] | +1.5 [+0.4, +2.6] | 1206 |
| 1 | yes | yes | 3 | -4.0 [-5.3, -2.7] | -4.8 [-6.9, -2.8] | -3.2 [-4.8, -1.5] | +2.3 [+1.0, +3.5] | 1714 |
| 1 | yes | yes | 5 | -6.0 [-7.4, -4.5] | -2.3 [-3.5, -1.1] | -9.6 [-12.3, -6.9] | +5.4 [+3.9, +6.9] | 1430 |
| 1 | yes | yes | 7 | -0.8 [-1.4, -0.3] | -0.5 [-1.2, +0.2] | -1.2 [-1.9, -0.4] | +0.8 [+0.3, +1.4] | 192 |
| 1 | yes | yes | 9 | -1.7 [-2.4, -1.0] | +0.0 [+0.0, +0.0] | -3.3 [-4.7, -1.9] | +1.8 [+1.0, +2.5] | 258 |
| 1 | yes | yes | 11 | -0.4 [-1.0, +0.2] | -0.3 [-0.9, +0.3] | -0.5 [-1.5, +0.5] | +0.7 [+0.0, +1.4] | 309 |
| 1 | yes | yes | 13 | -0.6 [-1.2, +0.0] | +0.0 [+0.0, +0.0] | -1.2 [-2.5, +0.0] | +0.7 [-0.0, +1.4] | 348 |
| 1 | yes | yes | 15 | -0.2 [-0.5, +0.1] | +0.0 [+0.0, +0.0] | -0.4 [-1.1, +0.3] | +0.2 [-0.3, +0.7] | 135 |
| 1 | yes | yes | 17 | -0.2 [-0.3, -0.0] | +0.0 [+0.0, +0.0] | -0.3 [-0.7, -0.0] | +0.2 [-0.1, +0.4] | 31 |
| 4 | no | no | 7 | -2.2 [-3.3, -1.2] | -4.4 [-6.5, -2.3] | -0.1 [-0.2, +0.1] | +2.0 [+0.9, +3.2] | 465 |
| 4 | no | no | 9 | -0.9 [-1.4, -0.4] | -1.6 [-2.6, -0.6] | -0.2 [-0.4, +0.1] | +0.9 [+0.4, +1.5] | 163 |
| 4 | no | no | 11 | -2.1 [-2.9, -1.3] | -2.7 [-3.9, -1.4] | -1.5 [-2.5, -0.5] | +1.7 [+0.9, +2.6] | 482 |
| 4 | no | no | 13 | -1.7 [-2.7, -0.6] | -0.8 [-2.5, +0.8] | -2.5 [-3.8, -1.2] | +1.8 [+0.6, +2.9] | 492 |
| 4 | no | no | 15 | -1.1 [-1.9, -0.2] | -0.8 [-2.2, +0.7] | -1.4 [-2.2, -0.6] | +0.6 [-0.2, +1.5] | 194 |
| 4 | no | no | 17 | -0.2 [-0.3, -0.0] | +0.0 [+0.0, +0.0] | -0.3 [-0.7, -0.0] | +0.3 [-0.1, +0.6] | 34 |
| 4 | yes | no | 7 | +0.7 [-0.4, +1.7] | +1.4 [-0.6, +3.4] | -0.1 [-0.2, +0.1] | +1.8 [+0.7, +2.9] | 465 |
| 4 | yes | no | 9 | +1.0 [+0.5, +1.5] | +1.9 [+1.0, +2.9] | +0.0 [-0.2, +0.2] | +0.2 [-0.4, +0.7] | 163 |
| 4 | yes | no | 11 | +2.1 [+1.2, +3.0] | +3.2 [+1.6, +4.7] | +1.1 [+0.1, +2.0] | +0.2 [-0.6, +1.1] | 482 |
| 4 | yes | no | 13 | +2.3 [+1.3, +3.3] | +0.8 [-0.6, +2.3] | +3.8 [+2.3, +5.2] | +0.0 [-1.1, +1.1] | 492 |
| 4 | yes | no | 15 | +0.5 [-0.3, +1.2] | +0.0 [-1.4, +1.4] | +0.9 [+0.1, +1.7] | -0.1 [-0.9, +0.7] | 194 |
| 4 | yes | no | 17 | -0.1 [-0.2, +0.0] | +0.0 [+0.0, +0.0] | -0.2 [-0.4, +0.1] | +0.1 [-0.2, +0.3] | 34 |
| 4 | no | yes | 7 | -0.4 [-0.8, -0.1] | -0.8 [-1.5, -0.0] | -0.1 [-0.2, +0.1] | +0.3 [-0.0, +0.7] | 93 |
| 4 | no | yes | 9 | -0.1 [-0.2, +0.0] | +0.0 [+0.0, +0.0] | -0.2 [-0.4, +0.1] | +0.1 [-0.0, +0.2] | 7 |
| 4 | no | yes | 11 | -0.9 [-1.5, -0.3] | -0.3 [-0.9, +0.3] | -1.4 [-2.4, -0.4] | +0.9 [+0.3, +1.6] | 279 |
| 4 | no | yes | 13 | -1.1 [-1.8, -0.5] | +0.0 [+0.0, +0.0] | -2.2 [-3.5, -1.0] | +1.7 [+1.0, +2.4] | 348 |
| 4 | no | yes | 15 | -0.6 [-1.0, -0.2] | +0.0 [+0.0, +0.0] | -1.2 [-2.0, -0.5] | +0.6 [+0.1, +1.2] | 135 |
| 4 | no | yes | 17 | -0.2 [-0.3, -0.0] | +0.0 [+0.0, +0.0] | -0.3 [-0.7, -0.0] | +0.2 [-0.0, +0.5] | 31 |
| 4 | yes | yes | 7 | -0.2 [-0.6, +0.1] | -0.5 [-1.2, +0.2] | +0.0 [+0.0, +0.0] | +0.2 [-0.1, +0.6] | 93 |
| 4 | yes | yes | 9 | -0.0 [-0.1, +0.0] | +0.0 [+0.0, +0.0] | -0.1 [-0.2, +0.1] | +0.0 [-0.0, +0.1] | 7 |
| 4 | yes | yes | 11 | -0.2 [-0.8, +0.3] | -0.3 [-0.9, +0.3] | -0.2 [-1.1, +0.7] | +0.5 [-0.2, +1.1] | 279 |
| 4 | yes | yes | 13 | -0.6 [-1.2, +0.0] | +0.0 [+0.0, +0.0] | -1.2 [-2.5, +0.0] | +0.7 [-0.0, +1.4] | 348 |
| 4 | yes | yes | 15 | -0.2 [-0.5, +0.1] | +0.0 [+0.0, +0.0] | -0.4 [-1.1, +0.3] | +0.2 [-0.3, +0.7] | 135 |
| 4 | yes | yes | 17 | -0.2 [-0.3, -0.0] | +0.0 [+0.0, +0.0] | -0.3 [-0.7, -0.0] | +0.2 [-0.1, +0.4] | 31 |
