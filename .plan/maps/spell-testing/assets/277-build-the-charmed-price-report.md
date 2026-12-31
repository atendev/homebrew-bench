# Decision report: Build the Charmed price

Ticket: [277](../tickets/277-build-the-charmed-price.md). Run as a child of wayfinder-master; no question went to the user.

## Decisions

| Question | Options | Choice | Who |
|---|---|---|---|
| Gate the price on the `CharmerBan` rules vintage? | gate; don't | Don't. 274 says only batch calls the planner, which runs the current rules. The threat, attack share and concentration readers use `engine::charmers`, which is gated anyway | builder |
| Older tests that assumed 0.5 for a charm that damage ends | change the expected value; change the setup | Change the setup so each test still checks its own point | builder |
| Curve generator reran current rows too | stop; keep | Keep. It runs whole monsters, and no outcome moved | builder |
| Version | patch; none | 0.1.147 to 0.1.148, as earlier feature tickets did | builder |

## Audit

Round 1: approved. Claude (claude-opus-5-6) scored it 8. Gemini was skipped (weekly quota used up) and so was GPT (17 Copilot credits left), so one seat judged this. No blocking problem. Two minor ones, both fixed: a test for the second round while others stand, and the one spell panel value that moved. None declined.

The ticket names `code-review`; the council stood in for it.
