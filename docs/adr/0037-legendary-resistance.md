# Legendary Resistance

A monster with Legendary Resistance may turn a failed saving throw into a success a few times a day. Ticket 188 decided how the engine asks, when batch spends, and what the attacker's planner makes of it.

## Decisions

- **The window.** A failed save by a holder with a use left opens a resistance window inside the save, before the failed-save trigger, save immunity, the failure list and the damage. It uses the held request of ADR 0018, so the dice up to the window are the same whichever way it is answered. Every failed save counts, automatic failures, repeat saves, concentration and Counterspell included. Death saves do not.
- **The spend rule.** One predicate, read by the batch decider and the planner. It spends when the failure would remove the creature or stop it acting, when average damage would drop it on a failure and not on a success, or when the value of the failure over the success is at least current Hit Points / (uses left + 1). A repeat save spends only when its group stops the creature acting, counting what completing a save count would land. A concentration save never spends (known bias).
- **The planner credit.** A save the target would spend on is worth its success value plus `p_fail x loss / (uses left + 1)`, so a use still has to be stripped. A counter's chance is divided by `uses left + 1` under the same rule, and a delayed effect that waits on the failed save is worth nothing.
- **Baselines.** A fixture that gains the trait is a fingerprinted input, so its rows go stale by fingerprint. Without the trait no new branch is taken and no die moves, so there is no epoch bump and no vintage step. Lift for save-based removal falls against these monsters on purpose.

## Known limits

- Saves set off by `bench add` (an aura or zone taking in a creature) or `bench override` (an ended concentration) are held like any command's and open the window, from the `AddOverrideWindows` rules vintage on (ticket 224). `bench remove` is held whole, the turn it ends included, from the `RemoveWindows` vintage on (ticket 227). An override that needs a prompt of its own while another is open is refused.
- A zone moment that takes several creatures at once does not tell the first prompt about the later ones.
- Hold-length estimates and zone plans read a holder's save chance as it stands.
