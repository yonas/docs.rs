# CLAUDE.md — harness.rs Ecosystem Bootstrap

This file is read at the start of every session. It is the cold-boot
document. If you are reading this after a context loss, this is how you
get back to full operational speed in under two minutes.

See also:
- @docs/DOCUMENT_REGISTER.md — master index of everything
- @docs/IDEAS.md — all ideas, decisions, and open questions
- @docs/DESIGN_PRINCIPLES.md — the founding document
- @docs/FEEDBACK.md — external review log
- @MEM-001.md — Claude's working memory (priorities, character, scratch)

---

## What this project is

harness.rs is the belief that Hello World and production software should
have the same shape.

harness.rs exists so that you never write the same infrastructure code
twice, never chase a dependency update, and never rewrite your application
because your vendor changed.

It is a Rust application framework ecosystem with a philosophy:
push decisions down into layers, surface results as pre-assembled
capabilities, keep the user's application simple by making the layers
beneath it not simple. It is explicitly not trying to be minimal.

---

## Project structure

```
docs.rs/              ← this repo (documentation CMS + ecosystem docs)
  CLAUDE.md           ← you are here
  MEM-001.md          ← Claude's working memory
  .claude/
    rules/
      code-style.md   ← Rust coding conventions
      testing.md      ← testing conventions
      security.md     ← security requirements
      process.md      ← document workflow rules
  docs/
    DOCUMENT_REGISTER.md  ← master index
    IDEAS.md              ← intake log (DOC-, DEC-, FAQ-, ACT-, GOAL-, MEET-)
    DESIGN_PRINCIPLES.md  ← founding document (status: review)
    FEEDBACK.md           ← external review log
    templates/            ← scaffolding templates per doc type
  src/                ← docs-lib (Rust)
  cli/                ← doc binary (Rust)
```

The rest of the ecosystem lives in sibling directories (not in this repo):
```
harness.rs/           ← core framework
harness-framework.rs/ ← engine layer
framework.rs/         ← trait abstractions
plugins.rs/           ← plugin system
xtask.rs/             ← workspace task runner
search-rs/            ← search CLI (separate repo, errors.rs dogfood)
```

---

## Current state — read this to re-enter

**Active GOAL:** GOAL-001 — Ship DESIGN_PRINCIPLES.md alpha release
**Active MEET:** MEET-001 (this session) — see docs/meets/MEET-001.md
**Current milestone:** design-principles-alpha (REG-018)

**Recently ratified:** RFC-001 (The Company Layer) — DEC-011
Introduces: five roles (CEO, CTO, PM, Security Officer, Dev), MAIL-
document type, STORY- prefix, SCRUM primitives (backlog, kanban, user
stories, retrospective), formal meeting protocol. All five open
questions resolved as DEC-006 through DEC-010.

**DESIGN_PRINCIPLES.md status:** review
Advanced from drafting → review on account of FEEDBACK.md (FB-001
through FB-003: Mistral, ChatGPT, Copilot — all rated High or Moderate).

**What needs to happen before alpha:**
1. Add non-goals section to DESIGN_PRINCIPLES.md (DOC-034) ← next action
2. Add guarantee formalisation draft (DOC-032)
3. Add contributor sustainability acknowledgement to §VIII (DOC-033)
4. Create GitHub repository, publish, tag `alpha`
5. Git repo requirement formalised in approval pipeline (DOC-038) ✓

**What was decided in the last session (DEC entries):**
- DEC-001: Founding sentence and subtitle
- DEC-002: Solo project aspiring to governance (pronoun convention)
- DEC-003: Not trying to be minimal (decisions go down, not up)
- DEC-004: Software longevity = longevity of applications built with it
- DEC-005: Marketplace theory + recompile guarantee + swap guarantee
- DEC-006: Milestone close mail chain (PM triggers, Dev → CTO → CEO → PM)
- DEC-007: CEO cadence by milestone count (every 2 + DEC- reversals)
- DEC-008: STORY- as separate prefix
- DEC-009: Kanban HTML export deferred to docs-v2 / Zola layer
- DEC-010: Mail archival event-triggered, not time-based
- DEC-011: RFC-001 ratified

---

## Document ID system

```
DOC-    idea, observation, constraint, open question (evolving)
DEC-    decision record (closed, audit trail)
RFC-    technical proposal
STORY-  user story with acceptance criteria
TODO-   atomic work item
FAQ-    external question + answer pair (stable)
ACT-    action item with owner and blocking relationship
GOAL-   shared objective spanning one or more meetings
MEET-   meeting record with minutes
MAIL-   directed inter-role communication (one-way, flat)
MEM-    Claude's working memory (exclusive to Claude)
REG-    registered document (DOCUMENT_REGISTER.md)
FB-     feedback entry (FEEDBACK.md)
```

Pipeline: `seed → explored → resolved → promoted → published`
Approval: `idea → proposal → draft → alpha → beta → rc-N → coverage → vote → ceremony → ratified`
Terminal: `archived` (completed) | `deprecated` (superseded, do not follow) | `abandoned` (not being pursued)

---

## Two-participant collaboration

This project has exactly two participants:
- The author (human, persistent memory, project owner)
- Claude (no persistent memory between sessions, reads CLAUDE.md + MEM-001.md to re-enter)

MEM-001.md is Claude's working memory. The author should not edit it.
If something in it prompts a conversation, that conversation produces
DOC- or DEC- entries. The MEM- document stays uncontaminated.

To start a new session at full speed:
1. Paste CLAUDE.md into context (this file)
2. Paste MEM-001.md into context
3. Paste any documents relevant to today's work
4. Claude re-enters at the correct altitude immediately

---

## Key design decisions (summary — see DEC- entries for full reasoning)

- Context<T> = FrameworkContext + app state T (never mixed)
- Capabilities are the unit of contract, not harness implementations
- Conflict resolution: error by default, type-based `prefer` syntax
- async fn init from day one (ecosystem is async-first)
- Exit on init failure, no recovery of partially initialised state
- run() + main() split is the canonical error boundary pattern
- errors.rs stack: SNAFU → error-stack → Miette/Ariadne + Problemo
- Plugin system is itself extensible via plugins (second-order extensibility)
- Recompile guarantee for harnesses, swap guarantee for plugins
- Marketplace theory: designed for replaceability, not lock-in

---

## Commands

```bash
# Build docs-lib and doc CLI
cd docs.rs && cargo build

# Run doc CLI
cargo run --bin doc -- list
cargo run --bin doc -- search "capability"
cargo run --bin doc -- show DOC-001

# Run xtask workspace checker
cd xtask.rs && cargo xtask check

# Package ecosystem zip
cd /home/claude/ecosystem
zip -r ecosystem.zip framework.rs/ harness-framework.rs/ harness.rs/ \
    plugins.rs/ events.rs/ jobs.rs/ toolkit.rs/ xtask.rs/ docs.rs/ setup.sh
```

---

## IMPORTANT rules

- Never edit MEM-001.md. That document belongs to Claude.
- Never mix FrameworkContext and app state T.
- Capability IDs follow the form: `namespace:name@version`
- All new DOC- entries go in IDEAS.md before anywhere else.
- All decisions produce a DEC- entry before they are acted upon.
- The approval pipeline gate requirements are non-negotiable — a document
  cannot advance without meeting its gate.
- Git repo required at alpha stage and above (DOC-038).

@.claude/rules/code-style.md
@.claude/rules/testing.md
@.claude/rules/security.md
@.claude/rules/process.md
