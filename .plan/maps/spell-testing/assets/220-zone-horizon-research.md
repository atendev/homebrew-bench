# 220: what a longer zone horizon does, and why Storm of Vengeance loses fights

Measured on 2026-12-25 at `0357df54` (engine 0.1.114, policy v21) with the `fast` build of the real `bench batch --test-spell`. All overrides and prints were temporary and are reverted. `RULES_EPOCH` was raised in the scratch build so every control fight ran live under the same policy as its spell fight. Without that the tool serves stored control rows from the committed table and a policy change is compared with an old control.

## Answer

1. The horizon is not why Storm of Vengeance loses fights. The planner casts it believing concentration is certain to hold (`keep 1.00` in all 138 traced picks), and it almost never does. Of 137 casts, 18 reached caster turn 2 and 4 reached turn 3, where the lightning is.
2. The planner's concentration estimate has a bug. It counts zero for every monster breath weapon.
3. With that bug fixed and the horizon at 3, Storm of Vengeance is still not worth casting: 66 casts, win lift -1.6% (-3.5 to +0.3).
4. For the other damaging zones a horizon of 3 is close to neutral: mean win lift over 27 rows goes from +1.74% to +2.04%.

The trace prints each time the planner picks the spell, and it printed one more pick than the report and the fight logs count as casts (138 and 137, and 67 and 66 with breath counted). None was countered. The extra pick was not traced. The cast counts here are the report's.

## The estimate bug

`concentration_keep` (`bench-core/src/tactics/threat.rs`) counts, for an opponent that does not rank the caster first, "only saves inside areas" (ADR 0012). It finds them with `Rolls::AreaSaves`, which looks for an `area` effect. Imported breath weapons have no `area` effect: the action holds a bare `saving_throw` and the shape is only in the prose. No fixture action carries an `area` effect, and 63 fixture actions are a top-level damaging save whose text names an area. The attack planner already handles these through `prose_area` (`tactics/read.rs`, used in `tactics/plan.rs`). `concentration_keep` does not.

Trace, `--row 17 --member young-green-dragon:group --fight 1601`, round 1: all four dragons have `poison-breath` ready, all rank the healer first, and each counts 0 damage on the caster. Keep reads 1.00. All four then breathe on the caster and the third breath breaks concentration.

`events_from` in `tactics/hold.rs` uses the same `Rolls::AreaSaves` read, so it should have the same blind spot. That was read in the code and not traced.

## What ended the 137 casts (horizon 3, no fix)

| Panel member | Casts | The decision that broke concentration |
|---|---|---|
| young-green-dragon group | 96 | 86 poison breath, 10 multiattack on the caster |
| stone-golem group | 41 | 38 multiattack on the caster, 3 never lost |

The golem case is a second, separate limit. Keep asks who each foe ranks first at the moment of the cast. That is the healer (threat 70.0). In the one fight read closely (fight 1604) the golems switched to the caster (threat 50.7) before the caster's next turn. In 10 of the 38 the healer had gone down first. The likely general cause is that the healer's threat drops once its large slot is spent, but only that fight was read.

## Storm of Vengeance, level 17 row, 500 paired fights

| Keep estimate | Horizon | Casts | Win lift | Casualty change | Control win rate |
|---|---|---|---|---|---|
| shipped | 2 | 0 | never cast | | 60.2% |
| shipped | 3 or 10 | 137 | -5.6% (-8.5 to -2.7) | +4.8% (+1.8 to +7.8) | 60.2% |
| breath counted | 2 | 0 | never cast | | 61.4% |
| breath counted | 3 or 10 | 66 | -1.6% (-3.5 to +0.3) | +2.0% (-0.2 to +4.2) | 61.4% |

Limiting the longer horizon to Storm of Vengeance's own plan gives the same -5.6% and 137 casts, so no other zone plan plays a part. With breath counted, the green dragon loss falls from -22% to -2%, and the stone golem loss stays at -6%.

What the cast displaces: Sunburst was the next best plan in 89 of the 138 picks, Chain Lightning in 40 and Haste in 5. So the main thing given up is an immediate area hit, not Haste.

## Other zone spells, win lift in % (casts)

Every row of six spells, at the shipped estimate and with breath counted. A single row's 95% interval is about 1 to 5 points either way, so no single change here is a finding. Not measured: Grease, Stinking Cloud, Conjure Woodland Beings, the walls, a longer horizon for buffs, and the effect on monster rows.

| Spell, cast level | Horizon 2 | Horizon 3 | Breath counted, 2 | Breath counted, 3 |
|---|---|---|---|---|
| cloudkill 5 | -0.2 (35) | -0.2 (55) | -0.2 (35) | -0.2 (55) |
| cloudkill 6 | +0.0 (216) | -0.3 (332) | -0.3 (200) | +0.0 (325) |
| cloudkill 7 | +1.0 (215) | +1.8 (355) | +3.0 (225) | +3.7 (338) |
| cloudkill 8 | +0.8 (185) | +2.7 (257) | -0.2 (181) | +1.7 (253) |
| cloudkill 9 | +4.4 (198) | +4.4 (198) | +4.8 (198) | +4.8 (198) |
| insect-plague 5 | +1.3 (139) | +1.7 (159) | +1.3 (139) | +1.7 (159) |
| insect-plague 6 | +2.5 (274) | +3.8 (345) | +2.2 (257) | +3.2 (340) |
| insect-plague 7 | -2.2 (335) | +0.0 (462) | -0.2 (326) | +1.5 (448) |
| insect-plague 8 | +0.2 (367) | +3.5 (527) | -1.8 (365) | +1.8 (525) |
| insect-plague 9 | +8.2 (359) | +8.4 (402) | +7.0 (337) | +7.2 (380) |
| moonbeam 2 | +11.2 (655) | +11.2 (655) | +11.2 (655) | +11.2 (655) |
| moonbeam 3 | +8.2 (884) | +8.2 (884) | +8.2 (884) | +8.2 (884) |
| moonbeam 4 | +3.0 (181) | +3.0 (181) | +3.0 (181) | +3.0 (181) |
| moonbeam 5 | +2.5 (226) | +2.0 (304) | +2.5 (226) | +2.0 (304) |
| moonbeam 6 | +3.8 (406) | +2.7 (463) | +3.7 (409) | +2.2 (462) |
| moonbeam 7 | +1.2 (427) | +1.0 (495) | +2.7 (410) | +3.2 (491) |
| moonbeam 8 | +0.5 (479) | +2.8 (542) | +0.5 (479) | +2.8 (542) |
| moonbeam 9 | +3.4 (363) | +3.4 (363) | +6.2 (338) | +6.2 (338) |
| black-tentacles 4 | +4.7 (349) | +4.7 (349) | +4.7 (349) | +4.7 (349) |
| spirit-guardians 3 | -1.3 (633) | -1.7 (703) | -1.3 (633) | -1.7 (703) |
| spirit-guardians 4 | +1.2 (83) | +1.2 (83) | +1.2 (83) | +1.2 (83) |
| spirit-guardians 5 | +1.0 (79) | +1.0 (79) | +1.0 (79) | +1.0 (79) |
| spirit-guardians 6 | -2.3 (106) | -1.2 (209) | -2.3 (106) | -1.5 (175) |
| spirit-guardians 7 | -2.2 (160) | -4.3 (253) | -0.5 (121) | -2.5 (202) |
| spirit-guardians 8 | -4.0 (127) | -5.0 (193) | -4.0 (127) | -4.5 (188) |
| spirit-guardians 9 | -3.6 (143) | -3.0 (223) | -0.8 (87) | +0.0 (149) |
| incendiary-cloud 8 | +3.7 (296) | +3.5 (298) | +3.0 (294) | +2.8 (296) |
| Mean of 27 rows | +1.74 | +2.04 | +2.01 | +2.35 |

At the shipped estimate, horizon 3 raises 10 rows, lowers 8 and leaves 9 the same.

Counting breath also moves the party's own control win rate: 56.8% to 59.7% at party level 11, 60.2% to 61.4% at level 17, 63.7% to 64.0% at 13 and 62.2% to 62.0% at 15. Levels 3, 5, 7 and 9 do not move.
