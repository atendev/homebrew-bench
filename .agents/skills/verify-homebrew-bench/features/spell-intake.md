# Spell intake

A user pastes a homebrew spell; their agent writes a spell file, validates a stat block that casts it, prints its cast card, and then casts it in a live fight or loads it into a batch. Spell ids that clash with SRD spells are refused.

## Sub-features

- `intake-warn` flags a stat block that casts a spell no file defines.
- `intake-validate` accepts the stat block once `--spell <file>` supplies the spell.
- `intake-card` prints the cast card for a homebrew spell file.
- `intake-missing` refuses a cast card for a homebrew id with no `--spell` file.
- `intake-clash` refuses a homebrew file whose id is an SRD spell id.
- `intake-cast` casts the homebrew spell in a live fight.
- `intake-batch` loads the spell into a monster batch and names it in the logs.

## How to get to it (user POV)

- `bench schema validate <stat-block> --spell <file>` and `bench spell <id> --spell <file>` (homebrew-bench spell-intake.md).
- `bench start <combatants> --spell <file>` then `bench action <caster> <action> <target>`.
- `bench batch <stat-block> --spell <file> ...`.

## Driving it with vb

Preconditions:

- A current run from `$V new <label>`.
- `striker.json` exists in the scratch cwd. If not, run the first step of [live-encounter.md](./live-encounter.md).

- **Write the inputs.** `$V sh spell-files -- 'cp "$("$VB" fixture ember-bolt.json)" . && for m in knight mage; do $BENCH fixture show $m | jq -e ".data | .id=\"ember-$m\" | .actions += [{\"id\":\"ember-bolt\",\"name\":\"Ember Bolt\",\"desc\":\"Cast Ember Bolt.\",\"kind\":\"modeled\",\"usage\":\"at_will\",\"effects\":[{\"cast\":{\"slot_level\":null,\"spell_id\":\"ember-bolt\",\"upcast\":false}}]}]" > ember-$m.json; done'`. Exit 0; `ember-bolt.json`, `ember-knight.json` and `ember-mage.json` exist.
- **Validate without the spell.** `$V run validate-bare -- schema validate ember-knight.json`, then `$V check validate-bare '.data.valid==true and (.data.warnings|any(contains("ember-bolt")))'`. PASS.
- **Validate with the spell.** `$V run validate-spell -- schema validate ember-knight.json --spell ember-bolt.json`, then `$V check validate-spell '.data.valid==true and (.data|has("warnings")|not)'`. PASS.
- **Cast card.** `$V run card -- spell ember-bolt --spell ember-bolt.json`, then `$V check card '.data.spell_id=="ember-bolt" and .data.source=="homebrew" and .data.level==1 and .data.targets.max==1 and .data.rolls=="attack"'`. PASS.
- **Missing file.** `$V run card-missing --expect-exit 1 -- spell ember-bolt`, then `$V check card-missing '.error.code=="not_found"'`. PASS.
- **SRD clash.** `$V sh clash -- 'jq ".id=\"shield\"" ember-bolt.json > shield.json'`, `$V run validate-clash --expect-exit 1 -- schema validate ember-knight.json --spell shield.json`, then `$V check validate-clash '.error.code=="invalid_argument"'`. PASS.
- **Cast live.** `$V run cast-start -- start ember-mage.json party=striker.json --spell ember-bolt.json --seed 7 --output workspace --id ember-1`, then `$V check cast-start '.data.digest.active_turn=="ember-mage"'`. Then `$V run cast -- action ember-mage ember-bolt standard-striker-05 --encounter ember-1` and `$V check cast '[.data.events[].kind]==["cast","attack","damage"]'`. PASS.
- **Batch with the spell.** `$V run cast-batch -- batch ember-mage.json --spell ember-bolt.json --levels 5 --fights 5 --seed 1 --out out/ember`, `$V check cast-batch '.status=="ok" and (.data.samples[0].replay|contains("--spell ember-bolt.json"))'`, then `$V sh cast-batch-log -- 'grep -h "Homebrew spell: Ember Bolt (ember-bolt" out/ember/logs/*.txt | head -1'`. PASS and exit 0.

## Gotchas

- `ember-bolt.json` has no agent clauses, so batch needs no `--assume`. A spell with `agent_clauses` or an `upcast_clause` is refused by batch until each clause has `--assume <path>=<resolution>`.
- A stat block that casts an attack or save spell needs a spellcasting block. `knight` validates but batch refuses it; use `mage`.
- In batch the mage prefers multiattack, so the logs show the spell loaded but usually no cast. Prove the cast in the live fight.
- Two encounters exist after the live journey; pass `--encounter` to every live command after the second `start`.
