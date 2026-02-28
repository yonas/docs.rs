# COMMANDS.md — Command Registry

**Interface version:** 0.1.0
**Status:** draft
**Last updated:** 2026-02-27

The command interface provides named, reusable procedures that Claude
executes on invocation. Commands are documents — they go through the
approval pipeline, they are versioned, and they are subject to the
deprecation policy (DOC-028).

---

## Interface

Invoke any command by prefixing its name with `\`:

```
\milestone-close
\ls
\show milestone-close
```

**Built-in meta-commands** (always available, not versioned):

| Command              | Description                                      |
|----------------------|--------------------------------------------------|
| `\ls` / `\list`      | List all available commands with descriptions    |
| `\version`           | Show the current interface version               |
| `\show [command]`    | Show full details of a command                   |
| `\help [command]`    | Explain why a command exists and when to use it  |

**Versioning:**
The interface version follows semver. A new command is a minor bump.
A breaking change to an existing command's steps or outputs is a major
bump. A non-breaking refinement (clarified wording, added notes) is a
patch bump. The version returned by `\version` reflects the state of
this file at the start of the current session.

**Discoverability:**
`\ls` lists all commands at `status: ratified` by default.
`\ls --all` includes draft, deprecated, and abandoned commands.
`\ls --tag governance` filters by tag.

**Terminal states (DEC-012):**
- `archived`    — completed its purpose, kept for audit trail
- `deprecated`  — must not be used; requires `superseded-by` field
                  pointing to the replacement command
- `abandoned`   — no longer being pursued

A deprecated command displayed by `\show` always surfaces its
`deprecation-notice` and `superseded-by` fields before the body,
so the reader is immediately directed to the current version.

---

## Command index

| ID      | Invocation          | Status   | Description                          |
|---------|---------------------|----------|--------------------------------------|
| CMD-001 | `milestone-close`   | draft    | Execute the milestone close sequence |
| CMD-002 | `session-open`      | draft    | Open a new MEET- and orient Claude   |
| CMD-003 | `session-close`     | draft    | Close the current MEET- and update MEM-001 |
| CMD-004 | `ceo-assess`        | draft    | Trigger a CEO strategic assessment   |
| CMD-005 | `security-audit`    | draft    | Request a Security Officer audit     |

---

## Commands

---

### [CMD-001] milestone-close

**Invocation:** `\milestone-close` or `\milestone-close [name]`
**Status:** draft
**Version:** 0.1.0
**Tags:** governance, milestone, mail
**Produces:** MAIL- (PM→Dev), MAIL- (PM→CTO), REG- update
**Preconditions:**
- A milestone REG- entry exists with status: open
- All output criteria checkboxes are marked complete

**Description:**
Executes the milestone close sequence defined in DEC-006. Updates the
milestone status, generates the required mail chain, and reports
completion. This command triggers the chain — the CTO report and CEO
assessment happen in response and are not part of this command.

**Steps:**
1. If no milestone name given, ask: "Which milestone are we closing?"
2. Confirm the milestone's REG- entry and verify all output criteria
   are checked. If any are unchecked, report which ones and stop.
3. Update the milestone REG- entry: `status: closed`, add close date.
4. Assign the next available MAIL- ID (check COMMANDS.md and IDEAS.md
   for highest current MAIL- number).
5. Generate MAIL- from PM to Software Developer:
   - Subject: "Milestone [name] closed — please file technical debt report"
   - Body: request DEFERRED.md update before CTO review begins
   - Priority: normal
6. Generate MAIL- from PM to CTO:
   - Subject: "Milestone [name] closed — milestone report requested"
   - Body: reference DEC-006, note Dev debt report is incoming
   - Priority: normal
7. Append both MAIL- items to docs/mail/ (or note them for the author
   to file if file creation is not in scope for this session).
8. Report: "Milestone [name] closed. MAIL-XXX sent to Dev, MAIL-YYY
   sent to CTO. Awaiting debt report and milestone review."

**Notes:**
The CTO then sends MAIL- to CEO with findings. The CEO sends strategic
assessment to PM. The PM closes the chain by updating the REG- entry
with `status: assessed`. These steps are triggered by the recipients,
not by this command.

**Invokes:** —
**Invoked by:** PM role, author

---

### [CMD-002] session-open

**Invocation:** `\session-open` or `\session-open [goal-id]`
**Status:** draft
**Version:** 0.1.0
**Tags:** meeting, orientation, process
**Produces:** MEET- entry (new), orientation report
**Preconditions:**
- CLAUDE.md is in context
- MEM-001.md is in context

**Description:**
Opens a new MEET- for the current session, orients Claude against the
active GOAL, and reports the first action to take. Run this at the
start of any session that will make progress on a GOAL.

**Steps:**
1. Read CLAUDE.md current state section.
2. Read MEM-001.md #orientation section.
3. If a GOAL-ID is given, confirm it matches the active GOAL. If not
   given, use the active GOAL from CLAUDE.md.
4. Assign the next available MEET- ID.
5. Open the MEET- entry with: date (today), GOAL reference, status:
   open, participants, and a blank agenda.
6. Report orientation summary:
   - Active GOAL and its current completion percentage
   - Last decisions made (from MEM-001 or CLAUDE.md)
   - First action to take this session
   - Any open ACT- items or unread MAIL- in relevant inboxes
7. Ask: "Shall we proceed with [first action], or do you have a
   different agenda for today?"

**Notes:**
The agenda is confirmed with the author before work begins. Do not
assume the first action from MEM-001 is still the priority — the
author may have new information or a changed priority since the last
session.

**Invokes:** —
**Invoked by:** Author at session start

---

### [CMD-003] session-close

**Invocation:** `\session-close`
**Status:** draft
**Version:** 0.1.0
**Tags:** meeting, process
**Produces:** MEET- entry (completed), MEM-001 update
**Preconditions:**
- A MEET- entry is open for this session

**Description:**
Closes the current MEET-, writes the Summary section, and updates
MEM-001.md #orientation. Run this at the end of any session that
opened with `\session-open` or has an open MEET-.

**Steps:**
1. Write the MEET- Body from the session's work (decisions, documents
   touched, emergent items).
2. Write Decisions Made — list every DEC- produced this session.
3. Write Documents Produced or Advanced — every file touched.
4. Write Open Items — every unresolved or deferred item with owner
   and target MEET-.
5. Write Conclusion — what did this session accomplish? Three
   questions: what went well, what went poorly, what to do differently.
6. Write Summary — for the next session's cold boot. Where are we,
   what was just decided, what is the first action to take?
7. Mark MEET- status: closed.
8. Update MEM-001.md #orientation: current GOAL status, last decisions,
   first action for next session.
9. Update MEM-001.md #priority if priorities shifted this session.
10. Report: "Session closed. MEET-XXX recorded. MEM-001 updated.
    Next action: [first action from Summary]."

**Invokes:** —
**Invoked by:** Author at session end

---

### [CMD-004] ceo-assess

**Invocation:** `\ceo-assess` or `\ceo-assess [trigger]`
**Status:** draft
**Version:** 0.1.0
**Tags:** governance, ceo, milestone
**Produces:** MEET- (type: retrospective, CEO as author)
**Preconditions:**
- Either: two milestones have closed since the last CEO assessment
- Or: a DEC- reversal has occurred since the last CEO assessment
- Or: the PM has flagged strategic drift

**Description:**
Triggers a CEO strategic assessment. The CEO writes a one-page
assessment answering: does the project's current state still serve
the founding sentence? Defined in DEC-007.

**Steps:**
1. Confirm the trigger (two milestones / DEC- reversal / PM flag).
   If invoked without a trigger and conditions are not met, report
   which condition is unmet and stop.
2. Open a MEET- with type: retrospective, participant: CEO.
3. Write the CEO assessment addressing:
   a. Does the current direction still serve the founding sentence?
      ("harness.rs is the belief that Hello World and production
      software should have the same shape.")
   b. Is there evidence of scope creep, feature pressure, or drift
      from stated non-goals?
   c. Are the recompile and swap guarantees still being honoured by
      recent decisions?
   d. One-sentence verdict: ON TRACK / CONCERNS / OFF TRACK
4. Generate MAIL- from CEO to PM with the assessment and verdict.
5. If verdict is CONCERNS or OFF TRACK, generate ACT- addressed to
   the author with the specific concern and a proposed corrective.
6. Close the MEET-.
7. Report: "CEO assessment complete. Verdict: [verdict]. MAIL-XXX
   sent to PM."

**Invokes:** —
**Invoked by:** PM role (routine), author (ad hoc)

---

### [CMD-005] security-audit

**Invocation:** `\security-audit [scope]`
**Status:** draft
**Version:** 0.1.0
**Tags:** governance, security, audit
**Produces:** MEET- (type: review, Security Officer as author), MAIL-
**Preconditions:**
- A scope is provided (e.g. "plugin-abi", "capability-permissions",
  "signing-infrastructure", or "full")

**Description:**
Triggers a Security Officer audit of the specified scope. Reviews
relevant DEC- entries, DOC- entries, and code for compliance with
.claude/rules/security.md. Produces findings and required actions.

**Steps:**
1. Confirm scope. If scope is "full", cover all areas in security.md.
2. Open a MEET- with type: review, participant: Security Officer.
3. For each area in scope, review:
   - Relevant DEC- entries for security implications
   - Open DOC- entries that touch the area (DOC-035 especially)
   - .claude/rules/security.md for current requirements
   - Any open MAIL- items in the Security Officer inbox
4. Write findings: compliant items, non-compliant items, open risks.
5. For each non-compliant item or open risk, generate an ACT- with
   owner and severity.
6. Generate MAIL- from Security Officer to CTO with findings summary.
7. If any finding is severity: critical, also generate MAIL- to PM
   and mark ACT- as urgency: high.
8. Close the MEET-.
9. Report: "Security audit complete. [N] findings. MAIL-XXX sent
   to CTO."

**Invokes:** —
**Invoked by:** Security Officer, CTO (after plugin/capability changes),
               author (ad hoc)
