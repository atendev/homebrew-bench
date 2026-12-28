# Ticket 109: what the profile showed

## Source of these numbers

The first wizard run used `docker run --cpus 2`. samply watches only as many CPUs as it may use (`num_cpus::get()`), so it missed most samples and every module mapping: no symbols, broken stacks, and 0 samples for one bane run. Leaf addresses were still exact, so each was matched to the binary (the load address with 100% of addresses on instruction starts). Binary: beae6fe2. Those raw files were unusable as profiles and are not kept in the repo.

Self time, share of samples:

| | bane, 3 fights (6,654 samples) | curve, 1 fight (19,733 samples, CPUs 0 and 1 only) |
|---|---|---|
| In `bench` | 68% | 57% |
| In libc (compare, copy, allocate) | 32% | 43% |
| `memcmp` | about 7% | about 4% |
| `EncounterState::modifiers_on` | 3.7% | 1.9% |
| SipHash `write` + `hash_one::<&str>` | 6.6% | 4.0% |
| `Ctx::effect_value` | 3.1% | 1.4% |
| `rolls::disposition_with` | 2.8% | 1.3% |
| `SpellBook::get` | 1.6% | 0.9% |
| `BTreeMap<String, serde_json::Value>::insert` | not in the top 25 | 1.6% |

Proper before and after profiles with stacks come from the second wizard run.

## Who compares strings

Counted with an `LD_PRELOAD` library over `bcmp`/`memcmp`, at cd6dff82 (bane, 3 fights: 40.6M calls). Combatant-id and stat-block-id scans dominate: `modifiers_on`, `index_of`, `stat_block`, `Ctx::combatant`/`block`.

Most of the avoidable ones were lookups whose result was thrown away:

- `modifiers_on` looked up the bearer's walk speed on every call; only competing modifiers need it (about 35% of compares).
- `unseen_reason` looked up the observer's senses when nothing could block sight.
- `lighting_modifiers` looked up the stat block before returning early for unspecified lighting.

Fixing the three cut compares to 27.2M (-33%).

## Not done

- **Integer combatant indices.** The remaining compares are spread over many callers that pass ids. Indices would mean a cache on the serialized `EncounterState` that every spawn path keeps current, for a gain bounded by the remaining memcmp share (about 5%).
- **SipHash maps.** They show (6.6% on bane). Ticket 114 owns them.

## Checks (before = cd6dff82, after = with the three fixes)

| | before | after |
|---|---|---|
| bane `--fights 5 --threads 1`, three alternating runs | 2.86 to 2.90 s | 2.52 to 2.68 s (-7 to -13%) |
| curve `--fights 1 --threads 1` | 8.33 to 8.38 s | 7.89 to 8.06 s (-4%) |

Equality pass at `--fights 1 --threads 4`: curve, panel and spells byte-identical. `baseline verify --sample 20`: 60 rows, 26,020 fights, pass. `cargo test`: 1,562 passed, 0 failed, 6 ignored. 18.99 s at ticket 035 was before the ticket 036 cache.
