# Live encounter

A user runs the party while their agent DMs the monsters through `bench`, one command per decision. `bench` keeps the true state on disk, answers each command with events and a digest, can undo the last command, and can replay the whole log to prove the saved state is reproducible.

## Sub-features

- `live-start` creates an encounter with initiative and a digest.
- `live-act` moves and attacks with events and action economy in the digest.
- `live-state` reads the digest without changing it.
- `live-undo` restores the digest from before the last command.
- `live-turn` passes the turn to the next combatant.
- `live-replay` re-runs every logged command and reports `matches`.
- `live-log` returns the human log.
- `live-end` ends the encounter with a reason.

## How to get to it (user POV)

- `bench start <combatants> --seed <n> [--output workspace]`, where each combatant is `[side=]path[@near|far]` (homebrew-bench live-mode.md).
- `bench move`, `bench action`, `bench end-turn`, `bench state`, `bench undo`, `bench replay`, `bench log`, `bench end --reason <text>`; add `--encounter <id>` when more than one encounter exists.

## Driving it with vb

Preconditions:

- A current run from `$V new <label>`, with no encounter yet in its scratch home.

- **Write a party member.** `$V sh party -- '$BENCH party show --level 5 | jq -e ".data.members[] | select(.id==\"standard-striker-05\")" > striker.json'`. Exit 0.
- **Start.** `$V run start -- start ogre party=striker.json --seed 7 --output workspace`, then `$V check start '.status=="ok" and .data.encounter=="ogre-1" and .data.digest.round==1 and .data.digest.active_turn=="standard-striker-05"'`. PASS.
- **Move in.** `$V run move -- move standard-striker-05 engaged --target ogre`. Exit 0, `status=ok`.
- **Attack.** `$V run attack -- action standard-striker-05 shortsword ogre`, then `$V check attack '.status=="ok" and ([.data.events[]]|length)>0 and (.data.digest.combatants[]|select(.id=="standard-striker-05")|.action_economy.action_used)'`. PASS. With seed 7 the events are `attack` then `damage` and the ogre drops from 68 to 45 hp.
- **Read state.** `$V run state -- state`, then `$V check state '.data.digest.combatants[]|select(.id=="standard-striker-05")|.action_economy.action_used==true'`. PASS.
- **Undo.** `$V run undo -- undo`, then `$V check undo '(.data.digest.combatants[]|select(.id=="standard-striker-05")|.action_economy|.action_used==false and .movement_used_feet==5) and (.data.digest.combatants[]|select(.id=="ogre")|.hp==.max_hp)'`. PASS: the attack is gone, the move stays.
- **Attack again and end the turn.** `$V run attack2 -- action standard-striker-05 shortsword ogre`, `$V run end-turn -- end-turn`, then `$V check end-turn '.status=="ok" and .data.digest.active_turn=="ogre"'`. PASS.
- **Replay.** `$V run replay -- replay`, then `$V check replay '.data.matches==true and .data.first_divergence==null and .data.recorded_engine_version==.data.running_engine_version'`. PASS.
- **Log.** `$V run log -- log`, then `$V check log '.status=="ok" and (.data.log|test("START encounter ogre-1"))'`. PASS.
- **Files on disk.** `$V sh files -- 'test -s .bench/encounters/ogre-1.json && ls .bench/encounters .bench'`. Exit 0; lists `ogre-1.json` and `ogre-1.log` under `.bench/encounters`, and `encounters` under `.bench` (the index is in `$BENCH_HOME/index`).
- **End.** `$V run end -- end --reason "verification done"`, then `$V check end '.status=="ok" and .data.digest.ended.reason=="verification done"'`. PASS.

## Gotchas

- `bench start` does not accept party ids; write the member to a file first.
- `bench end` without `--reason` is a parse error (exit 2).
- `undo` checks the digest, not the events: compare action economy and hp, as above.
- Initiative order depends on the seed. With seed 7 the striker acts first; a different seed changes `active_turn`.
- Never edit files under `.bench/encounters/`; bench refuses a state file that fails its tamper check.
