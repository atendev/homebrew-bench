# Faerie Fire probe: raw rows

Engine 0.1.136, headline row (party level 1, 12 panel members). Throwaway builds, never committed: apply [the patch](252-faerie-fire-price-probe.patch), then set `PROBE_*` variables. Command: `bench batch --test-spell faerie-fire --fights <n> --threads 4`. All rows at one fight count share the same control fights. Brackets are the 95% interval, dice only.

## Faerie Fire, 5000 fights per member (60,000 fights)

| Price of the Advantage | Casts | Win lift | Single | Group | Change in losing a party member |
|---|---|---|---|---|---|
| as built (0.5 of our attack damage) | 75151 | +0.0007 [-0.0038, +0.0052] | +0.0099 | -0.0085 | +0.0003 [-0.0038, +0.0045] |
| `EXACT`: the real gain, from each attacker's hit chance | 49731 | +0.0110 [+0.0073, +0.0147] | +0.0111 | +0.0109 | -0.0075 [-0.0109, -0.0041] |
| `NOSELF`: 0.5, without the caster's attack in the first round | 50217 | +0.0085 [+0.0047, +0.0123] | +0.0189 | -0.0020 | -0.0034 [-0.0070, +0.0001] |
| both | 26468 | +0.0126 [+0.0097, +0.0154] | +0.0218 | +0.0033 | -0.0081 [-0.0107, -0.0055] |

## Faerie Fire, 2000 fights per member (24,000 fights)

| Case | Casts | Win lift |
|---|---|---|
| as built | 29993 | +0.0016 [-0.0055, +0.0087] |
| flat price 0.1 | 0 | never cast |
| flat price 0.15 | 1536 | +0.0019 [+0.0001, +0.0037] |
| flat price 0.2 | 5560 | +0.0090 [+0.0055, +0.0124] |
| flat price 0.25 | 9726 | +0.0084 [+0.0040, +0.0128] |
| flat price 0.3 | 12270 | +0.0098 [+0.0050, +0.0146] |
| flat price 0.4 | 19729 | +0.0085 [+0.0025, +0.0145] |
| flat price 0.7 | 31486 | -0.0020 [-0.0093, +0.0052] |
| flat price 1.0 | 32796 | -0.0055 [-0.0128, +0.0017] |
| homebrew copy cast as a Bonus Action | 34276 | +0.0575 [+0.0500, +0.0650] |
| homebrew copy without concentration, 10 rounds | 35142 | +0.0118 [+0.0043, +0.0193] |

## Spells that share the Advantage term, 1500 fights per member

`EXACT` prices Restrained's and Blinded's Advantage with the real gain. `RNS` keeps 0.5 and leaves out the caster's attack in the first round. The two together were not run for these spells. Blindness/Deafness was not finished.

| Spell (party level) | As built | `EXACT` | `RNS` |
|---|---|---|---|
| Entangle (1) | +0.1105 ±0.008 | +0.1111 | +0.1087 |
| Color Spray (1) | -0.0095 ±0.008 | -0.0076 | -0.0074 |
| Web (3) | +0.1472 ±0.007 | +0.1305 | +0.1404 |
| Black Tentacles (7) | +0.0218 ±0.004 | +0.0227 | +0.0232 |
