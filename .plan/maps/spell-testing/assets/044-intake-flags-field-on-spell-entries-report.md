# Decision report: Intake flags field on spell entries

The field, checks, fingerprint rule and card lines were decided in the ticket "Intake flags on spell entries". These are the choices made while building, all by the implementer.

| Question | Options | Choice |
|---|---|---|
| `"intake_flags": []` on an SRD entry | refuse the key itself (`Option<Vec>`), or treat empty as absent | Empty is absent. It carries no flag, is never stored, and `Vec` is the field shape the ticket asked for. |
| Extra keys inside one flag | add `deny_unknown_fields` to `IntakeFlag`, or leave the type | Left. The ticket asks for the monster type, and tightening it would change monster parsing. An extra key in a flag is dropped silently. |
| Cast card JSON | text lines only, or also an `intake_flags` field | Both. The card renders text from its own fields. The field is skipped when empty. |
| A note containing a newline | collapse it, or print as stored | Printed as stored, as agent clauses are. |
| `spell-intake.md` still says the field does not exist | edit now, or leave | Left to "Skill: intake flags field", which owns it. The skill keeps writing flags into `notes` until then. |

## Audit

Round 1, auto mode, full council: APPROVE. Seat scores are in the ticket's resolution.

Declined minor problems (claude seat):

- "Every load path" unverified from the diff: the paths are `SpellEffect::parse` (effects-file catalog and the `--spell` loader) and `check_homebrew_list` (saved state and live spec), both unchanged callers of `check_source`.
- Baseline claim unchecked by the seat: `git diff data/` showed only the three `engine_version` lines.

## Evidence

`cargo test`: 681 pass, 1 ignored. Clippy warnings are in code this ticket did not touch.
