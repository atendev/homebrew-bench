# Pre-cast summons: decision report

Ticket: [202](../tickets/202-pre-cast-summons.md). Auto mode: an `opus` stand-in answered for the user. No question was marked as needing the user.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Pre-cast a `long` summon? | Batch and live; live only; keep refusing | Batch and live | stand-in, as recommended |
| Initiative place | After the summoner; own roll | After the summoner, no roll | stand-in, as recommended |
| Starting distance | Near to all; the summoner's bands | The summoner's bands, pre-casts only, both directions | stand-in, as recommended, scope added |
| First command | Uncommanded; already commanded | Uncommanded | stand-in, as recommended |
| Where the summon may sit | Top level; also in an area; anywhere | Top level; elsewhere refused, except a carried modifier's end | stand-in added the refusal |
| Where the refusal lives | Entry checks; `ready` | `ready`, beside the `choose_one` refusal | main thread, from the code |
| Live targets | None for summons; require one | None for summons; a mix counts its buffs | stand-in, as recommended |
| Batch targets | Rank an ally; ignore summons | Ignore summons | stand-in raised it |
| Several copies | One cast in batch, repeat flag in live; model an army | One cast in batch, repeat flag in live | stand-in, as recommended |
| Buffing a pre-cast creature | Allow; refuse | Allow, in declaration order | stand-in raised it |
| Spell's own duration | Untracked and flagged; tracked | Untracked and flagged | stand-in, as recommended |
| Creature that outlives its caster | Keep ADR 0026 and flag; new rule | Keep and flag | stand-in raised it |
| Old saves | Vintage step; none | One vintage step, no epoch bump | stand-in, as recommended |
| When intake stops refusing | Now; with the build | With the build | stand-in, as recommended |
| Live higher slot | Shared upcast helper; own check | Shared helper, build blocked by 249 | stand-in, as recommended |
| Report label | Keep; add the creature | Keep | stand-in, as recommended |

## Checked on a throwaway build (engine 0.1.133, fast profile, reverted)

One change: `Effect::Summon(_)` added to the filter in `carried()`. The spell was the Summon Dragon entry with `casting_time: long` and a homebrew source.

- Spell batch, 20 fights for each of 12 panel members: 240 casts in 240 spell fights, 12.5 damage per cast credited to the spell. The numbers show the path works; they are not a measured result.
- One batch log: the pre-cast makes the creature, the order is `standard-caster-09, draconic-spirit, standard-defender-09, balor, ...`, the creature attacks in round 1, and it vanishes when its spell ends.
- Live `--pre-cast` with no target: refused, "at level 5 it takes 1 or more target ids". This is why rule 6 is needed.
- Live with the caster named: the creature appears before round 1.

Read from the code, not run: a summon is placed Near to every enemy whatever its summoner's band (`resolve_summon`, `engine/summoned.rs`); loading a save runs `check_homebrew_list` (`spell.rs:624`); no `long` entry in `data/spells/effects.json` holds a summon.

## Audit

Round 1: claude 8 APPROVE, gemini 7 DISAPPROVE, gpt skipped (Copilot credits 17, needs more than 20).

- Blocking (gemini; claude called it minor): a spell batch asks `lasts` before `ready`, so an entry holding only a misplaced summon would read "not measured" instead of being refused. Fixed: `lasts` returns true for such an entry, and the tests cover batch and live.

Round 2: claude 9 APPROVE, gemini 9 APPROVE, no problems. Verdict: APPROVE. Declined: none.
