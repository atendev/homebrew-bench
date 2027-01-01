# 261: decision report

## Decisions made while building

All were made by the building agent. The council saw them and raised none as blocking.

| Question | Options | Choice |
|---|---|---|
| Opportunity Attacks when either end is controlled | engine refuses by side; engine refuses none | The engine refuses none for sides. Batch declines them all for a controlled reactor or mover. |
| Zone moves, repeat attacks and summon commands | allow; skip | A controlled creature skips them. |
| `controlled` in a `timed_modifier` | allow; refuse | Refused at load. |
| The "fighting" save Advantage | acting side; `side_id` | `side_id`, as 206 words it. |
| `fights_on` and `concentration_keep` | count controlled creatures; leave them out | Left out, so a lone controlled creature is attacked. |
| Where control ends | one hook; a sweep | A sweep after every step and on override, because no single place ends conditions. |
| Dominate Beast on the standard casters' list | add; leave | Not added. |
| Former allies' heals and buffs | block; allow | They can still reach the bearer. Only attack targeting follows the sides. |
| A second Charmed from the same source | end the first modifier; keep | Kept alive, as for every `while` modifier. |

## Results

- All three Dominate headline rows (party levels 7, 9 and 15) read `never_cast`, with 0 casts.
- Panel members that are legal targets: Beast at level 7, 1 of 12 (the hippopotamus group). Person at level 9, 0 of 12. Monster at level 15, 8 of 8.
- So the Dominates are cast in under 5% of fights that hold a legal target. The planner is left alone, as the ticket's source says.
- The tables give no batch measure of how `controlled` performs. The proof is the unit tests and one live drive.
- Of the other lift rows, only Heal's level 15 upcast row differs (its lift is unchanged; its control caster knows the Dominates).
- Live drive with the release-profile `fast` binary (run `t261-live`): Dominate Person on a knight, `controlled_by` in the digest, the knight attacked its ally, clearing the condition cleared control and engagements, replay matched. Its one failed check was a mistyped `respond` command, rerun with `--decline`.

## Audit

Council, round 1: APPROVE. Claude (`claude-opus-5-6`) 8, GPT (GitHub Copilot's default model; it did not name itself) 9. Gemini skipped: weekly quota used up. The listed `gpt-6.1-sol` is not offered, so the Copilot default took the seat.

Minor problems:

| Problem | Outcome |
|---|---|
| A control that ends partway through a Multiattack lets the remaining swings land | Declined. Nothing in the engine or `effects.json` damages an attacker back today, so no fight reaches it. Known limit. |
| No test ended control through real damage | Fixed: `damage_that_breaks_the_control_frees_the_creature_in_the_same_step`. |
| A controlled creature with no former ally might still spend its action on an escape | Rebutted: `with_no_former_ally_standing_it_does_not_spend_its_action_on_an_escape` passes with no code change. |
| 0 casts give no batch evidence | Recorded under Results. |
