# 057 One effect-tree walker: decision report

Branch `t3/one-effect-tree-walker`. Pins commit c09a4ef lands first; the refactor follows. Moves no numbers.

## What changed

- `Effect::children()` / `children_mut()` (one `child_list` match: `on_hit`, `on_failure`, `on_end`, and the single effect of Area/Zone) and `wrapped_mut()` (Area/Zone only).
- The eleven walkers are folds: `applies_condition`, `rolls_against_target`, `roll_modifier_path`, `concentration_save_path`, `check_summons`, `holds_summon`, `check_zones`, `check_breaks`, `check_dice`, `check_repeat_dc`, `holds_triggering_attack`. Path walkers share `find_in_children`.
- Engine: `tag_summon` folds over `children_mut`; `add_dice`, `add_modifier`, `bind_effect` recurse through `wrapped_mut`.
- `casts_in` is typed: `Effect::casts`, `casts_in(&[Effect])`, `StatBlock::casts()`. Nothing serializes a `StatBlock` or `SpellEffect` to find casts. A summon's `stat_block` is already untyped JSON, so only that field is walked as JSON (`casts_in_json`).
- Row fingerprint closure uses the typed casts (`block_casts`, `spell_casts` = effects + delayed).

## Decisions

1. **Zone and the three skipping walkers** (question: visit or keep skipping?). Options: keep skipping and surface a ticket, or visit. Choice (main thread): visit. Evidence that no committed entry or fixture is refused: the full bench-core and bench test suites pass (all embedded fixtures and 116 spell entries load), and curve and spells tables are byte-identical before and after. The pins in c09a4ef recorded the old skip; the refactor commit flips them.
2. **Summon inside a zone.** `check_summons` now holds it to the summon rules, `holds_summon` sees it, `tag_summon` stamps its spell id, and `bind_effect` already resolved its formulas (zone wrapper). So a summon inside a zone behaves like one inside an area. No committed entry has one. Whether a zone should fire a summon at every tick is an engine-behavior question this ticket does not answer; surfaced as a ticket.
3. **`holds_triggering_attack` and a timed modifier's `on_end`.** It was the twelfth inconsistency: the old code read only a timed modifier's own duration. The fold searches `on_end` too. Pinned by a new test. No committed data changes.
4. **bind_effect / add_dice / add_modifier do not fold over all children.** They never entered `on_hit`, `on_failure` or `on_end`. Entering would bind and scale nested effects and could move numbers. They use `wrapped_mut`. Surfaced as a ticket (are nested effects bound elsewhere, or is that a latent gap).
5. **Typed `casts_in` signature.** Takes `&[Effect]`; order matches the old JSON walk (serialization order). The fingerprint closure test now counts typed casts against `"spell_id"` occurrences in the serialized JSON of every fixture, spell and party block.
6. **RULES_EPOCH.** Not bumped. The changed behaviors apply only to inputs no committed row holds (a summon in a zone, a triggering-attack rider in `on_end`). The basis is the byte-identical curve and spells tables before and after. Such an entry changes its own row hash anyway.

## Evidence

- `cargo test -p bench-core -p bench --no-fail-fast`: all pass (1064 lib tests).
- `baseline generate --fights 1 --threads 4` for curve and for `--spells`, before and after, into scratch: `cmp` identical.
- `baseline status --spells`: 0 stale. `baseline verify --sample 8`: ok.

## Audit

Round 1 (single-mode claude seat): DISAPPROVE 7. Blocking: decision not recorded (this report; the master also records it). Minor, declined: typed casts still walk a summon template's JSON (it is untyped data already); no RULES_EPOCH note (decision 6); closure covers `effects` and `delayed` only (SpellEffect holds effects nowhere else; the typed-vs-JSON count test covers all embedded spells).
Round 2: APPROVE 8. Minor, declined: a cast-bearing variant needs an edit in `casts` as well as `child_list` (casts are node data, not tree shape); a summon template is walked as JSON (already untyped); RULES_EPOCH basis now stated.

## Surfaced tickets

- A summon inside a zone: should a zone fire it at every tick? (engine decision; the loader now accepts and tags it.)
- `bind_effect`, `add_dice`, `add_modifier` do not enter `on_hit`, `on_failure`, `on_end`: audit whether nested effects get the cast's DC, bonus and cantrip scaling elsewhere, or whether that is a latent gap.
