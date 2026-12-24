# Condition horizon probe: raw rows

Throwaway probe builds of engine 0.1.107, never committed. `bench batch --test-spell <id> --threads 4`, 500 fights per panel member (6 members) unless a table says otherwise. Win and casualty (`cas`) are the lift means with half the 95% interval; `ctl` is the control party, which plays under the same rule. `spell win` is `ctl win` plus the lift.

- `add`: a condition whose duration spans two rounds counts up to two, cut to the rounds the fight has left. Round 1 counts as today. Round 2 is weighted by concentration keep, the chance the repeat save fails, and the damage hold chance squared. `mir`: the same, with round 1 also weighted by keep and round 2 by keep squared, as a modifier is.
- `cap`: rounds also cut to the target's `rounds_to_drop`. `+A`: Restrained's Advantage term counts over the same rounds.
- `bl.5`: Blinded at 0.5. `bladv`: Blinded gets Restrained's Advantage term. `hor` in that table is `addcap+A`.
- `atk`: Restrained, Blinded, Poisoned and Frightened take their factor from the attack-roll share of the target's likely action only.
- `R`: `add` for control, Advantage over two rounds cut to the target's `rounds_to_drop`, zone firings one round each. `Rmir`: `R` with `mir`. **`R+atk+bl` is the chosen rule.**

The horizon and Blinded tables have no guard against counting a zone firing over two rounds. Black Tentacles is a zone, so read its rows only in the last table, which has the guard.

## Horizon variants

```
color-spray          base         L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          add          L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          addcap       L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          mir          L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          mircap       L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          addcap+A     L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          mircap+A     L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589

web                  base         L3  casts  3359 win +0.078±0.019 cas -0.097±0.019 | ctl win 0.550 cas 0.622 | spell win 0.628
web                  add          L3  casts  3429 win +0.041±0.020 cas -0.062±0.020 | ctl win 0.600 cas 0.561 | spell win 0.641
web                  addcap       L3  casts  3445 win +0.070±0.019 cas -0.092±0.019 | ctl win 0.557 cas 0.616 | spell win 0.627
web                  mir          L3  casts  3034 win +0.027±0.019 cas -0.049±0.019 | ctl win 0.603 cas 0.557 | spell win 0.630
web                  mircap       L3  casts  3043 win +0.058±0.018 cas -0.081±0.018 | ctl win 0.560 cas 0.613 | spell win 0.617
web                  addcap+A     L3  casts  3476 win +0.094±0.019 cas -0.123±0.019 | ctl win 0.557 cas 0.616 | spell win 0.651
web                  mircap+A     L3  casts  3044 win +0.078±0.018 cas -0.109±0.019 | ctl win 0.560 cas 0.613 | spell win 0.637

hold-person          base         L3  casts   505 win +0.013±0.008 cas -0.014±0.007 | ctl win 0.550 cas 0.622 | spell win 0.563
hold-person          add          L3  casts   690 win +0.016±0.009 cas -0.021±0.008 | ctl win 0.600 cas 0.561 | spell win 0.616
hold-person          addcap       L3  casts   690 win +0.016±0.009 cas -0.021±0.008 | ctl win 0.557 cas 0.616 | spell win 0.573
hold-person          mir          L3  casts   535 win +0.011±0.008 cas -0.016±0.008 | ctl win 0.603 cas 0.557 | spell win 0.614
hold-person          mircap       L3  casts   535 win +0.011±0.008 cas -0.016±0.008 | ctl win 0.560 cas 0.613 | spell win 0.571
hold-person          addcap+A     L3  casts   690 win +0.016±0.009 cas -0.021±0.008 | ctl win 0.557 cas 0.616 | spell win 0.573
hold-person          mircap+A     L3  casts   535 win +0.011±0.008 cas -0.016±0.008 | ctl win 0.560 cas 0.613 | spell win 0.571

fear                 base         L5  casts   128 win -0.004±0.003 cas +0.003±0.003 | ctl win 0.558 cas 0.551 | spell win 0.554
fear                 add          L5  casts   270 win -0.003±0.005 cas +0.004±0.004 | ctl win 0.574 cas 0.525 | spell win 0.571
fear                 addcap       L5  casts   265 win -0.003±0.005 cas +0.004±0.004 | ctl win 0.565 cas 0.545 | spell win 0.562
fear                 mir          L5  casts   177 win +0.002±0.004 cas +0.000±0.004 | ctl win 0.572 cas 0.526 | spell win 0.574
fear                 mircap       L5  casts   173 win +0.002±0.004 cas -0.001±0.004 | ctl win 0.563 cas 0.545 | spell win 0.565
fear                 addcap+A     L5  casts   265 win -0.003±0.005 cas +0.004±0.004 | ctl win 0.565 cas 0.545 | spell win 0.562
fear                 mircap+A     L5  casts   173 win +0.002±0.004 cas -0.001±0.004 | ctl win 0.563 cas 0.545 | spell win 0.565

hypnotic-pattern     base         L5  casts  2566 win +0.065±0.017 cas -0.071±0.018 | ctl win 0.558 cas 0.551 | spell win 0.623
hypnotic-pattern     add          L5  casts  2713 win +0.047±0.016 cas -0.035±0.017 | ctl win 0.574 cas 0.525 | spell win 0.621
hypnotic-pattern     addcap       L5  casts  2707 win +0.055±0.016 cas -0.053±0.018 | ctl win 0.565 cas 0.545 | spell win 0.621
hypnotic-pattern     mir          L5  casts  2047 win +0.045±0.014 cas -0.035±0.016 | ctl win 0.572 cas 0.526 | spell win 0.617
hypnotic-pattern     mircap       L5  casts  2023 win +0.052±0.015 cas -0.051±0.017 | ctl win 0.563 cas 0.545 | spell win 0.616
hypnotic-pattern     addcap+A     L5  casts  2707 win +0.055±0.016 cas -0.053±0.018 | ctl win 0.565 cas 0.545 | spell win 0.621
hypnotic-pattern     mircap+A     L5  casts  2023 win +0.052±0.015 cas -0.051±0.017 | ctl win 0.563 cas 0.545 | spell win 0.616

black-tentacles      base         L7  casts  1644 win +0.021±0.011 cas -0.031±0.011 | ctl win 0.611 cas 0.443 | spell win 0.632
black-tentacles      add          L7  casts  1645 win +0.020±0.011 cas -0.031±0.011 | ctl win 0.613 cas 0.442 | spell win 0.633
black-tentacles      addcap       L7  casts  1644 win +0.020±0.011 cas -0.032±0.011 | ctl win 0.613 cas 0.443 | spell win 0.632
black-tentacles      mir          L7  casts   989 win +0.011±0.006 cas -0.020±0.007 | ctl win 0.616 cas 0.440 | spell win 0.627
black-tentacles      mircap       L7  casts   980 win +0.011±0.006 cas -0.022±0.007 | ctl win 0.616 cas 0.441 | spell win 0.627
black-tentacles      addcap+A     L7  casts  1644 win +0.020±0.011 cas -0.032±0.011 | ctl win 0.613 cas 0.443 | spell win 0.632
black-tentacles      mircap+A     L7  casts   954 win +0.012±0.006 cas -0.021±0.006 | ctl win 0.616 cas 0.441 | spell win 0.628

hold-monster         base         L9  casts   689 win +0.021±0.009 cas -0.014±0.009 | ctl win 0.603 cas 0.479 | spell win 0.624
hold-monster         add          L9  casts   693 win +0.021±0.009 cas -0.014±0.009 | ctl win 0.618 cas 0.465 | spell win 0.640
hold-monster         addcap       L9  casts   691 win +0.021±0.009 cas -0.014±0.009 | ctl win 0.601 cas 0.480 | spell win 0.622
hold-monster         mir          L9  casts    53 win +0.000±0.002 cas -0.000±0.002 | ctl win 0.619 cas 0.465 | spell win 0.619
hold-monster         mircap       L9  casts    53 win +0.000±0.002 cas -0.000±0.002 | ctl win 0.605 cas 0.478 | spell win 0.605
hold-monster         addcap+A     L9  casts   691 win +0.021±0.009 cas -0.014±0.009 | ctl win 0.601 cas 0.480 | spell win 0.622
hold-monster         mircap+A     L9  casts    53 win +0.000±0.002 cas -0.000±0.002 | ctl win 0.605 cas 0.478 | spell win 0.605

entangle             base         L1  casts  3006 win +0.070±0.018 cas -0.046±0.018 | ctl win 0.590 cas 0.615 | spell win 0.661
entangle             add          L1  casts  3089 win +0.072±0.018 cas -0.044±0.019 | ctl win 0.590 cas 0.615 | spell win 0.662
entangle             addcap       L1  casts  3078 win +0.070±0.018 cas -0.044±0.018 | ctl win 0.590 cas 0.615 | spell win 0.660
entangle             mir          L1  casts  3023 win +0.073±0.018 cas -0.045±0.019 | ctl win 0.590 cas 0.615 | spell win 0.664
entangle             mircap       L1  casts  2959 win +0.072±0.018 cas -0.043±0.018 | ctl win 0.590 cas 0.615 | spell win 0.663
entangle             addcap+A     L1  casts  3087 win +0.070±0.018 cas -0.044±0.018 | ctl win 0.590 cas 0.615 | spell win 0.661
entangle             mircap+A     L1  casts  2838 win +0.071±0.017 cas -0.040±0.018 | ctl win 0.590 cas 0.615 | spell win 0.661

hideous-laughter     base         L1  casts  2812 win +0.017±0.015 cas -0.007±0.014 | ctl win 0.590 cas 0.615 | spell win 0.607
hideous-laughter     add          L1  casts  4235 win +0.023±0.020 cas -0.021±0.019 | ctl win 0.590 cas 0.615 | spell win 0.614
hideous-laughter     addcap       L1  casts  3353 win +0.018±0.017 cas -0.011±0.016 | ctl win 0.590 cas 0.615 | spell win 0.608
hideous-laughter     mir          L1  casts  3978 win +0.025±0.020 cas -0.022±0.019 | ctl win 0.590 cas 0.615 | spell win 0.615
hideous-laughter     mircap       L1  casts  2962 win +0.019±0.017 cas -0.013±0.016 | ctl win 0.590 cas 0.615 | spell win 0.610
hideous-laughter     addcap+A     L1  casts  3353 win +0.018±0.017 cas -0.011±0.016 | ctl win 0.590 cas 0.615 | spell win 0.608
hideous-laughter     mircap+A     L1  casts  2962 win +0.019±0.017 cas -0.013±0.016 | ctl win 0.590 cas 0.615 | spell win 0.610

sleep                base         L1  casts  3833 win +0.141±0.020 cas -0.109±0.020 | ctl win 0.590 cas 0.615 | spell win 0.731
sleep                add          L1  casts  4164 win +0.150±0.021 cas -0.135±0.021 | ctl win 0.590 cas 0.615 | spell win 0.740
sleep                addcap       L1  casts  4063 win +0.141±0.020 cas -0.110±0.020 | ctl win 0.590 cas 0.615 | spell win 0.732
sleep                mir          L1  casts  4161 win +0.150±0.021 cas -0.135±0.021 | ctl win 0.590 cas 0.615 | spell win 0.740
sleep                mircap       L1  casts  4059 win +0.141±0.020 cas -0.110±0.020 | ctl win 0.590 cas 0.615 | spell win 0.732
sleep                addcap+A     L1  casts  4063 win +0.141±0.020 cas -0.110±0.020 | ctl win 0.590 cas 0.615 | spell win 0.732
sleep                mircap+A     L1  casts  4059 win +0.141±0.020 cas -0.110±0.020 | ctl win 0.590 cas 0.615 | spell win 0.732

banishment           base         L7  casts   780 win +0.017±0.008 cas -0.019±0.008 | ctl win 0.611 cas 0.443 | spell win 0.628
banishment           add          L7  casts   798 win +0.017±0.008 cas -0.020±0.008 | ctl win 0.613 cas 0.442 | spell win 0.630
banishment           addcap       L7  casts   797 win +0.018±0.008 cas -0.020±0.008 | ctl win 0.613 cas 0.443 | spell win 0.631
banishment           mir          L7  casts   323 win +0.003±0.005 cas -0.004±0.005 | ctl win 0.616 cas 0.440 | spell win 0.619
```

## Blinded variants

```
color-spray          base         L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          bl.5         L1  casts  1777 win -0.013±0.013 cas +0.023±0.011 | ctl win 0.590 cas 0.615 | spell win 0.578
color-spray          bladv        L1  casts  4366 win -0.021±0.019 cas +0.028±0.019 | ctl win 0.590 cas 0.615 | spell win 0.570
color-spray          bl.5+adv     L1  casts  4718 win -0.018±0.019 cas +0.025±0.019 | ctl win 0.590 cas 0.615 | spell win 0.572
color-spray          hor          L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          hor+bl.5     L1  casts  1777 win -0.013±0.013 cas +0.023±0.011 | ctl win 0.590 cas 0.615 | spell win 0.578
color-spray          hor+bladv    L1  casts  4366 win -0.021±0.019 cas +0.028±0.019 | ctl win 0.590 cas 0.615 | spell win 0.570
color-spray          hor+bl.5+adv L1  casts  4718 win -0.018±0.019 cas +0.025±0.019 | ctl win 0.590 cas 0.615 | spell win 0.572

blindness-deafness   base         L3  casts   431 win +0.016±0.006 cas -0.009±0.005 | ctl win 0.550 cas 0.622 | spell win 0.566
blindness-deafness   bl.5         L3  casts  1128 win +0.021±0.009 cas -0.015±0.009 | ctl win 0.550 cas 0.622 | spell win 0.571
blindness-deafness   bladv        L3  casts  2126 win +0.021±0.012 cas -0.017±0.012 | ctl win 0.550 cas 0.622 | spell win 0.571
blindness-deafness   bl.5+adv     L3  casts  2954 win +0.032±0.014 cas -0.032±0.014 | ctl win 0.550 cas 0.622 | spell win 0.582
blindness-deafness   hor          L3  casts   653 win +0.009±0.007 cas -0.006±0.006 | ctl win 0.557 cas 0.616 | spell win 0.566
blindness-deafness   hor+bl.5     L3  casts  1787 win +0.031±0.012 cas -0.027±0.012 | ctl win 0.557 cas 0.616 | spell win 0.588
blindness-deafness   hor+bladv    L3  casts  2839 win +0.026±0.014 cas -0.028±0.014 | ctl win 0.557 cas 0.616 | spell win 0.583
blindness-deafness   hor+bl.5+adv L3  casts  3416 win +0.036±0.015 cas -0.044±0.015 | ctl win 0.557 cas 0.616 | spell win 0.593

sunburst             base         L15 casts  1830 win +0.055±0.014 cas -0.057±0.015 | ctl win 0.593 cas 0.500 | spell win 0.648
sunburst             bl.5         L15 casts  2324 win +0.092±0.016 cas -0.095±0.017 | ctl win 0.593 cas 0.500 | spell win 0.685
sunburst             bladv        L15 casts  2659 win +0.092±0.017 cas -0.096±0.018 | ctl win 0.593 cas 0.500 | spell win 0.685
sunburst             bl.5+adv     L15 casts  2745 win +0.103±0.018 cas -0.106±0.019 | ctl win 0.593 cas 0.500 | spell win 0.696
sunburst             hor          L15 casts  2023 win +0.067±0.015 cas -0.066±0.016 | ctl win 0.598 cas 0.496 | spell win 0.664
sunburst             hor+bl.5     L15 casts  2638 win +0.100±0.018 cas -0.103±0.019 | ctl win 0.598 cas 0.496 | spell win 0.698
sunburst             hor+bladv    L15 casts  2743 win +0.096±0.018 cas -0.103±0.019 | ctl win 0.598 cas 0.496 | spell win 0.694
sunburst             hor+bl.5+adv L15 casts  2838 win +0.107±0.019 cas -0.116±0.021 | ctl win 0.598 cas 0.496 | spell win 0.704
```

## Chosen rule and its parts

```
color-spray          base         L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          atk          L1  casts    63 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          R            L1  casts    64 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          R+atk        L1  casts    63 win -0.001±0.002 cas -0.000±0.001 | ctl win 0.590 cas 0.615 | spell win 0.589
color-spray          R+atk+bl     L1  casts  4201 win -0.005±0.018 cas +0.007±0.018 | ctl win 0.590 cas 0.615 | spell win 0.585
color-spray          Rmir+atk+bl  L1  casts  4201 win -0.005±0.018 cas +0.007±0.018 | ctl win 0.590 cas 0.615 | spell win 0.585

entangle             base         L1  casts  3006 win +0.070±0.018 cas -0.046±0.018 | ctl win 0.590 cas 0.615 | spell win 0.661
entangle             atk          L1  casts  2630 win +0.063±0.016 cas -0.050±0.016 | ctl win 0.590 cas 0.615 | spell win 0.653
entangle             R            L1  casts  3094 win +0.072±0.018 cas -0.045±0.019 | ctl win 0.590 cas 0.615 | spell win 0.662
entangle             R+atk        L1  casts  2718 win +0.065±0.017 cas -0.049±0.017 | ctl win 0.590 cas 0.615 | spell win 0.655
entangle             R+atk+bl     L1  casts  2718 win +0.065±0.017 cas -0.049±0.017 | ctl win 0.590 cas 0.615 | spell win 0.655
entangle             Rmir+atk+bl  L1  casts  2498 win +0.065±0.016 cas -0.049±0.017 | ctl win 0.590 cas 0.615 | spell win 0.655

web                  base         L3  casts  3359 win +0.078±0.019 cas -0.097±0.019 | ctl win 0.550 cas 0.622 | spell win 0.628
web                  atk          L3  casts  2545 win +0.106±0.016 cas -0.119±0.016 | ctl win 0.550 cas 0.622 | spell win 0.656
web                  R            L3  casts  3475 win +0.051±0.020 cas -0.076±0.021 | ctl win 0.600 cas 0.561 | spell win 0.651
web                  R+atk        L3  casts  2611 win +0.127±0.016 cas -0.154±0.017 | ctl win 0.600 cas 0.561 | spell win 0.728
web                  R+atk+bl     L3  casts  2611 win +0.127±0.016 cas -0.154±0.017 | ctl win 0.600 cas 0.561 | spell win 0.728
web                  Rmir+atk+bl  L3  casts  2230 win +0.111±0.015 cas -0.139±0.016 | ctl win 0.603 cas 0.557 | spell win 0.714

blindness-deafness   base         L3  casts   431 win +0.016±0.006 cas -0.009±0.005 | ctl win 0.550 cas 0.622 | spell win 0.566
blindness-deafness   atk          L3  casts   431 win +0.016±0.006 cas -0.009±0.005 | ctl win 0.550 cas 0.622 | spell win 0.566
blindness-deafness   R            L3  casts   667 win +0.007±0.007 cas -0.004±0.006 | ctl win 0.600 cas 0.561 | spell win 0.607
blindness-deafness   R+atk        L3  casts   654 win +0.008±0.007 cas -0.005±0.006 | ctl win 0.600 cas 0.561 | spell win 0.608
blindness-deafness   R+atk+bl     L3  casts  3389 win +0.036±0.015 cas -0.044±0.015 | ctl win 0.600 cas 0.561 | spell win 0.636
blindness-deafness   Rmir+atk+bl  L3  casts  3305 win +0.035±0.015 cas -0.041±0.015 | ctl win 0.603 cas 0.557 | spell win 0.638

hold-person          base         L3  casts   505 win +0.013±0.008 cas -0.014±0.007 | ctl win 0.550 cas 0.622 | spell win 0.563
hold-person          atk          L3  casts   505 win +0.013±0.008 cas -0.014±0.007 | ctl win 0.550 cas 0.622 | spell win 0.563
hold-person          R            L3  casts   690 win +0.016±0.009 cas -0.021±0.008 | ctl win 0.600 cas 0.561 | spell win 0.616
hold-person          R+atk        L3  casts   690 win +0.016±0.009 cas -0.021±0.008 | ctl win 0.600 cas 0.561 | spell win 0.616
hold-person          R+atk+bl     L3  casts   690 win +0.016±0.009 cas -0.021±0.008 | ctl win 0.600 cas 0.561 | spell win 0.616
hold-person          Rmir+atk+bl  L3  casts   535 win +0.011±0.008 cas -0.016±0.008 | ctl win 0.603 cas 0.557 | spell win 0.614

hypnotic-pattern     base         L5  casts  2566 win +0.065±0.017 cas -0.071±0.018 | ctl win 0.558 cas 0.551 | spell win 0.623
hypnotic-pattern     atk          L5  casts  2566 win +0.065±0.017 cas -0.071±0.018 | ctl win 0.558 cas 0.551 | spell win 0.623
hypnotic-pattern     R            L5  casts  2713 win +0.047±0.016 cas -0.035±0.017 | ctl win 0.574 cas 0.525 | spell win 0.621
hypnotic-pattern     R+atk        L5  casts  2713 win +0.047±0.016 cas -0.035±0.017 | ctl win 0.574 cas 0.525 | spell win 0.621
hypnotic-pattern     R+atk+bl     L5  casts  2713 win +0.047±0.016 cas -0.035±0.017 | ctl win 0.574 cas 0.525 | spell win 0.621
hypnotic-pattern     Rmir+atk+bl  L5  casts  2047 win +0.045±0.014 cas -0.035±0.016 | ctl win 0.572 cas 0.526 | spell win 0.617

fear                 base         L5  casts   128 win -0.004±0.003 cas +0.003±0.003 | ctl win 0.558 cas 0.551 | spell win 0.554
fear                 atk          L5  casts   128 win -0.004±0.003 cas +0.003±0.003 | ctl win 0.558 cas 0.551 | spell win 0.554
fear                 R            L5  casts   270 win -0.003±0.005 cas +0.004±0.004 | ctl win 0.574 cas 0.525 | spell win 0.571
fear                 R+atk        L5  casts   270 win -0.003±0.005 cas +0.004±0.004 | ctl win 0.574 cas 0.525 | spell win 0.571
fear                 R+atk+bl     L5  casts   270 win -0.003±0.005 cas +0.004±0.004 | ctl win 0.574 cas 0.525 | spell win 0.571
fear                 Rmir+atk+bl  L5  casts   177 win +0.002±0.004 cas +0.000±0.004 | ctl win 0.572 cas 0.526 | spell win 0.574

black-tentacles      base         L7  casts  1644 win +0.021±0.011 cas -0.031±0.011 | ctl win 0.611 cas 0.443 | spell win 0.632
black-tentacles      atk          L7  casts  1631 win +0.021±0.010 cas -0.032±0.011 | ctl win 0.611 cas 0.443 | spell win 0.632
black-tentacles      R            L7  casts  1641 win +0.020±0.011 cas -0.031±0.011 | ctl win 0.613 cas 0.442 | spell win 0.633
black-tentacles      R+atk        L7  casts  1626 win +0.020±0.011 cas -0.031±0.011 | ctl win 0.613 cas 0.442 | spell win 0.633
black-tentacles      R+atk+bl     L7  casts  1626 win +0.020±0.011 cas -0.031±0.011 | ctl win 0.613 cas 0.442 | spell win 0.633
black-tentacles      Rmir+atk+bl  L7  casts  1671 win +0.021±0.011 cas -0.031±0.012 | ctl win 0.616 cas 0.440 | spell win 0.637
```

## By panel member

`ctl` and `lift` are win rate / casualty rate. Color Spray at 1000 fights per member, the rest at 500.

```
color-spray bladv 8711 green-dragon-wyrmlx1 ctl 0.556/0.587 lift -0.096/+0.113 | swarm-of-venomous-x1 ctl 0.579/0.790 lift +0.000/-0.044 | centaur-trooperx1 ctl 0.572/0.550 lift +0.035/-0.032 | pseudodragonx4 ctl 0.629/0.491 lift -0.027/+0.057 | gray-oozex4 ctl 0.503/0.727 lift +0.000/+0.000 | giant-lizardx4 ctl 0.649/0.568 lift -0.017/+0.022
color-spray bl.5 3593 green-dragon-wyrmlx1 ctl 0.556/0.587 lift -0.096/+0.113 | swarm-of-venomous-x1 ctl 0.579/0.790 lift -0.011/+0.018 | centaur-trooperx1 ctl 0.572/0.550 lift -0.024/+0.014 | pseudodragonx4 ctl 0.629/0.491 lift +0.000/-0.001 | gray-oozex4 ctl 0.503/0.727 lift +0.000/+0.000 | giant-lizardx4 ctl 0.649/0.568 lift +0.000/+0.000
web base 3359 bulettex1 ctl 0.580/0.552 lift +0.228/-0.234 | werebear-humanx1 ctl 0.626/0.556 lift +0.210/-0.266 | magex1 ctl 0.468/0.654 lift +0.148/-0.180 | giant-octopusx4 ctl 0.556/0.650 lift +0.058/-0.032 | copper-dragon-wyrmx4 ctl 0.484/0.716 lift +0.000/+0.002 | gelatinous-cubex4 ctl 0.586/0.604 lift -0.178/+0.128
fear base 128 bone-devilx1 ctl 0.560/0.578 lift -0.024/+0.018 | cloud-giantx1 ctl 0.554/0.470 lift +0.000/+0.000 | archmagex1 ctl 0.404/0.622 lift -0.006/+0.002 | manticorex4 ctl 0.628/0.532 lift +0.000/+0.000 | swarm-of-venomous-x4 ctl 0.602/0.610 lift +0.000/+0.000 | giant-scorpionx4 ctl 0.598/0.494 lift +0.006/-0.002
web add 3429 bulettex1 ctl 0.576/0.558 lift +0.232/-0.240 | werebear-humanx1 ctl 0.632/0.540 lift +0.230/-0.286 | magex1 ctl 0.464/0.666 lift +0.138/-0.186 | giant-octopusx4 ctl 0.556/0.652 lift +0.098/-0.108 | copper-dragon-wyrmx4 ctl 0.490/0.690 lift -0.004/-0.008 | gelatinous-cubex4 ctl 0.884/0.258 lift -0.448/+0.458
fear add 270 bone-devilx1 ctl 0.554/0.592 lift -0.022/+0.016 | cloud-giantx1 ctl 0.546/0.474 lift +0.000/+0.000 | archmagex1 ctl 0.392/0.636 lift -0.016/+0.010 | manticorex4 ctl 0.684/0.442 lift +0.004/+0.000 | swarm-of-venomous-x4 ctl 0.666/0.516 lift +0.000/+0.000 | giant-scorpionx4 ctl 0.602/0.492 lift +0.016/-0.002
web addcap 3445 bulettex1 ctl 0.576/0.558 lift +0.232/-0.240 | werebear-humanx1 ctl 0.632/0.540 lift +0.230/-0.286 | magex1 ctl 0.464/0.666 lift +0.138/-0.186 | giant-octopusx4 ctl 0.556/0.650 lift +0.042/-0.020 | copper-dragon-wyrmx4 ctl 0.484/0.716 lift -0.004/+0.004 | gelatinous-cubex4 ctl 0.630/0.568 lift -0.218/+0.174
fear addcap 265 bone-devilx1 ctl 0.554/0.592 lift -0.022/+0.016 | cloud-giantx1 ctl 0.546/0.474 lift +0.000/+0.000 | archmagex1 ctl 0.392/0.636 lift -0.016/+0.010 | manticorex4 ctl 0.696/0.468 lift +0.002/+0.000 | swarm-of-venomous-x4 ctl 0.602/0.608 lift +0.000/+0.000 | giant-scorpionx4 ctl 0.602/0.490 lift +0.016/-0.002
```

## Color Spray against the green dragon wyrmling

`P_BLADV` build, `--fights 100 --fight 1 --row 1 --member green-dragon-wyrmling:single`:

```
standard-caster-01: color-spray -> green-dragon-wyrmling | expected damage 4.0, control 2.0 | score 5.99
green-dragon-wyrmling: poison-breath -> ... | expected damage 22.0 | score 22.00
standard-caster-01: fire-bolt -> green-dragon-wyrmling | expected damage 4.4 | score 4.37
```

The breath is a Constitution save for 6d6 (half on a success), so Blinded prevents none of it.

## Not measured

The chosen rule on Sunburst, Hold Monster, Banishment, Hideous Laughter, Sleep, Irresistible Dance, Divine Word, Stinking Cloud, Contagion and Flesh to Stone, and the monster curve. Banishment's rows stop at `mir` because the sweep was cut short.
