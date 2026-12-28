# 226 Build the kill band target choice: decisions

| Question | Options | Choice | By | Audit |
| --- | --- | --- | --- | --- |
| How does the planner know a use reached a kill band? | a second walk over the picks; a flag carried on the planner's value | a flag on the value, so it follows the picked parts | builder | approved |
| How to skip the extra work for uses with no kill band? | pre-score each target; check the ability once | check the ability once (the pre-score used the wrong footing) | builder | both seats raised it in round 1, fixed |
| Does a ward stop a band kill in a Multiattack? | follow the existing kill-bonus rule; never a band kill on a warded target | never | builder | raised in round 1, fixed |
| Does a `dies` nested deeper in a band make a kill band? | yes; no | no, a nested band counts on its own when the target fits it | builder | raised in round 1, fixed |
| Regen | now; ticket 223 | ticket 223 | ticket | |

Declined minor problems: none.
Gate run: `council-audit`. The `gpt` seat was skipped (Copilot credits 17 <= 20). The separate `code-review` named in the ticket was not run.
