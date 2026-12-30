---
id: 234
title: Stop one test monster swinging a level's spell ratings
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T10:31:45Z
assets: [../assets/234-stop-one-test-monster-swinging-a-levels-spell-ratings-report.md]
---

## Question

Each panel has three monsters per shape, so one monster can move a level's lift by 0.1 or more (giant apes at party level 11 after 223). Are three enough, and if not, what changes: more monsters, a cap on one monster's pull, or something else?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [223 Regenerate the baselines for the concentration estimate](223-regenerate-the-baselines-for-the-concentration-estimate.md) (report: ../assets/223-regenerate-the-baselines-for-the-concentration-estimate-report.md).

## Answer

Three are not enough. Each shape grows to six where enough monsters qualify, and a member keeps its place while it still qualifies. No cap on one monster's pull. All choices were made in auto mode, at the instruction that came back in the answers to the first round. Measurements: [234 report](../assets/234-stop-one-test-monster-swinging-a-levels-spell-ratings-report.md).

1. **Size** (decided in auto mode): up to six members per shape, 100 fights each. Over 98 measured rows the largest pull of one monster on a win lift falls from 0.077 at three to 0.042 at six. That last figure is at level 13, where only three singles qualify at any size. At levels 1 to 11, where both shapes fill, it falls from 0.077 to 0.037 at six and 0.027 at eight. A full spell table goes from about 261,000 to 489,000 fights. The existing rules stay: 40 to 80% control wins, a spellcaster among the singles where one qualifies, and group CR below every single's.
2. **Keeping members** (decided in auto mode): a regen keeps each member whose current cell is still in the band, and fills only the vacancies, nearest 60% first. In 223, 12 of the 22 members swapped out still qualified.
   - Singles are settled first, the caster rule included. Then a kept group member must still pass the CR rule.
   - When no single casts, the best-placed caster replaces the new member farthest from 60%, or the farthest kept one if none is new.
   - Selecting again from unchanged cells returns the same panel.
   - `bench baseline panel --repick` ignores the old members and reuses current cells without fighting them again. The first six-member panel uses it.
   - The committed panel becomes an input to selection, so it now depends on its history.
3. **Weights** (decided in auto mode): win lift and casualty change are the mean of the single-shape mean and the group-shape mean. The control win rate is weighted the same way, so lift is still the spell's rate minus the control's. The interval's standard error is `sqrt(se_single^2 + se_group^2) / 2`, each from that shape's pooled fights. With one shape empty, the other stands alone. Without this, level 15 (two singles, six groups) would be three quarters group.
4. **Short shapes** (decided in auto mode): levels 13, 15 and 17 have only 3, 2 and 5 qualifying singles now. They stay short, and the report prints the member count of any shape under six.
5. **Pull** (decided in auto mode): a plain mean inside each shape, no cap, trim or median. None was clearly more accurate, and each can hide a real matchup.
6. **Report** (decided in auto mode): the interval stays and is described as covering dice only, not the choice of monsters. When leaving one member out moves a row's win lift by more than 0.05, the row stores the member with the largest pull and the lift without it, and the report prints it for the tested spell and for each named neighbour: `leans on giant-ape group: +0.01 without it`. The leave-one-out uses the weights in point 3. Leaving out a shape's only member leaves the other shape alone. A "reads like level N" line also says that it usually compares different panels.

Excluded: eight per shape (28% more fights to take 0.01 off the largest pull and 0.003 off the typical choice error), widening the 40 to 80% band or adding a two-copies shape for the short levels, and widening the interval by the spread between monsters. Same-level spells fight the same monsters, so part of that spread cancels between them, and a wider interval would read far more spells as level with each other.

For the build: the weights change stored lifts without moving a fingerprinted input. That is safe only because every level's member list changes too. Before the regen, `bench baseline status --spells` must name every lift row that stores a control win rate stale, the `never_cast` ones included. The regen runs only stale rows, without `--full`. The build amends ADR 0020 (size, kept members, weights, report line) and the Spell panel, Spell lift and Lift row entries in `CONTEXT.md`.

The question's "0.1 or more" was not reproduced for one monster: leaving one out moves a row by 0.077 at most. The shifts of about 0.1 in 223 came from several members changing in the same regen, which point 2 addresses.

The giant ape result comes from tactics, not dice. With Fireball in the level 6 slot, the caster opened with Hypnotic Pattern in 5 of 40 replayed fights, against 29 of 40 with a level 6 spell it rarely casts. That needs its own research ticket.
