# Restrained pricing probe: raw rows

Throwaway probe builds of engine 0.1.104, never committed. `bench batch --test-spell <id> --threads 4 --fights 400` (400 per panel member, 6 members). Win and casualty are the lift means with half the 95% interval; ctl is the control party win rate. casts are summed over all fights.

- `res.5`: a landed Restrained is worth 0.5 of threat, not 0.25. `T.5`: the same, set in `condition_factor`, so escapes and carried conditions read it too.
- `adv`: adds 0.5 x the expected attack damage our side deals the target (capped at its Hit Points), for Restrained and Blinded. `advF`: only for the caster's top-ranked opponent. In the `T` rows it covers Restrained only.

```
entangle               base       casts    16 win +0.000±0.000 casualty +0.000±0.000 ctl 0.596
entangle               res.5      casts   894 win +0.032±0.013 casualty -0.016±0.013 ctl 0.596
entangle               adv        casts  2211 win +0.073±0.020 casualty -0.046±0.021 ctl 0.596
entangle               .5+adv     casts  2329 win +0.075±0.020 casualty -0.044±0.021 ctl 0.596
entangle               advF       casts  1995 win +0.065±0.019 casualty -0.041±0.020 ctl 0.596
entangle               .5+advF    casts  2198 win +0.064±0.019 casualty -0.039±0.020 ctl 0.596
web                    base       casts   428 win +0.012±0.007 casualty -0.010±0.007 ctl 0.557
web                    res.5      casts  1048 win +0.032±0.012 casualty -0.020±0.010 ctl 0.557
web                    adv        casts  2060 win +0.048±0.019 casualty -0.053±0.019 ctl 0.557
web                    .5+adv     casts  2824 win +0.113±0.023 casualty -0.156±0.024 ctl 0.557
web                    advF       casts  1680 win +0.028±0.014 casualty -0.007±0.014 ctl 0.557
web                    .5+advF    casts  2664 win +0.088±0.021 casualty -0.106±0.021 ctl 0.557
black-tentacles        base       casts   673 win +0.017±0.007 casualty -0.025±0.008 ctl 0.625
black-tentacles        res.5      casts  1230 win +0.003±0.012 casualty -0.015±0.013 ctl 0.625
black-tentacles        adv        casts  1401 win -0.002±0.014 casualty -0.008±0.015 ctl 0.625
black-tentacles        .5+adv     casts  1484 win -0.003±0.015 casualty -0.007±0.016 ctl 0.625
black-tentacles        advF       casts  1255 win +0.003±0.012 casualty -0.016±0.013 ctl 0.625
black-tentacles        .5+advF    casts  1320 win +0.005±0.013 casualty -0.018±0.014 ctl 0.625
color-spray            base       casts    47 win -0.001±0.002 casualty -0.000±0.001 ctl 0.596
color-spray            res.5      casts    47 win -0.001±0.002 casualty -0.000±0.001 ctl 0.596
color-spray            adv        casts  3525 win -0.020±0.022 casualty +0.033±0.021 ctl 0.596
color-spray            .5+adv     casts  3525 win -0.020±0.022 casualty +0.033±0.021 ctl 0.596
color-spray            advF       casts  3162 win -0.015±0.021 casualty +0.027±0.021 ctl 0.596
color-spray            .5+advF    casts  3162 win -0.015±0.021 casualty +0.027±0.021 ctl 0.596
blindness-deafness     base       casts   372 win +0.007±0.007 casualty -0.003±0.006 ctl 0.557
blindness-deafness     res.5      casts   372 win +0.007±0.007 casualty -0.003±0.006 ctl 0.557
blindness-deafness     adv        casts  1495 win +0.012±0.013 casualty -0.010±0.012 ctl 0.557
blindness-deafness     .5+adv     casts  1495 win +0.012±0.013 casualty -0.010±0.012 ctl 0.557
blindness-deafness     advF       casts  1495 win +0.012±0.013 casualty -0.010±0.012 ctl 0.557
blindness-deafness     .5+advF    casts  1495 win +0.012±0.013 casualty -0.010±0.012 ctl 0.557
sunburst               base       casts  1498 win +0.062±0.016 casualty -0.070±0.017 ctl 0.605
sunburst               res.5      casts  1498 win +0.062±0.016 casualty -0.070±0.017 ctl 0.605
sunburst               adv        casts  2222 win +0.093±0.021 casualty -0.092±0.022 ctl 0.605
sunburst               .5+adv     casts  2222 win +0.093±0.021 casualty -0.092±0.022 ctl 0.605
sunburst               advF       casts  2152 win +0.079±0.020 casualty -0.083±0.021 ctl 0.605
sunburst               .5+advF    casts  2152 win +0.079±0.020 casualty -0.083±0.021 ctl 0.605

entangle               base       casts    16 win +0.000±0.000 casualty +0.000±0.000 ctl 0.596
entangle               T.5        casts   907 win +0.032±0.013 casualty -0.017±0.013 ctl 0.596
entangle               T.5+advF   casts  2293 win +0.061±0.019 casualty -0.040±0.020 ctl 0.596
web                    base       casts   428 win +0.012±0.007 casualty -0.010±0.007 ctl 0.557
web                    T.5        casts  1048 win +0.032±0.012 casualty -0.020±0.010 ctl 0.557
web                    T.5+advF   casts  2664 win +0.088±0.021 casualty -0.106±0.021 ctl 0.557
black-tentacles        base       casts   673 win +0.017±0.007 casualty -0.025±0.008 ctl 0.625
black-tentacles        T.5        casts  1230 win +0.004±0.012 casualty -0.017±0.013 ctl 0.625
black-tentacles        T.5+advF   casts  1320 win +0.006±0.013 casualty -0.020±0.013 ctl 0.625
```

Forced-cast sweep, Entangle, 300 fights per member: the value of a landed escapable Restrained as a share of threat, against casts and win lift.

```
entangle               x0.25      casts    11 win +0.000±0.000 casualty +0.000±0.000 ctl 0.608
entangle               x0.4       casts   557 win +0.025±0.013 casualty -0.013±0.014 ctl 0.608
entangle               x0.5       casts   662 win +0.036±0.015 casualty -0.023±0.015 ctl 0.608
entangle               x0.6       casts   816 win +0.040±0.016 casualty -0.022±0.017 ctl 0.608
entangle               x0.75      casts  1238 win +0.054±0.020 casualty -0.036±0.020 ctl 0.608
entangle               x1.0       casts  1379 win +0.063±0.021 casualty -0.041±0.022 ctl 0.608
entangle               x1.5       casts  1626 win +0.067±0.022 casualty -0.047±0.023 ctl 0.608
entangle               x2         casts  1647 win +0.068±0.022 casualty -0.047±0.023 ctl 0.608
entangle               x4         casts  1794 win +0.070±0.023 casualty -0.046±0.024 ctl 0.608

Black Tentacles, same sweep
black-tentacles        x0.25      casts   499 win +0.012±0.008 casualty -0.022±0.010 ctl 0.621
black-tentacles        x0.5       casts   900 win +0.021±0.013 casualty -0.033±0.015 ctl 0.621
black-tentacles        x0.75      casts   993 win +0.024±0.014 casualty -0.039±0.015 ctl 0.621
black-tentacles        x1.0       casts  1154 win +0.013±0.016 casualty -0.028±0.017 ctl 0.621
black-tentacles        x4         casts  1575 win -0.030±0.023 casualty +0.001±0.024 ctl 0.621
```

## Setup facts

- Headline rows: Entangle at party level 1, Web at 3, Black Tentacles at 7. Read `ctl` within one spell to see whether a rule moves the control party.
- Level 1 panel: green dragon wyrmling, swarm of venomous snakes and centaur trooper alone; four pseudodragons, four gray oozes and four giant lizards. The swarm and the gray ooze list `restrained` in `condition_immunities` (`data/fixtures`).
- The committed row has 2 casts in 600 fights (100 per member). The unchanged planner gives 16 in 2400 here, the same order: 0.3% and 0.7% of fights.

## Wider changes

`hor`: every condition counts up to two rounds, weighted by the chance it holds. 200 fights per member.

```
entangle               base       casts     8 win +0.000±0.000 casualty +0.000±0.000 ctl 0.595
entangle               hor        casts   359 win +0.041±0.018 casualty -0.034±0.018 ctl 0.595
web                    base       casts   212 win +0.012±0.010 casualty -0.005±0.010 ctl 0.549
web                    hor        casts   353 win +0.043±0.015 casualty -0.022±0.015 ctl 0.606
```

`.5all+adv`: Restrained, Blinded, Frightened and Poisoned at 0.5, plus `adv`. 100 fights per member.

```
fear                   base       casts    38 win -0.005±0.007 casualty +0.002±0.003 ctl 0.563
fear                   .5all+adv  casts   149 win -0.030±0.018 casualty +0.017±0.013 ctl 0.563
stinking-cloud         base       casts   551 win -0.022±0.042 casualty +0.012±0.042 ctl 0.563
stinking-cloud         .5all+adv  casts   551 win -0.022±0.042 casualty +0.012±0.042 ctl 0.563
```
