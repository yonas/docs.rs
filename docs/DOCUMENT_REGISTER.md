# DOCUMENT_REGISTER.md — Master Document Index

Every document in the ecosystem is registered here. This is the navigation
tool — clean, structured, authoritative. Hand this to a new contributor on
day one.

**Document statuses:** `planned → drafting → review → approved → living | archived`

**ID prefixes in use:**
- `DOC-` — ideas, observations, constraints, open questions (evolving)
- `DEC-` — decision records
- `RFC-` — technical proposals
- `TODO-` — atomic work items
- `FAQ-` — external question + answer pairs (stable)
- `ACT-` — action items with an owner and blocking relationship
- `REG-` — this register

**Milestones:**
- `harness-step-5` — harness.rs Context<T> implementation ✓ complete
- `docs-v1`         — docs.rs CLI Layer 1 (search, edit, new, status)
- `docs-v2`         — docs.rs Layer 2 (workflow, ceremony, discussions, git)
- `design-principles-v1` — DESIGN_PRINCIPLES.md first published draft

---

## [REG-001] DOCUMENT_REGISTER.md
Status: living
Purpose: Master index of all project documents.
Location: docs.rs/docs/DOCUMENT_REGISTER.md
Last updated: 2026-02-26

---

## [REG-002] IDEAS.md
Status: living
Purpose: Intake log. Every raw idea, observation, and open question.
         Organised into: Actions, Near Term, Horizon, FAQ.
Location: docs.rs/docs/IDEAS.md
Last updated: 2026-02-26

Open ACT items: ACT-001
Near Term (active): DOC-002 through DOC-022, DOC-024, DOC-025, DOC-028, DOC-029, DOC-031
Horizon: DOC-001, DOC-014, DOC-021, DOC-023, DOC-026, DOC-027, DOC-030
FAQ: FAQ-001 through FAQ-007

---

## [REG-003] HARNESS_CONTEXT_DESIGN.md
Status: approved
Purpose: Technical design for Context<T> / FrameworkContext split.
         Approved after three rounds of external review.
Location: harness.rs/DESIGN.md
Milestone: harness-step-5 ✓
Feeds from: DOC-002 through DOC-010
Last updated: 2026-02-26

Key decisions:
- Context<T> = FrameworkContext (framework) + T (application)
- CapabilityOutput trait links Rust types to CapabilityId
- Conflict resolution: error by default, type-based prefer syntax
- async fn init from day one
- Exit on failure, no recovery of T
- ConflictError via errors.rs stack (SNAFU + Miette + Problemo)

---

## [REG-004] TODO.md
Status: living
Purpose: Ecosystem progress tracker. Repo tables, capability tables,
         plugin backend tables, scaffolding status.
Location: outputs/TODO.md (to be moved to docs.rs/docs/TODO.md)
Last updated: 2026-02-26

---

## [REG-005] DESIGN_PRINCIPLES.md
Status: alpha
Purpose: Founding document. Design philosophy, principles, and vision.
         Rust design philosophy + RFC series + manifesto.
         Intended to age well — still true in ten years.
Location: docs.rs/docs/DESIGN_PRINCIPLES.md
Milestone: design-principles-v1
Feeds from: DOC-001, DOC-002, DOC-003, DOC-009, DOC-014, DOC-016,
            DOC-017, DOC-019, DOC-020, DOC-021, DOC-023, DOC-025,
            DOC-028, DOC-029, DOC-031, DOC-032, DOC-033, DOC-034
Last updated: 2026-02-27

Status history:
- drafting → review: FEEDBACK.md (FB-001 through FB-003)
- review → alpha: MEET-002 — three edits completed:
    Non-goals section (DOC-034), guarantee formalisation draft (DOC-032),
    contributor sustainability paragraph in §VIII (DOC-033)

Alpha gate met: associated code exists (docs.rs CLI, REG-006) and git
repository required (DOC-038) — pending author action to publish.

Confirmed sections:
  1.  Preface
  2.  Software Longevity
  3.  Separation of Concerns
  4.  Boot-time Correctness
  5.  High-Fidelity Diagnostics
  6.  The Living Specification
  7.  The Error Boundary
  8.  Refactoring-Proof Documentation
  9.  Lifecycle and Deprecation
  10. Governance and Ceremony

Blocked on: ACT-001 — four open questions in DOC-014 must be answered
before the Preface can be written. Nothing else in this document is
blocked; sections 2–10 can be drafted while ACT-001 is open.

The quorum ceremony text (DOC-031) appears word-for-word in section 10.

---

## [REG-006] docs.rs CLI
Status: living
Purpose: Documentation CMS. Plain Markdown + TOML frontmatter.
         Structured query layer over search-rs. No database.
Location: docs.rs/ (ecosystem repo)
Milestone: docs-v1 (current), docs-v2 (planned)
Feeds from: DOC-013, DOC-017, DOC-018, DOC-022
Last updated: 2026-02-26

Implemented (docs-v1):
- docs-lib: Document, Frontmatter, DocumentIndex, Query, DocsError
- doc binary: list, search, show, edit, new, status
- run()+main() boundary pattern
- --json output, DOCS_DIR env var

Planned (docs-v1 remaining):
- TODO-XXX document type with auto-linting (DOC-022)
- doc milestone command
- ACT-XXX document type
- FAQ-XXX document type

Planned (docs-v2, from DOC-021):
- doc workflow — advance through approval stages
- doc ceremony — verify and record ceremony.toml
- doc discuss — attach discussions to any document
- Auto git commit after doc edit, conventional commits
- Template scaffolding per ID kind
- PR tracking via pr_url frontmatter field

search-rs integration: named seam in Query::run() for KrepEngine.

Layer 2: Zola static site over same Markdown files.
Layer 3: Rebuilt using harness.rs — first production application.

---

## [REG-007] errors.rs
Status: living
Purpose: Three-layer diagnostic engine.
         SNAFU → error-stack → Miette/Ariadne + Problemo (RFC 7807).
Location: https://github.com/yonasBSD/errors.rs
Feeds from: DOC-009
Last updated: (external — track independently)

Production usage:
- search-rs — LibReport, ReportExt, rootcause, SNAFU (validated)
- docs.rs — DocsError, same pattern
- harness-framework.rs — migration pending (DEFERRED.md)

---

## [REG-008] DEFERRED.md files
Status: living
Purpose: Intentional technical debt. One per repo.
Location: harness-framework.rs/DEFERRED.md, xtask.rs/DEFERRED.md
Last updated: 2026-02-26

Active deferrals (harness-framework.rs):
- Sub-crate split
- HarnessError migration to errors.rs
- Capability validator ConflictError
- Frozen context type enforcement
- Parallel init

---

## [REG-009] xtask.rs
Status: living
Purpose: Workspace task runner with live TUI. Workspace members only.
Location: xtask.rs/ (ecosystem repo)
Feeds from: DOC-011
Last updated: 2026-02-26

---

## [REG-010] harness.rs Step 5 implementation
Status: living
Purpose: Core harness implementations using approved Context<T> design.
Location: harness.rs/ (ecosystem repo)
Milestone: harness-step-5 ✓
Feeds from: REG-003
Last updated: 2026-02-26

Implemented:
- CliHarness + ParsedCli
- ConfigHarness<C> + LoadedConfig<C>
- TracingHarness + LoggingReady
- TimeoutPlugin
- harness_app! macro (Default and explicit state forms)
- examples/hello

---

## [REG-011] search-rs
Status: living
Purpose: High-performance search CLI. KrepEngine + Pomsky + mmap +
         parallel traversal.
Location: (separate repo)
Feeds from: DOC-017, DOC-018, DOC-019, DOC-020
Last updated: (track independently)

Ecosystem role:
- First production validation of errors.rs
- Pending: docs.rs search backend (named seam in Query::run)
- Module skeleton → ecosystem convention (DOC-019)
- run()+main() pattern → canonical (DOC-020)

---

## [REG-012] DESIGN_PRINCIPLES.md — Governance and Ceremony (§10)
Status: planned
Purpose: Permanent home for the quorum ceremony text from DOC-031,
         word-for-word, as a citable record in the founding document.
Location: docs.rs/docs/DESIGN_PRINCIPLES.md § Governance and Ceremony
Milestone: design-principles-v1
Feeds from: DOC-031
Last updated: —

This section is registered separately because the quorum ceremony text
is intended to be quoted and cited in long-lived technical documents.
Its location must be stable and findable independent of the full document.

---

## [REG-013] Milestone: harness-step-5
Status: complete
Purpose: harness.rs Context<T) implementation — two-context design,
         capability graph, async init, core harnesses, harness_app! macro.
Completed: 2026-02-26

Closed items: DOC-002, DOC-003, DOC-004, DOC-005, DOC-006, DOC-007,
              DOC-008, DOC-010, REG-003, REG-010

---

## [REG-014] Milestone: docs-v1
Status: open
Purpose: docs.rs CLI Layer 1 — search, edit, new, status, all document
         types (DOC, REG, RFC, DEC, TODO, ACT, FAQ), milestone command.
Target: 2026-Q1

Must close before complete:
- DOC-022 (TODO type) — seed
- ACT, FAQ, milestone support in CLI — not yet tracked as DOC entries
- doc milestone command implemented in REG-006

---

## [REG-015] Milestone: design-principles-v1
Status: open
Purpose: DESIGN_PRINCIPLES.md first published draft. The founding document.
Target: 2026-Q2

Must close before complete:
- ACT-001 ✓ closed — DEC-001 through DEC-004 recorded
- DOC-014 status: promoted
- REG-005 status: review
- DOC-031 status: promoted (quorum ceremony section written)
- DOC-016, DOC-020, DOC-025, DOC-028, DOC-029 status: promoted

All sections including the Preface are now unblocked.

---

## [REG-016] Milestone: docs-v2
Status: planned
Purpose: docs.rs Layer 2 — workflow engine, ceremony verification,
         discussions, issue queue, git integration, Zola site.
Target: 2026-Q3

Depends on: REG-014 complete, DOC-021 explored → promoted

---

## [REG-017] FEEDBACK.md — External review log
Status: living
Purpose: Structured log of external feedback on design documents.
         Each entry is dated, rated, and indexed. Recurring themes
         promoted to DOC- entries. Positive validation noted in context.
Location: docs.rs/docs/FEEDBACK.md
Last updated: 2026-02-27

Entries:
- FB-001: Mistral — High rating. Key contribution: tagging taxonomy,
          pipeline clarity, `cargo harness check` suggestion.
- FB-002: ChatGPT — High rating. Key contribution: guarantee formalisation
          (DOC-032), non-goals section (DOC-034), contributor sustainability
          (DOC-033), first tactical win framing.
- FB-003: Copilot — Moderate rating. Key contribution: capability versioning
          gap (feeds DOC-032), plugin security model (DOC-035), living spec
          contract for user-modified files (DOC-036), meta as capability
          (DOC-037).
- FB-004: Anthropic/Claude — High rating. Archived (fully actioned).

Confirmed cross-review themes (appeared in 2+ reviews):
- THEME-1: Guarantee formalisation → DOC-032
- THEME-2: Non-goals section → DOC-034
- THEME-3: First tactical win / alpha slice → active work
- THEME-4: Contributor sustainability → DOC-033
- THEME-5: Plugin security model → DOC-035

---

## [REG-018] Milestone: design-principles-alpha
Status: open
Purpose: DESIGN_PRINCIPLES.md advances from review to alpha stage.
         First public release with a GitHub repo and alpha tag.
Target: 2026-Q1
Milestone tag: alpha

Requirements (DOC-021 alpha gate + DOC-038 git requirement):
- Git repository exists and is published (GitHub)
- At least one commit per DEC- entry referenced in the document
- DOC-032 addressed (guarantee formalisation — at minimum a draft)
- DOC-034 addressed (non-goals section added to document)
- DOC-033 acknowledged in §VIII (contributor sustainability named)
- REG-005 status: alpha
- Repository tagged: `alpha`

Note: Tests are not yet required at alpha (that is beta gate). The git
repo requirement (DOC-038) applies from alpha onward. The repo may be
sparse at this stage — what matters is that it exists, is public, and
is referenced by the document.

---

## [REG-019] GOAL-001.md — Ship DESIGN_PRINCIPLES.md alpha release
Status: open
Purpose: Shared objective for the alpha release milestone. Defines output
         criteria, tracks meetings, and closes when all criteria are met.
Location: docs.rs/docs/GOAL-001.md
Milestone: design-principles-alpha (REG-018)
Last updated: 2026-02-27

---

## [REG-020] MEET-001.md — Foundation session
Status: closed
Purpose: Minutes for the session that produced the document system,
         DESIGN_PRINCIPLES.md, external feedback processing, DEC-001
         through DEC-005, and the cold-boot infrastructure.
Location: docs.rs/docs/MEET-001.md
Goal: GOAL-001
Last updated: 2026-02-27

---

## [REG-021] CLAUDE.md — Project cold-boot document
Status: living
Purpose: Read at the start of every session. Contains: what the project
         is, current state, document ID system, key decisions, commands,
         and IMPORTANT rules. References .claude/rules/ via @imports.
         Companion to MEM-001.md.
Location: docs.rs/CLAUDE.md
Last updated: 2026-02-27

Cold-boot instructions: paste CLAUDE.md + MEM-001.md into context,
then add any documents relevant to the current session.

---

## [REG-022] MEM-001.md — Claude's working memory
Status: living
Purpose: Claude's exclusive working memory. Not subject to the approval
         pipeline. Contains: orientation (re-entry context), character
         (collaboration observations), priority (ranked current work),
         reflection (honest session assessment), warning (concerns),
         thread (connections worth following).
Location: docs.rs/MEM-001.md
Last updated: 2026-02-27

IMPORTANT: The author does not edit this document. If something in it
prompts a conversation, that conversation produces DOC- or DEC- entries.

---

## [REG-023] MEET template
Status: living
Purpose: Standard template for all MEET- documents. Sections: Agenda,
         Participants, Introduction, Body, Decisions made, Documents
         produced or advanced, Open items, Conclusion, Summary.
         The Summary section is written for the next session's cold boot.
Location: docs.rs/docs/templates/MEET-template.md
Last updated: 2026-02-27

---

## [REG-024] .claude/rules/
Status: living
Purpose: Modular rule files loaded automatically by Claude Code alongside
         CLAUDE.md. Each file owns a distinct domain.
Location: docs.rs/.claude/rules/
Last updated: 2026-02-27

Files:
- code-style.md — Rust edition, naming, error handling, module structure,
                  formatting, async conventions
- testing.md    — test organisation, naming, beta gate rule, coverage,
                  generated file contracts
- security.md   — plugin trust model, capability permissions, secrets,
                  ceremony signatures, dependency hygiene
- process.md    — document workflow, gate requirements, meeting discipline,
                  MEM- rules, DEC- immutability, CLAUDE.md maintenance

---

## [REG-025] RFC-001 — The Company Layer
Status: ratified
Purpose: Formal proposal for roles, MAIL- document type, SCRUM
         integration, and meeting protocol. Ratification required
         before implementation in docs.rs CLI.
Location: docs.rs/docs/RFC-001.md
Milestone: design-principles-alpha (REG-018)
Feeds from: DOC-021, DOC-022, DOC-038
Blocks: MAIL- and STORY- implementation in REG-006
Last updated: 2026-02-27

Open questions: see RFC-001 §Open questions (5 items)
Ratification: author approval + DEC- entries for resolved open questions

---

## [REG-026] COMMANDS.md — Command registry
Status: draft
Purpose: Named reusable procedures invoked by \command syntax.
         Versioned, auditable, composable. Separate from IDEAS.md
         because commands are operational reference, not exploratory.
Location: docs.rs/docs/COMMANDS.md
Interface version: 0.1.0
Last updated: 2026-02-27

Commands registered:
- CMD-001: milestone-close (draft)
- CMD-002: session-open (draft)
- CMD-003: session-close (draft)
- CMD-004: ceo-assess (draft)
- CMD-005: security-audit (draft)

Built-in meta-commands (always available):
\ls / \list, \version, \show [command], \help [command]
