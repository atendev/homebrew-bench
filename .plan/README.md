# Plan layout

This folder holds the project's Wayfinder maps. Commit it. It is the record of why decisions were made.

```
.plan/
  README.md              this file
  TICKET.template.md     copy this to start a ticket
  maps/<slug>/map.md     one map per effort
  maps/<slug>/tickets/   that map's tickets, open and closed
  reports/               working reports from ticket sessions
  archive/               finished maps
  closed/                tickets from before maps had their own folders
  tickets/               empty, left from the same older layout
```

## Rules

- Load the one `map.md` and the one ticket being worked. Never read the whole folder.
- Resolve one ticket per session. Research tickets are the exception.
- Name tickets `NNN-short-slug.md` with a three digit number. Numbers are per map: a new map starts at 001. The next number is the highest number in that map's `tickets/`, plus one.
- A ticket is on the frontier when its status is open, every ticket in `blocked_by` is closed, and `claimed` is false.

## Ticket types

- `research` gathers an outside fact. Mode is AFK, so a subagent can do it.
- `prototype` is a cheap, rough artifact to react to. Mode is HITL.
- `grilling` is a conversation with the user. This is the default. Mode is HITL.
- `task` is manual work needed before a decision, such as signing up for a service. Mode is HITL or AFK.

## Claiming and closing a ticket

1. Set `claimed: true` in the ticket.
2. Resolve it.
3. Fill in the Resolution section.
4. Set `status: closed` and `claimed: false`. The file stays in the map's `tickets/`.
5. Add one line to Decisions so far in `map.md`, linking the ticket.
6. Update Frontier in `map.md`.
7. Create any tickets the decision surfaced. Move fog from Not yet specified into a ticket once the question can be stated sharply.
