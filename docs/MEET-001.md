# [MEET-001] — Foundation session: document system, design principles, alpha prep

**Date:** 2026-02-27
**Goal:** GOAL-001 — Ship DESIGN_PRINCIPLES.md alpha release
**Status:** closed
**Participants:** Author, Claude (Sonnet 4.6)
**Session type:** working

---

## Agenda

- [x] Introduce ACT- and FAQ- document types
- [x] Introduce milestones as a first-class concept
- [x] Answer the four open questions in DOC-014 (ACT-001)
- [x] Write DESIGN_PRINCIPLES.md
- [x] Process external feedback (FEEDBACK.md)
- [x] Advance DESIGN_PRINCIPLES.md drafting → review
- [x] Record DEC-005 (marketplace theory, 100-year guarantee)
- [x] Introduce MEET-, GOAL-, MEM- document types
- [x] Create CLAUDE.md and .claude/rules/ scaffold
- [x] [E] RFC-001 — company layer, roles, mail, SCRUM
- [x] [E] Ratify RFC-001 (DEC-006 through DEC-011)
- [x] [E] CMD- document type and \command interface
- [x] [E] COMMANDS.md with CMD-001 through CMD-005
- [x] [E] Terminal states: deprecated, archived, abandoned (DEC-012)
- [x] [E] DOC-040 — session authentication via public key cryptography
- [ ] [D] Three edits to DESIGN_PRINCIPLES.md → MEET-002
- [ ] [D] Create GitHub repository and tag alpha → MEET-002

---

## Participants

**Author** — project owner, all final decisions.
**Claude** — Sonnet 4.6. No persistent memory between sessions.

External sources quoted this session:
- Mistral (FB-001), ChatGPT (FB-002), GitHub Copilot (FB-003)
- builder.io CLAUDE.md guide (fetched live)

---

## Introduction

This session was scoped as a working session to answer four preface
questions and write DESIGN_PRINCIPLES.md. It became the foundation
session for the entire governance system. Every major structural element
of the project — the document types, the company layer, the command
interface, the cold-boot infrastructure — was introduced or ratified
here. The scope expanded naturally from each decision: the document
needed a company to govern it, the company needed a protocol, the
protocol needed commands, the commands needed a lifecycle. Each addition
was load-bearing for what followed.

---

## Body

### New document types introduced this session

ACT-, FAQ-, milestones, GOAL-, MEET-, MEM-, MAIL-, STORY-, CMD-, FB-.
See DEC-008 and DEC-012 for the full updated prefix table and terminal
states (deprecated, archived, abandoned).

### ACT-001 closed — four preface questions answered

DEC-001 through DEC-004 resolved the founding sentence and subtitle,
voice convention, non-minimal stance, and definition of software
longevity. DEC-005 added the marketplace theory and 100-year guarantee
with the recompile and swap covenants.

### DESIGN_PRINCIPLES.md written and advanced to review

Ten sections. Founding sentence as first lines. Quorum ceremony text
from DOC-031 reproduced verbatim in §VIII. Closing note on what to do
when a principle turns out wrong. Advanced drafting → review on account
of FEEDBACK.md. Three confirmed gaps remain before alpha: non-goals
section (DOC-034), guarantee formalisation draft (DOC-032), contributor
sustainability acknowledgement (DOC-033).

### RFC-001 ratified

All five open questions resolved as DEC-006 through DEC-010. Company
layer now in effect: five roles (CEO, CTO, PM, Security Officer, Dev),
MAIL- document type with .meta threading, STORY- prefix, SCRUM
primitives selectively adopted, formal meeting protocol. DEC-011
records ratification.

### COMMANDS.md created at interface version 0.1.0

Five commands registered at draft status: milestone-close,
session-open, session-close, ceo-assess, security-audit. Built-in
meta-commands: \ls, \version, \show, \help.

### Terminal states added (DEC-012)

deprecated (do not follow, superseded-by required), archived
(completed, audit trail), abandoned (not being pursued). Consistent
across COMMANDS.md, process.md, and CLAUDE.md.

### DOC-040 recorded

Session authentication via minisign public key cryptography. Honest
analysis of the trust anchor problem — protocol adds friction against
casual impersonation but not against context substitution. Genuine
value in document integrity anchored to the GitHub repository rather
than session context. Directly relevant to ceremony.toml signatures.

---

## Decisions made

- **DEC-001** — Founding sentence and subtitle
- **DEC-002** — Solo project aspiring to governance, pronoun convention
- **DEC-003** — Not trying to be minimal
- **DEC-004** — Software longevity = applications built with it
- **DEC-005** — Marketplace theory + recompile + swap guarantees
- **DEC-006** — Milestone close mail chain
- **DEC-007** — CEO cadence by milestone count
- **DEC-008** — STORY- as separate prefix
- **DEC-009** — Kanban HTML export deferred to docs-v2
- **DEC-010** — Mail archival event-triggered, not time-based
- **DEC-011** — RFC-001 ratified
- **DEC-012** — Terminal states: deprecated, archived, abandoned

---

## Documents produced or advanced

| Document | Action | New status |
|----------|--------|------------|
| REG-005 DESIGN_PRINCIPLES.md | written + advanced | review |
| REG-006 docs.rs CLI | planned features updated | living |
| REG-017 FEEDBACK.md | created | living |
| REG-018 Milestone: design-principles-alpha | created | open |
| REG-019 GOAL-001.md | created | open |
| REG-020 MEET-001.md | created | closed |
| REG-021 CLAUDE.md | created | living |
| REG-022 MEM-001.md | created | living |
| REG-023 MEET-template.md | created | living |
| REG-024 .claude/rules/ | created | living |
| REG-025 RFC-001 | created + ratified | ratified |
| REG-026 COMMANDS.md | created | draft |
| IDEAS.md | DOC-032 through DOC-041 added | living |
| IDEAS.md | DEC-001 through DEC-012 added | living |
| IDEAS.md | ACT-001 closed | living |

---

## Open items

- [ ] **DOC-034** — Non-goals section → DESIGN_PRINCIPLES.md
      Owner: Claude — Target: MEET-002
- [ ] **DOC-032** — Guarantee formalisation draft → §I
      Owner: Claude — Target: MEET-002
- [ ] **DOC-033** — Contributor sustainability → §VIII
      Owner: Claude — Target: MEET-002
- [ ] **GOAL-001 alpha** — GitHub repository, publish, tag alpha
      Owner: Author — Target: MEET-002
- [ ] **COMMANDS.md** — Advance CMD-001 through CMD-005 to ratified
      after first real usage confirms steps — Target: MEET-003
- [ ] **\help vs \show** — Decide if distinct or aliases
      Owner: Author — Target: MEET-002 or when relevant

---

## Conclusion

**What went well:** The session produced a complete, internally
consistent governance system in a single sitting. Every addition
was structurally necessary — nothing was added for its own sake.
The DEC- entries are tight and traceable. The founding document
exists and has survived external review. The cold-boot infrastructure
means future sessions start at full altitude.

**What went poorly:** The session was long and the scope was wide.
MEET-001 was written and marked closed mid-session, then the session
continued for hours. Future sessions should be scoped more narrowly
— one or two agenda items — so minutes can be written accurately at
actual close rather than reconstructed.

**What to do differently:** Open with `\session-open` explicitly.
Close with `\session-close` explicitly. Do not write the MEET- entry
until the session is genuinely ending. The commands exist for exactly
this reason.

---

## Summary

**Current GOAL:** GOAL-001 — Ship DESIGN_PRINCIPLES.md alpha release
**GOAL status:** 70% — governance system complete, three document
edits remain, GitHub repository not yet created

**Last decisions:** DEC-012 (terminal states: deprecated / archived /
abandoned — consistent across all governance documents)

**Next action:** Open MEET-002 with `\session-open`. Make three edits
to DESIGN_PRINCIPLES.md in order: (1) non-goals section per DOC-034,
(2) guarantee formalisation draft in §I per DOC-032, (3) contributor
sustainability paragraph in §VIII per DOC-033. Then hand off to author
for GitHub repository creation.

**Blocking:** GitHub repository requires author action. Nothing blocks
the three document edits — they can begin immediately in MEET-002.
