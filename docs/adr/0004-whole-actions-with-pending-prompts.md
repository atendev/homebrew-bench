# Live mode runs whole actions, and pending prompts handle decisions and dice

In live mode, one engine command resolves one declared action: every attack roll, damage roll, save and effect inside it. When the engine needs something it doesn't have, it stops and saves a pending prompt in the state file. The prompt asks for a reaction decision (Shield, an Opportunity Attack, a legendary action between turns) or for a die roll the user wants to make. Until the prompt is answered, the engine accepts only `bench respond`, `bench undo`, `bench override` and read-only commands. Then it finishes the original action.

The engine rolls all dice by default. With the encounter setting `pc_dice = ask`, a PC's rolls pause on a pending prompt and the user enters natural die faces. The engine applies modifiers, advantage and crits, rejects faces outside the die's range, and marks each user-entered roll in the log as (player dice); unmarked rolls are the engine's. Monster rolls always belong to the engine, so the agent can't choose a monster's outcome except through `bench override` with a reason.

## Considered options

- The agent steps through each attack, damage roll and save as separate commands. Rejected because it multiplies commands, spreads one action across many log entries, and makes the agent responsible for sequencing rules it shouldn't need to know.
- Dice passed up front on the command. Rejected because the agent can't know how many dice an action needs (advantage, crits, extra attacks) before the engine resolves it.
- The engine advances the turn on its own when action, bonus action and movement are spent. Rejected because free actions, object interactions and unmodeled abilities happen after the economy is spent.
- No pause mechanism, with reactions handled by agent judgment. Rejected because Shield and Opportunity Attacks change the outcome of an action already in progress.

## Consequences

- Every response carries `events` (each with its roll, outcome and a ready-made log line), a `digest` of the state after the command, and `pending`. The agent states no mechanical outcome that is absent from `events` or `digest`. Anything else is agent judgment, labeled as such and applied through `bench override`.
- `bench end-turn` advances turns. It runs end-of-turn and start-of-turn effects, skips dead and stable combatants, gives a dying PC its turn to roll a death save (skipping the rest unless it regains consciousness), rolls recharge and repeat saves, and increments the round when the order wraps. A forfeited action is logged.
- The engine opens reaction windows only for modeled reactions, Opportunity Attacks and legendary actions. The agent checks unmodeled reactions itself and applies them through an override.
  Amended by ADR 0015: an Opportunity Attack is declared on the move with `bench move --opportunity` and resolved by the engine. Amended by ADR 0018: the engine now opens an Opportunity Attack window for each eligible reactor not named on the move. The window holds the `Move` request, and its answer fills the `opportunity` list or the `declined` list. A hit by an attack roll opens a window for a reaction with a hit trigger, such as Shield or Parry, and a leveled spell cast opens one for a reaction with the `spell_cast` trigger, such as Counterspell (ADR 0019).
  Amended by ADR 0016: legendary actions are declared on the end-turn with `bench end-turn --legendary` and resolve between the end of one turn and the start of the next. The engine opens no prompt for them. `digest.legendary` lists who may act. Ticket 047 decided against a held end-turn prompt for legendary actions (ADR 0018).
- An extra action a modifier grants (Haste, ADR 0005) is its own whole action: `bench action ... --extra` or `bench disengage ... --extra` spends it instead of the action, and the engine checks it against the modifier's listed uses. The flag is stored with the command, and histories without it replay as before.
- `bench undo` reverts one command and logs the reversal alongside the original entry. Larger corrections are overrides with a reason.
- `bench roll <expression> --reason <text>` logs rolls that fall outside the rules, such as an unmodeled ability's table. These rolls are labeled agent judgment.
- A later `bench auto-turn` that asks the batch tactics policy to play a monster's turn can call the same step function without changing this contract.
