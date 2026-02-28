# IDEAS.md — Intake Log

The intake log. Every observation, question, half-formed thought, and design
constraint lands here first with a unique ID. Nothing is too small. Nothing is
too rough.

**Pipeline:** `seed → explored → resolved → promoted → published`

**ID prefixes:**
- `DOC-` — ideas, observations, constraints, open questions (evolving)
- `DEC-` — decision records (what was asked, considered, decided, and why)
- `RFC-` — technical proposals
- `TODO-` — atomic work items, code-level (see DOC-022)
- `FAQ-` — external question + answer pairs (captured, not evolving)
- `ACT-` — action items with an owner and a blocking relationship
- `REG-` — see DOCUMENT_REGISTER.md

---

> **Reading guide**
>
> Items are grouped into tiers:
>
> **Actions** — open ACT- items. These are waiting on someone. Until they
> move, something else is blocked. Read these first.
>
> **Near Term** — concrete, unblocked, implementable in the current ecosystem.
>
> **Horizon** — architecturally important, not yet actionable. These define
> what we believe in and constrain near-term decisions.
>
> **FAQ** — questions fielded from external reviewers, with answers. Stable.
> If an FAQ reveals a design gap it is promoted to a DOC- entry.
>
> An idea does not need to be Near Term to be worth recording precisely.
> Horizon items written clearly today are infrastructure for decisions made
> tomorrow.

---

# Actions

*Open ACT- items are waiting on a specific person. Until they close,
something downstream is blocked. An ACT closes by producing a DEC- entry
or by the blocking condition being resolved another way.*

---

## [ACT-001] Answer the four open questions in DOC-014
Status: closed
Owner: author
Urgency: high
Blocks: REG-005 (DESIGN_PRINCIPLES.md — Preface cannot be written without these)
Raised: 2026-02-26
Closed: 2026-02-26

Resolved by: DEC-001, DEC-002, DEC-003, DEC-004

1. The founding sentence and subtitle → DEC-001
2. Solo project aspiring to governance → DEC-002
3. Not trying to be minimal → DEC-003
4. Longevity of applications built with harness.rs → DEC-004

REG-005 is now unblocked. The Preface can be written.
---

# Near Term

---

## [DOC-002] Two context objects — FrameworkContext and app state T
Status: promoted
Tags: design-principles, harness-rs, architecture, context
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: —
Blocks: REG-003

The framework needs something tight, predictable, and inspectable. The
application needs something open and unencumbered. These are genuinely different
things and should be separated explicitly.

`Context<T>` carries `framework: FrameworkContext` (owned by the framework)
and `app: T` (owned by the application). The framework never reads or writes
`app`. Harnesses communicate through `FrameworkContext`, not through `T`.

Resolved: see HARNESS_CONTEXT_DESIGN.md (REG-003).

---

## [DOC-003] Capability-driven ordering replaces declaration order
Status: promoted
Tags: design-principles, harness-rs, capability-graph, correctness
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-002
Blocks: REG-003

Harnesses declare `provides`, `requires`, and `uses_if_present` capability IDs.
The runtime validates the graph and sorts harnesses topologically before any
`init` runs. Declaration order in `harness_app!` becomes irrelevant.

Transforms a common runtime failure point into a boot-time guarantee.

Resolved: see HARNESS_CONTEXT_DESIGN.md (REG-003).

---

## [DOC-004] CapabilityOutput trait links Rust types to CapabilityId
Status: promoted
Tags: harness-rs, type-safety, capability-graph
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-003
Blocks: REG-003

```rust
pub trait CapabilityOutput: Any + Send + Sync {
    fn id() -> CapabilityId;
}
```

Proposed by external reviewer (round 2). Adopted without modification.

Resolved: implemented in harness-framework.rs/src/harness/mod.rs.

---

## [DOC-005] Conflict resolution — error on conflict, type-based prefer syntax
Status: promoted
Tags: harness-rs, capability-graph, ergonomics
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-003, DOC-004
Blocks: REG-003

```rust
prefer: [AlternativeCliHarness => ParsedCli]
```

Proposed by external reviewer (round 3). Adopted without modification.

Resolved: see HARNESS_CONTEXT_DESIGN.md (REG-003).

---

## [DOC-006] async fn init — not deferred
Status: promoted
Tags: harness-rs, async, correctness
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-002
Blocks: REG-003

`sqlx`, `aws-sdk`, `rdkafka`, and virtually every infrastructure crate in the
Rust ecosystem is async-first. Deferring async init forces harness authors to
use `block_on()`, which causes deadlocks when a runtime is already active.

Decision: `async fn init` from day one.

Resolved: implemented in harness-framework.rs/src/harness/mod.rs.

---

## [DOC-007] T: Default is too restrictive — support explicit state init
Status: promoted
Tags: harness-rs, ergonomics, production-readiness
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-002
Blocks: REG-003

Both forms supported:
```rust
state: MyState,                     // calls T::default()
state: MyState::new(vault_client),  // explicit init expression
```

Resolved: implemented in harness.rs/src/lib.rs harness_app! macro.

---

## [DOC-008] Exit on init failure — no recovery of T
Status: promoted
Tags: harness-rs, error-handling, correctness
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-002, DOC-006
Blocks: REG-003

If a harness returns an error, `T` is dropped. The framework does not attempt
recovery. Standard behaviour for services and CLIs. Made explicit, not implicit.

Resolved: documented in HARNESS_CONTEXT_DESIGN.md (REG-003).

---

## [DOC-009] errors.rs — three-layer diagnostic architecture
Status: promoted
Tags: errors-rs, architecture, diagnostics
Milestone: design-principles-v1
Raised: 2026-02-26
Depends on: —
Blocks: REG-003, REG-005

SNAFU (definition) → error-stack (propagation) → Miette/Ariadne (TTY) +
Problemo (RFC 7807 JSON). Validated in production via search-rs.

`HarnessError` migration from thiserror + anyhow tracked in DEFERRED.md.

Resolved: architecture adopted. Migration deferred.

---

## [DOC-010] ConflictError diagnostic format — SNAFU + Miette + Problemo
Status: promoted
Tags: harness-rs, errors-rs, diagnostics, capability-graph
Milestone: harness-step-5
Raised: 2026-02-26
Depends on: DOC-005, DOC-009
Blocks: REG-003

TTY output: Conflict / Sources / Solution (three-part).
Problemo JSON: `instance` field carries the CapabilityId string.

Resolved: specified in HARNESS_CONTEXT_DESIGN.md (REG-003).

---

## [DOC-011] xtask TUI workspace checker — workspace members only
Status: resolved
Tags: xtask-rs, tooling, correctness
Raised: 2026-02-26

Filter against `metadata.workspace_members`, not `metadata.packages`.

Resolved: implemented in xtask.rs/xtask/src/main.rs.

---

## [DOC-012] Module skeleton convention across ecosystem repos
Status: resolved
Tags: engine-rs, scaffolding, conventions
Raised: 2026-02-26
Depends on: DOC-019
Blocks: REG-005

`core/{backends,frontends,internal,private,public}` + `enums/macros/traits/utils`.
Default scaffold in engine.rs. Opt-out, not opt-in.

Resolved: confirmed via search-rs source review (DOC-019).

---

## [DOC-013] docs.rs — documentation CMS
Status: promoted
Tags: docs-rs, tooling, dogfooding
Milestone: docs-v1
Raised: 2026-02-26
Depends on: DOC-018
Blocks: REG-006

Three layers: CLI today → Zola site → harness.rs dogfood.
Structured query layer on top of search-rs.

Resolved: scaffolded. See REG-006.

---

## [DOC-015] IDEAS.md and DOCUMENT_REGISTER.md tracking system
Status: promoted
Tags: process, documentation, project-management
Raised: 2026-02-26
Blocks: REG-001, REG-002

Two-document system. IDEAS.md is the intake log. DOCUMENT_REGISTER.md is
the navigation tool. This document is itself an instance of the system.

---

## [DOC-016] Living Specification — testing the output, not just the tooling
Status: promoted
Tags: engine-rs, testing, design-principles
Milestone: design-principles-v1
Raised: 2026-02-26
Blocks: REG-005

Every file generated by engine.rs has its behavioral contract verified by
automated tests. Closes a loop most ecosystems don't close.

---

## [DOC-017] search-rs as first dogfood of errors.rs
Status: promoted
Tags: errors-rs, dogfooding, validation
Milestone: design-principles-v1
Raised: 2026-02-26
Depends on: DOC-009
Blocks: REG-005

search-rs validates the errors.rs architecture in a real codebase.
Worth citing in DESIGN_PRINCIPLES.md as evidence, not theory.

---

## [DOC-018] search-rs full source review — architecture confirmed
Status: resolved
Tags: search-rs, docs-rs, errors-rs, architecture
Raised: 2026-02-26
Depends on: DOC-013, DOC-017
Blocks: REG-006

docs.rs is a structured query layer on top of search-rs, not a new search
tool. Seam in Query::run() for KrepEngine integration.

Resolved: architecture confirmed. Scaffolded in REG-006.

---

## [DOC-019] search-rs module skeleton — confirmed as ecosystem convention
Status: resolved
Tags: search-rs, engine-rs, scaffolding, conventions
Raised: 2026-02-26
Depends on: DOC-012

Confirmed via source review. Feeds DOC-012 decision.

---

## [DOC-020] search-rs error boundary pattern — run() + main() split
Status: resolved
Tags: search-rs, errors-rs, design-principles, architecture
Milestone: design-principles-v1
Raised: 2026-02-26
Depends on: DOC-009, DOC-018
Blocks: REG-005

Canonical pattern:
```
fn run(cli: Cli) -> Result<(), DomainError>   // all logic, typed errors, ?
fn main() -> MietteResult<()>                  // boundary: wraps into LibReport
```

Documented in docs.rs CLI and to be codified in REG-005.

---

## [DOC-022] TODO as a first-class document type
Status: seed
Tags: docs-rs, process
Milestone: docs-v1
Raised: 2026-02-26
Depends on: DOC-015
Blocks: REG-006

`[TODO-XXX]` distinct from DOC. Atomic work items, not evolving ideas.
Types: TODO, BUG, HACK, FIXME, XXX.
Linting: `- item` → `- [ ] item`. `[x]` marks closure.

---

## [DOC-024] Meta as a default scaffold package
Status: seed
Tags: engine-rs, scaffolding, meta
Raised: 2026-02-26
Depends on: DOC-023
Blocks: —

Add `meta` alongside `lib`, `cli`, `api`, `webui`, `testing` in the default
scaffold. Implements "Hitting Meta" for the application.

Open questions:
- Is `meta` a Rust crate, a directory convention, or both?
- Does `meta` ship as a harness, a plugin, or a standalone binary?

---

## [DOC-025] doxidize — refactoring-proof function documentation
Status: seed
Tags: design-principles, documentation, tooling
Milestone: design-principles-v1
Raised: 2026-02-26
Blocks: REG-005

[doxidize](https://crates.io/crates/doxidize) — compile-time error on
reference to non-existent parameter in doc comments via `@{param}` syntax.

Adopt as standard practice. Document in DESIGN_PRINCIPLES.md.

---

## [DOC-028] Lifecycle management — deprecation policy
Status: seed
Tags: design-principles, lifecycle, ecosystem
Milestone: design-principles-v1
Raised: 2026-02-26
Blocks: REG-005

Three-phase: Announcement → Warning → Error.
Surfaces: `cargo build`, REST API headers (RFC 8594), CLI, `meta` endpoint.

---

## [DOC-029] Changelogs as first-class citizens
Status: seed
Tags: design-principles, lifecycle, tooling
Milestone: design-principles-v1
Raised: 2026-02-26
Depends on: DOC-028
Blocks: REG-005

Generated, not hand-maintained. Accessible via CLI, REST API, `meta` endpoint.

---

## [DOC-031] Quorum ceremony — M-of-N ratification
Status: explored
Tags: design-principles, governance, security, docs-rs
Milestone: design-principles-v1
Raised: 2026-02-26
Depends on: DOC-021
Blocks: REG-005

A document at `stage: ceremony-required` cannot advance to `stage: ratified`
without a `ceremony.toml` signed by M-of-N designated keyholders. The CLI
verifies this file. The pre-commit hook rejects advancement without it.

```toml
[ceremony]
document    = "RFC-001"
date        = "2026-06-14"
location    = "undisclosed"
quorum      = "3-of-5"
witnesses   = ["alice@example.com", "bob@example.com", "carol@example.com"]
signatures  = [
  "alice:SHA256:abc123...",
  "bob:SHA256:def456...",
  "carol:SHA256:789ghi...",
]
notes       = "Ratified over terrible wine. No regrets."
```

The `notes` field is free-form and required. Force people to write something
human about the moment.

This connects to a concept from cryptographic key management: certificate
authority root key ceremonies, hardware security module initialization, Shamir's
Secret Sharing. The physical presence requirement combined with token exchange
maps to M-of-N signing — require M out of N designated keyholders to sign
before a document can advance. No single person can unilaterally ratify.

The social bonding function of ceremony is real and not incidental. Satoshi
Nakamoto understood this — the Bitcoin genesis block has a newspaper headline
embedded in it. That is ceremony. It creates a shared memory and a point of
no return.

The `ceremony` stage is optional in the approval pipeline (DOC-021). Projects
that do not need it never encounter it. Projects that do — security policies,
breaking API changes, governance decisions — have a verifiable, auditable record
that the moment happened and who was present.

---

---

# Horizon

*These items define what we believe in. They constrain near-term decisions
without demanding near-term implementation. Record them precisely now so that
when the time comes, the thinking has already been done.*

---

## [DOC-001] The plugin system is itself extensible via plugins
Status: explored
Tags: design-principles, plugin-framework, software-longevity
Milestone: design-principles-v1
Raised: 2026-02-26
Blocks: REG-005

A WASM plugin should be able to register a new plugin backend. A scripting
plugin should be able to register a new scripting runtime. The set of supported
programming languages is open, not closed. Python, Lua, Mojo, or any future
language can be added by dropping in a plugin — no recompilation of the host
binary required.

The performance tradeoff is real and honest: a Python plugin running through a
WASM bridge through the native runtime has more layers than a native Rust plugin.
This is documented, not hidden. It is a deliberate tradeoff in favour of
longevity and accessibility over maximum efficiency.

This is second-order extensibility: the ability to extend the extension
mechanism itself. Most frameworks have a fixed list of extension points. This
one does not.

Section title in DESIGN_PRINCIPLES.md: **Software Longevity**

Open questions:
- How does a backend plugin self-describe its capabilities to the loader?
- What is the minimum interface a new language bridge must implement?
- How do we prevent a malicious backend plugin from compromising the host?

---

## [DOC-014] Design principles document — founding document
Status: drafting
Tags: design-principles, vision, community
Milestone: design-principles-v1
Raised: 2026-02-26
Depends on: DOC-001, DOC-002, DOC-003, DOC-009, DOC-031
Blocks: REG-005

The founding document for the harness.rs ecosystem.

Blocked on: ACT-001 (four open questions must be answered first).

Confirmed sections:
 1. Preface — what harness.rs believes
 2. Software Longevity — DOC-001
 3. Separation of Concerns — DOC-002
 4. Boot-time Correctness — DOC-003
 5. High-Fidelity Diagnostics — DOC-009, DOC-010
 6. The Living Specification — DOC-016
 7. The Error Boundary — DOC-020
 8. Refactoring-Proof Documentation — DOC-025
 9. Lifecycle and Deprecation — DOC-028, DOC-029
10. Governance and Ceremony — DOC-021, DOC-031

---

## [DOC-021] Document workflows, approval process, discussions, issue queue
Status: explored
Tags: docs-rs, governance, process
Milestone: docs-v2
Raised: 2026-02-26
Depends on: DOC-031
Blocks: REG-005, REG-006

**Approval pipeline:**

| Stage    | Additional requirement                                      |
|----------|-------------------------------------------------------------|
| idea     | Captured in IDEAS.md                                        |
| proposal | Written rationale, open questions listed                    |
| draft    | Structure and content present                               |
| alpha    | Associated code exists                                      |
| beta     | Failing tests exist (spec ahead of implementation)         |
| rc-N     | Passing tests exist                                         |
| coverage | ≥ 90% code coverage                                         |
| vote     | Majority vote from authorized signatories                   |
| ceremony | M-of-N quorum ceremony completed (see DOC-031)              |
| ratified | ceremony.toml verified, document sealed                     |

The beta stage is intentional: failing tests mean the specification is ahead
of the implementation. That is the correct order.

**Discussions:** `.meta/my-module/discussions/YYYY-MM-DD-topic.md`
**Issues:** `.meta/my-module/issues/issue-123/`
**Workspaces:** personal (not pushed) and project (shared).
**PR tracking:** `pr_url` frontmatter field. Sync mechanism is a separate RFC.
**Git:** Auto-commit after `doc edit`. Conventional commits via pre-commit hook.
**Templates:** per ID kind, in `.meta/templates/`.

---

## [DOC-023] Meta — context-aware self-diagnostics
Status: explored
Tags: design-principles, meta, architecture, dx
Milestone: design-principles-v1
Raised: 2026-02-26
Blocks: REG-005, DOC-024

Meta is a keyword in our lexicon. All it means is work being done on the
project itself. docs.rs and xtask.rs are meta projects.

**"Hitting Meta"** is the user-facing surface. Not `--help`. Not RTFM.
Context-sensitive, environment-aware, conversational diagnostics specific to
the exact task the user is currently attempting.

- `ENV=prod` produces a different meta response than `ENV=dev`.
- A local `config.toml` overriding the global one is surfaced as the reason
  your expectation doesn't match reality.
- `my-program command --flag1 --meta` explains that exact invocation.
- `/api/v1/users/list/meta` returns endpoint documentation scoped to your
  current auth, rate limits, and feature flags.
- Hitting Meta on a 502 explains *why* based on your actual parameters.

Implementation: `--meta` flag on any CLI command, `/meta` on any API path,
`cargo meta` within the ecosystem.

LLM integration is an optional backend. Meta is fully useful without it.
When present it is the big red button for self-diagnostics.

---

## [DOC-026] Reflection framework
Status: seed
Tags: design-principles, architecture, horizon
Raised: 2026-02-26

Backend under evaluation: kyomu (https://gitlab.yasupa.de/nams/kyomu)
Near-term architecture must not close the door to it.

---

## [DOC-027] WebUI abstraction layer
Status: seed
Tags: design-principles, webui, architecture, horizon
Raised: 2026-02-26
Depends on: DOC-001

Same second-order extensibility as DOC-001, applied to frontend rendering.
Present as instances of the same idea in DESIGN_PRINCIPLES.md, not separately.

Backends: https://yew.rs, https://github.com/mattdef/dampen

---

## [DOC-030] code.rs — composable source from versioned documents
Status: seed
Tags: design-principles, architecture, horizon, code-rs
Raised: 2026-02-26
Depends on: DOC-023, DOC-021

Compose source files from individual UUID-tagged documents — functions, enums,
traits, modules — subject to the same approval pipeline as any other document.

**UUID per function:** Stable, cross-repository identifiers that persist across
renames and refactors. Enables search by semantic identity rather than name.

Language backends: Rust by default, Rhai first, others via DOC-001.

This is a multi-year research project. Every UUID we assign today is
infrastructure for this tomorrow. Near-term architecture must not close the
door to it.

---

---

# FAQ

*Questions fielded from external reviewers and contributors, with answers.
Stable — these do not evolve. If an FAQ reveals a design gap it is promoted
to a DOC- entry.*

---

## [FAQ-001] Why is FrameworkContext boot-time only? Won't a type map be slow?
Source: External reviewer, round 1
Raised: 2026-02-26

**Question:** `FrameworkContext` likely relies on a `HashMap<TypeId, Box<dyn Any>>`.
If this pattern leaks into the hot path (per-request in a web server), the dynamic
dispatch and hashing overhead may become a concern.

**Answer:** `FrameworkContext` is sealed after the init chain completes. It does
not appear in the hot path. Per-request work operates on the application's own
typed state — a plain Rust struct with zero dynamic dispatch. The
`HashMap<TypeId, Box<dyn Any>>` overhead is a boot-time cost, paid once when the
process starts. This was an intentional architectural decision: use the right
tool for each phase, not the same tool for all phases.

---

## [FAQ-002] Why move Context<T> by value in init — doesn't that prevent parallelism?
Source: External reviewer, round 1
Raised: 2026-02-26

**Question:** The signature `fn init(&self, ctx: Context<T>) -> HarnessResult<Context<T>>`
moves the context by value. Does this make it impossible to run independent
harnesses in parallel?

**Answer:** Yes, by-value movement prevents parallel init in the current design.
This is a deliberate tradeoff: sequential init is correct, debuggable, and
sufficient for boot sequences where latency is not the concern. Parallel init
is an optimisation, not a correctness requirement. It is tracked in DEFERRED.md.
If pursued, it requires a `&mut Context<T>` signature with fine-grained locking
on `FrameworkContext`, or a split between a read-only view and a write target —
a meaningful redesign that should not be conflated with the current step.

---

## [FAQ-003] Should FrameworkContext be opaque or fully public?
Source: External reviewer, round 1
Raised: 2026-02-26

**Question:** What should the visibility of `FrameworkContext` be?

**Answer:** `FrameworkContext` is `pub` with private fields. The type is visible
to application code and third-party harness crates — both need to call its
accessors. The fields are private — the internal storage mechanism is not part
of the public API and can change without breaking callers. All interaction
happens through the typed accessor methods (`get`, `get_required`, `insert`,
`contains`).

---

## [FAQ-004] Why is the prefer syntax type-based rather than string-based?
Source: External reviewer, round 2
Raised: 2026-02-26

**Question:** The earlier proposal used a string ID in the prefer clause. Why
move to a type-based form?

**Answer:** Three reasons. First, strings can contain typos that are invisible
until runtime — a misspelled capability ID silently fails to resolve the
conflict. Second, the type-based form `prefer: [AlternativeCliHarness => ParsedCli]`
allows the macro to call `ParsedCli::id()` at compile time, so the `CapabilityId`
is derived from the type itself rather than repeated as a string. Third, IDE
support: type names are navigable with click-to-definition and participate in
rename refactors. A string does not. The type-based form is strictly safer and
more ergonomic.

---

## [FAQ-005] What happens to application state T if a harness fails?
Source: External reviewer, round 3
Raised: 2026-02-26

**Question:** Since `init` takes `Context<T>` by value and returns it, if a
harness fails with `HarnessResult::Err`, the application state `T` is
effectively dropped. Is this intended? Should the framework attempt graceful
shutdown?

**Answer:** Yes, this is intended. A fatal boot error means the process failed
to reach a valid state. `T` is partially initialised — some harnesses ran,
others did not. Attempting to recover it for graceful shutdown would mean
operating on an object whose invariants are unknown, which is more dangerous
than a clean exit. A harness that needs to release resources on failure must
do so within its own `init` before returning the error. The process then exits.
This is standard behaviour for services and CLI applications, and the framework
makes it explicit rather than leaving it implicit.

---

## [FAQ-006] Why not require T: Default in harness_app!?
Source: External reviewer, round 3
Raised: 2026-02-26

**Question:** Is requiring `T: Default` acceptable, or should the macro support
explicit state construction?

**Answer:** `T: Default` is too restrictive for production use. Many applications
need to inject pre-harness secrets — encryption keys, API tokens, values fetched
from a vault — before the harness chain runs. These values cannot come from
`Default::default()`. The macro therefore supports both forms:
`state: MyState` (calls `T::default()`) and `state: MyState::new(vault_client)`
(an explicit init expression). The first form is a convenience; the second form
is what production applications need.

---

## [FAQ-007] Is async init necessary, or can it be deferred?
Source: External reviewer, round 3
Raised: 2026-02-26

**Question:** Is making `Harness::init` async a near-term concern or acceptable
to defer?

**Answer:** Near-term concern — do not defer. The Rust ecosystem is async-first:
`sqlx`, `aws-sdk`, `rdkafka`, and virtually every infrastructure crate that a
harness might need to call at boot time is async. If `init` is synchronous,
harness authors are forced to use `block_on()`, which causes deadlocks when a
Tokio runtime is already active and produces "poisoned" runtimes that are
difficult to debug. Refactoring the trait from sync to async later would require
touching every harness implementation, every test, and the `harness_app!` macro.
The cost is paid once, upfront. `async fn init` is implemented from day one.

---

---

# Decisions

*DEC- entries are closed. They record what was asked, what was considered,
what was decided, and why. They do not evolve. They are the audit trail.*

---

## [DEC-001] The founding sentence and subtitle of harness.rs
Status: resolved
Raised: 2026-02-26
Closes: ACT-001 (question 1 of 4)
Blocks: REG-005 (Preface, first two lines)

**What was asked:**
What is the one sentence that defines what harness.rs is, stated as a belief
rather than a feature list?

**What was considered:**
Three candidate shapes were evaluated:
- Shape A (correctness): "An application should know at boot time whether it
  can run — not at the moment it fails."
- Shape B (longevity): "A framework should be replaceable before the
  applications built on it are."
- Shape C (ownership): "The framework should disappear at runtime, leaving
  only your application."

The author's own description surfaced three underlying beliefs: never write
boilerplate again; never chase dependency updates or vendor lock-in; Hello
World in the right place gives you everything. The third belief was identified
as the most original — the starting point is also the complete point. This is
right-sizing by subtraction, not by addition.

**What was decided:**
Two lines, working as a unit. The first is the belief. The second is the
consequence of holding it.

> *harness.rs is the belief that Hello World and production software should
> have the same shape.*
>
> *harness.rs exists so that you never write the same infrastructure code
> twice, never chase a dependency update, and never rewrite your application
> because your vendor changed.*

**Why:**
The first sentence is short enough to be quoted, concrete enough to be
understood immediately, and constraining enough to test decisions against.
The second sentence is the inevitable consequence for a reader who agrees
with the first. Together they function as caption and subtitle — belief
followed by promise. A reader who disagrees with the first sentence knows
immediately this framework is not for them, which is equally valuable.

The pairing also provides a filter for DESIGN_PRINCIPLES.md: any section
that cannot explain how it follows from either sentence is a feature note,
not a principle, and does not belong.

---

## [DEC-002] Solo project aspiring to governance
Status: resolved
Raised: 2026-02-26
Closes: ACT-001 (question 2 of 4)
Blocks: REG-005 (Preface voice, §10 structure)

**What was asked:**
Is this a solo project or building toward a foundation/governance structure?

**What was decided:**
Solo project now. Governance structure is the stated aspiration.

**Voice convention for DESIGN_PRINCIPLES.md:**
First person singular in the present tense. First person plural in the
future tense. The pronoun shift is not stylistic — it marks exactly where
present reality ends and stated aspiration begins.

  "I believe X."       ← present conviction, one person
  "We will govern Y."  ← future commitment, the project

**Structural consequence for §10 (Governance and Ceremony):**
Two parts:

Part A — Present: How decisions are made today. The author decides, records
reasoning in DEC- entries, and the audit trail is public. Transparent,
lightweight, honest.

Part B — Aspirational: The governance structure the project is building
toward. The quorum ceremony. M-of-N signing. The approval pipeline. Written
in future tense, with explicit acknowledgment that these structures activate
as the contributor base grows. Not a promise of when — a commitment to shape.

The quorum ceremony text lives in Part B. It is a statement of values about
what ratification will mean when the project is ready for it. This framing
makes it more powerful: it tells a potential future contributor exactly what
kind of project they are joining.

**Why this is stronger than pretending:**
A document that speaks in a collective voice before there is a collective
is detectable as false. Readers can tell. Honesty about the current moment —
one person's conviction — is a feature, not a vulnerability. It signals that
the project knows what it is and is not embarrassed by it. The Preface gains
credibility precisely because it does not overclaim.

---

## [DEC-003] What harness.rs is explicitly not trying to be
Status: resolved
Raised: 2026-02-26
Closes: ACT-001 (question 3 of 4)
Blocks: REG-005 (Preface, §2 Software Longevity framing)

**What was asked:**
What is harness.rs explicitly NOT trying to be?

**What was decided:**
harness.rs is not trying to be minimal.

**The precise articulation (to appear in DESIGN_PRINCIPLES.md):**

> harness.rs is not trying to be minimal. Minimalism pushes decisions up
> to the user. harness.rs pushes decisions down into layers, then surfaces
> the results as pre-assembled capabilities. The user's application is simple
> because the layers beneath it are not.

**The structural mechanism this names:**
Minimal frameworks (Axum, Warp, Actix at its core) push opinions up to the
user. You compose, you decide, you assemble. The framework is thin by design.

harness.rs inverts this. The lower layers are highly opinionated and heavily
pre-assembled. The upper layers — where your application lives — are completely
free, because all the decisions that would otherwise force your hand have
already been made and absorbed below you. The pre-assembled capabilities are
not bloat. They are the point. The work happened underneath so it does not
have to happen in your application.

**Why this resolves an apparent contradiction:**
DEC-001 says "Hello World and production software should have the same shape."
This might sound like an argument for minimalism — if Hello World is small,
production must be small too. The mechanism named here inverts that reading:
if production is complete, Hello World must also be complete. The starting
point ships with everything. The layers are already there. You just have not
used them yet.

**What this rules out:**
Any proposal that reduces the lower layers in exchange for a simpler API
surface is moving in the wrong direction. The right response to complexity
is better layering, not removal. A feature that belongs in the lower layers
should go there, not be left to the user.

**What this does not rule out:**
Making the upper layers simpler, more ergonomic, and more opinionated about
the user's own application structure. The user-facing API should feel light.
The implementation beneath it need not be.

---

## [DEC-004] What "software longevity" means
Status: resolved
Raised: 2026-02-26
Closes: ACT-001 (question 4 of 4)
Blocks: REG-005 (§2 Software Longevity)

**What was asked:**
Does "software longevity" mean longevity of applications built with
harness.rs, longevity of harness.rs itself, or both?

**What was decided:**
Longevity of applications built with harness.rs.

**The mechanism:**
The application lives long because the framework absorbs what would otherwise
kill it: dependency churn, vendor lock-in, ecosystem drift, the slow
accumulation of boilerplate that eventually makes a codebase too expensive
to maintain. harness.rs stands between the application and all of that.
It takes the hits so the application does not have to.

**The corollary — to appear in DESIGN_PRINCIPLES.md:**

> The longevity of harness.rs itself is an instrumental concern, not a goal.
> harness.rs needs to survive so that applications built on it can survive.
> If a better harness.rs emerged tomorrow, the right answer would be to
> migrate to it — because the goal is the application's longevity, not the
> framework's.

**Why stating this explicitly matters:**
Most frameworks imply that their own survival is the goal. harness.rs
stating the opposite — that the framework is a means, not an end — is the
kind of honesty that builds trust with serious engineers. It also resolves
any future tension between "what is good for harness.rs" and "what is good
for applications built with it." The application wins that argument, always.

**What this rules in:**
Any feature that extends how long an application can run without being
rewritten belongs in the lower layers by design. This includes: the open
plugin system (DOC-001), the capability graph that grows without breaking
existing harnesses (DOC-003), the abstraction layers over vendors and
protocols (DOC-027), and the deprecation policy that gives users time to
move (DOC-028).

**What this rules out:**
Features that benefit harness.rs's own ecosystem growth at the cost of
application stability. Lock-in to harness.rs-specific patterns that cannot
be escaped without a rewrite would contradict the stated goal. The framework
that saves applications from vendor lock-in must not itself become the
vendor.

---

## [DEC-005] Marketplace theory and the 100-year application guarantee
Status: resolved
Raised: 2026-02-26
Closes: —
Blocks: REG-005 (§2 Software Longevity, Preface corollary)

**What was decided:**
harness.rs uses marketplace theory as its succession mechanism. The goal is
that application developers never have to rewrite their own code — only
recompile in the case of harnesses, and swap in the case of external plugins.
This guarantee is intended to hold across 100 years and across whatever
replaces harness.rs in that time.

**Three commitments this encodes:**

1. Marketplace theory as succession mechanism.
   harness.rs does not survive by being irreplaceable. It survives by being
   the best current option in an open market. When something better exists,
   the market moves to it. The framework's job is to make that transition
   as painless as possible for the application — not to prevent the
   transition from happening.

2. The recompile guarantee.
   For harnesses — first-party, compiled, deep integrations — the worst-case
   migration cost is a recompile. Not a rewrite. The application's own code
   is untouched. The harness swaps underneath it. This is a hard engineering
   commitment, not an aspiration. It means the harness API contract must be
   stable enough that a new harness implementing the same capability can be
   dropped in without the application knowing.

3. The swap guarantee.
   For external plugins — dynamic, runtime-loaded, language-agnostic — the
   migration cost is a swap. No recompile. No source change. Drop in the new
   plugin, remove the old one, restart. This is a stronger commitment than
   the recompile guarantee. It is what the open plugin system (DOC-001) was
   always building toward. The reason the plugin system must be extensible
   via plugins is precisely so that this guarantee can hold across language
   backends that do not yet exist.

**The covenant:**

> An application developer who builds on harness.rs today is making a bet
> that their application code will still be running in a form they recognise
> in 100 years — not because harness.rs will still exist, but because the
> guarantee travels with the application, not with the framework.

**What this rules in:**
- A stable harness API contract that treats breaking changes as failures,
  not features. The capability system (DOC-003) exists in part to make
  this stable — capabilities are the unit of contract, not implementation.
- The open plugin system (DOC-001) as a non-negotiable architectural
  requirement, not a nice-to-have. Without it, the swap guarantee cannot
  hold for language backends.
- Marketplace theory applied to harness.rs itself: the project must be
  designed so that migrating away from it is possible, not punished.

**What this rules out:**
- Any API design that creates application-level lock-in to harness.rs
  internals. The application must depend on the capability contract, not
  on implementation details of the harness that fulfills it.
- Harness designs that require the application to know which harness is
  running. The application asks for a capability. It does not ask for
  a named harness.
- Plugin designs that require the application to be recompiled when a
  plugin is swapped. If the swap guarantee requires a recompile, the
  plugin was architecturally a harness and should be one.

**The relationship to DEC-004:**
DEC-004 established that the longevity goal is the application's, not the
framework's. DEC-005 names the mechanism by which that goal is kept even
after harness.rs itself is gone: the recompile guarantee for harnesses,
the swap guarantee for plugins, and marketplace theory as the succession
path. The guarantee travels with the application. The framework is the
current best vehicle for it.

---

## [DOC-032] Guarantee formalisation — recompile and swap contracts
Status: seed
Tags: design-principles, stability, guarantees, breaking-changes
Milestone: design-principles-v1
Raised: 2026-02-27
Depends on: DEC-005
Blocks: REG-005

Surfaced by: FB-001, FB-002, FB-003 (confirmed gap across all three reviews).
Called "the single largest missing invariant in the entire corpus" by Copilot.

The recompile and swap guarantees in DESIGN_PRINCIPLES.md §I are currently
aspirational statements. Before the document can be considered a stability
contract, each guarantee needs:
- A precise definition of the boundary (what counts as a swap? what counts
  as a recompile-only change?)
- Semver mapping (does the guarantee apply to minor versions? major?)
- An explicit list of what is allowed to change and what is not
- At least one concrete boundary case
- The failure mode the guarantee prevents

Example of the required precision (draft, not final):
> A crate compiled against harness v1.x will compile without source
> modification against any v1.y where y > x, excluding modules explicitly
> marked `#[unstable]`. A plugin compiled against plugin-abi v1.x will load
> correctly into any host compiled against plugin-abi v1.y where y > x.

This also requires defining capability versioning:
- Do capabilities follow semver?
- Can capabilities be renamed across versions?
- Can two versions of the same capability coexist at runtime?
- Do capability version bumps require deprecation cycles?

Open questions:
- What is the right versioning granularity — crate-level, capability-level,
  or both?
- How does the swap guarantee interact with the plugin security model
  (DOC-035)?

---

## [DOC-033] Contributor sustainability — the human longevity problem
Status: seed
Tags: design-principles, governance, community, longevity
Milestone: design-principles-v1
Raised: 2026-02-27
Depends on: DEC-002, DEC-004
Blocks: REG-005

Surfaced by: FB-002.

Software longevity (DEC-004) is currently defined as the application's
longevity, enforced through the recompile and swap guarantees. But there is a
second longevity problem the document does not address: the project's ability
to sustain contributors over time.

A framework with perfect API stability but a single maintainer is one burnout
event away from abandonment. This is not a theoretical concern — it is the
most common cause of ecosystem collapse.

The threat model includes:
- Maintainer burnout
- Bus factor (what happens if the primary author is unavailable?)
- Contributor onboarding cost (is the system too complex to contribute to?)
- Cognitive load of rules (does the approval pipeline deter good-faith PRs?)

This should be addressed in DESIGN_PRINCIPLES.md, probably as a coda to §VIII
(Governance and Ceremony) or as a standalone section. The quorum ceremony is
part of the answer — shared ownership distributes the bus factor. But the
document should name the problem explicitly, not just imply the solution.

Open questions:
- What is the minimum viable governance structure that distributes bus factor
  without creating bureaucratic overhead?
- What is the onboarding path for a first-time contributor?
- At what contributor count does the solo → collective governance transition
  happen?

---

## [DOC-034] Non-goals section for DESIGN_PRINCIPLES.md
Status: seed
Tags: design-principles, scope, clarity
Milestone: design-principles-v1
Raised: 2026-02-27
Depends on: DEC-003
Blocks: REG-005

Surfaced by: FB-002. "Strong frameworks define what they refuse to do."

DEC-003 established that harness.rs is not trying to be minimal and that
minimalism pushes decisions up to the user. This decision is currently
embedded in the Preface as a principle. It should also appear in a dedicated
Non-Goals section that makes the refusals explicit and enumerable.

Candidate non-goals (to be confirmed, not final):
- We do not optimise for minimal surface area. Minimalism is a user burden.
- We do not leave infrastructure decisions to the application developer.
- We do not treat runtime performance as the primary constraint at boot time.
- We do not provide a migration path that requires application rewrites.
- We do not accept vendor lock-in to harness.rs internals as a valid tradeoff.

A Non-Goals section reduces entropy: contributors who propose features that
violate a stated non-goal have an explicit reference to consult. It also
makes the document more honest — stating what you will not do is as important
as stating what you will.

Open questions:
- Should non-goals be framed as prohibitions ("we do not") or as explicit
  tradeoffs ("we chose X over Y")?
- Are there non-goals that are time-limited (not for v1, but open for v2)?

---

## [DOC-035] Plugin security model — trust boundaries and isolation
Status: seed
Tags: design-principles, plugin-framework, security, horizon
Raised: 2026-02-27
Depends on: DOC-001
Blocks: REG-005

Surfaced by: FB-003. "The open plugin system needs a trust and isolation model."

The open plugin system (DOC-001) allows any plugin to register a new backend.
This is the source of the swap guarantee's power. It is also the largest
attack surface in the ecosystem.

The documents currently mention WASM sandboxing and FFI boundaries in passing
but never define:
- Trust levels for plugins (first-party / community / unknown)
- Isolation guarantees (can a plugin read host memory? crash the host?)
- Capability-level permissions (can a plugin request capabilities it has not
  declared?)
- Containment of malicious plugins
- Audit requirements for plugins that handle sensitive capabilities

This is a Horizon item in terms of full implementation, but the trust model
needs to be defined before the swap guarantee can be considered complete —
because a swap that introduces a malicious plugin is not a safe swap.

Open questions:
- Is the WASM sandbox the primary isolation mechanism, or does the capability
  system provide additional containment?
- Should plugins be required to declare their trust level in a manifest?
- What is the verification path for a community plugin that requests
  sensitive capabilities (e.g., filesystem access, network)?

---

## [DOC-036] Living specification — contract for user-modified generated files
Status: seed
Tags: engine-rs, living-specification, testing
Raised: 2026-02-27
Depends on: DOC-016
Blocks: REG-005

Surfaced by: FB-003.

The living specification (DOC-016) defines that generated files have
behavioral contracts verified by automated tests. But it does not address
what happens when a user modifies a generated file.

Two cases:
1. The user modifies a generated file intentionally (customisation).
   The test that was written for the unmodified file may now fail.
   Is that a problem? Should the test be updated? Should it be suppressed?

2. The user accidentally introduces drift from the specification (decay).
   The test should catch this. But can the system distinguish intentional
   customisation from accidental decay?

This is a subtle but important question for engine.rs. The answer will
determine how the living specification handles the boundary between
"framework-owned" and "user-owned" portions of generated code.

Candidate approach: generated sections are marked with a sentinel comment
(`// @generated — do not modify`). Tests only apply to marked sections.
User-modified sections outside markers are out of scope. This is how
protobuf and other code generators handle the problem.

Open questions:
- Is the sentinel comment approach sufficient, or does it create too much
  friction for users who need to modify generated sections?
- Should engine.rs support an explicit "eject" command that removes a file
  from the living specification entirely?

---

## [DOC-037] Meta as a formal capability
Status: seed
Tags: meta, capability-graph, architecture
Raised: 2026-02-27
Depends on: DOC-023, DOC-003
Blocks: —

Surfaced by: FB-003. "Meta is powerful enough to deserve its own capability."

Currently Meta (DOC-023) is described as a concept and a naming convention.
It is not defined as a capability in the harness.rs capability system. This
means:
- There is no `provides: meta:context-diagnostics` capability
- There is no `requires: meta:context-diagnostics` that a harness can declare
- There is no conflict resolution if two harnesses try to provide meta output
- There is no guarantee that meta is available at the point where it is needed

Formalising Meta as a capability would:
- Make it first-class in the dependency graph
- Allow harnesses to declare that they enrich meta output
- Allow the meta endpoint to be provided by a plugin (and therefore swappable)
- Connect Meta to the errors.rs stack explicitly

The MetaHarness would be a default harness in the scaffold alongside
CliHarness, ConfigHarness, and TracingHarness.

Open questions:
- What is the capability ID for meta? `rs.framework.meta:context-diagnostics`?
- Is meta a single capability or a family of capabilities
  (meta:cli, meta:api, meta:errors)?
- How does meta interact with the LLM optional backend — is that a separate
  capability, or a configuration of the meta capability?

---

## [DOC-038] Approval pipeline — git repo requirement at alpha stage
Status: seed
Tags: governance, process, docs-rs
Raised: 2026-02-27
Depends on: DOC-021
Blocks: REG-005, REG-006

The approval pipeline (DOC-021) requires associated code at the alpha stage.
A new requirement should be added: by the time associated code is required,
a git repository must also exist and must be checkable by the CLI.

The repo does not need to be published on GitHub or any public host. It must
exist locally and be a valid git repository. The pre-commit hook or the
`doc workflow` command checks this automatically before allowing advancement
to alpha.

This closes the loop between the document system and the code it governs.
A document claiming to have associated code but pointing to no verifiable
repository is making an unauditable claim.

Updated alpha gate requirement:
- Associated code exists
- A git repository exists at the declared path (may be local-only)
- The repository contains at least one commit referencing the document ID

Future: the ceremony stage may require the repository to be published and
the commit to be signed.

---

## [DOC-039] RFC-001 open questions — resolve before ratification
Status: seed
Tags: governance, company-layer, process
Raised: 2026-02-27
Depends on: RFC-001
Blocks: REG-025

Five open questions in RFC-001 require resolution before ratification:

1. Role trigger definitions — who sends first mail after a milestone?
   Discretionary or defined trigger per role?
2. CEO cadence — quarterly by calendar or by milestone count?
3. STORY- prefix vs DOC- sub-type (type = "story" in frontmatter)
4. Kanban HTML export for Zola layer
5. Mail archival policy — how long before actioned mail is archived?
   Is archived mail searchable?

Each resolved question becomes a DEC- entry.

---

## [DEC-006] Milestone close mail chain
Status: resolved
Raised: 2026-02-27
Closes: RFC-001 open question 1 (role trigger definitions)
Blocks: REG-025 ratification

**What was decided:**
The PM is the trigger for milestone close review. The chain is:

1. Milestone closes
2. PM → Software Developer: "Milestone X closed. Please file the
   technical debt report for DEFERRED.md before the CTO review."
3. PM → CTO: "Milestone X closed. Please write the milestone report."
4. CTO → CEO: "Milestone report. [findings]"
5. CEO → PM: "Strategic assessment: does this still serve the founding
   sentence? [yes/no/concerns]"
6. PM closes the chain by updating the milestone REG- entry:
   status: assessed

**Why:**
The PM owns GOAL- and milestone tracking — they are the natural trigger.
The Developer files the technical debt report first so the CTO has a
complete picture when writing the milestone report. The CEO validates
last so the strategic assessment is informed by the technical findings,
not written blind. The PM receives the final word and closes the loop
in the register — because the PM is the role that owns whether the
milestone is truly done.

**The principle this encodes:**
A milestone is not done when its output criteria are met. It is done
when it has been assessed — technically by the CTO and strategically
by the CEO. Closing the criteria is necessary but not sufficient.

---

## [DEC-007] CEO assessment cadence
Status: resolved
Raised: 2026-02-27
Closes: RFC-001 open question 2 (CEO cadence)
Blocks: REG-025 ratification

**What was decided:**
CEO strategic assessments are triggered by milestone count, not calendar
time. Three triggers:

1. Every two closed milestones (routine)
2. Any DEC- entry that reverses a prior DEC- entry (non-routine)
3. Any time the PM explicitly flags strategic drift (non-routine)

**Why milestone count over calendar:**
Calendar quarters assume a regular working rhythm. This project runs in
sessions of variable frequency — three milestones might close in a week,
or two months might pass between sessions. Calendar time would produce
empty assessments when nothing has happened, or miss assessments after
a concentrated burst of meaningful work. Milestone count is
self-calibrating: the CEO assesses when the project has actually done
something worth assessing.

**Why every two milestones:**
Short enough to catch drift early. Long enough that each assessment has
meaningful material. Every milestone would be overhead. Every three or
four risks letting drift go unnoticed too long.

**Why DEC- reversals trigger non-routine assessment:**
A reversal means the project changed its mind about something it was
certain enough to formally decide. That is exactly the moment that
deserves the CEO asking: does this still serve the founding sentence?

---

## [DEC-008] STORY- as a separate prefix
Status: resolved
Raised: 2026-02-27
Closes: RFC-001 open question 3 (STORY- prefix vs DOC- sub-type)
Blocks: REG-025 ratification

**What was decided:**
STORY- is a separate prefix, not a DOC- sub-type with frontmatter
`type = "story"`.

**Why:**
References are the deciding factor. Anywhere a story is cited — in
MAIL-, MEET-, kanban columns, gate requirements — `STORY-003` is
unambiguous without qualification. `DOC-041 (type: story)` forces the
reader to carry the qualifier mentally everywhere the ID appears.

There is also a lifecycle difference. DOC- entries are living ideas
that evolve. A story has acceptance criteria, advances toward done,
and when done stays done. That lifecycle is closer to RFC- than DOC-.
The separate prefix reflects the different nature, not just a
convenience.

**Updated prefix table (full):**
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
MAIL-   directed inter-role communication
MEM-    Claude's working memory (exclusive to Claude)
REG-    registered document
FB-     feedback entry
```

---

## [DEC-009] Kanban HTML export deferred to docs-v2 / Zola layer
Status: resolved
Raised: 2026-02-27
Closes: RFC-001 open question 4 (kanban HTML export)
Blocks: REG-025 ratification

**What was decided:**
The `doc kanban --export html` flag is planned but deferred to the
docs-v2 milestone, implemented alongside the Zola static site layer.

**Why:**
The kanban board is a view over frontmatter data. In Layer 1 (CLI),
it renders in the terminal. In Layer 2 (Zola), it renders as an HTML
page automatically — because Zola reads the same frontmatter that
drives the terminal view. Building a standalone HTML renderer in Layer
1 before Layer 2 exists would produce a one-off implementation that
Layer 2 replaces anyway. The right moment to implement `--export html`
is when Zola arrives, so both renderers share the same data path from
day one.

**Action:** REG-006 (docs.rs CLI) planned features updated to note
`doc kanban --export html` as a docs-v2 item.

---

## [DEC-010] Mail archival policy
Status: resolved
Raised: 2026-02-27
Closes: RFC-001 open question 5 (mail archival policy)
Blocks: REG-025 ratification

**What was decided:**
Archival is event-triggered, not time-based. A MAIL- item archives when
the action it requested is verifiably complete — evidenced by one of:
- A DEC- entry that addresses the request
- A document that has advanced in the pipeline as requested
- The recipient explicitly marking it actioned with a reference to
  what was done

Archived mail is always searchable. `doc search` covers all statuses
including archived. The audit trail is never truncated.

The inbox stays honest: a mail marked `status: read` but not actioned
does not disappear. It remains visible until work is done. The PM flags
items that have been read but not actioned across multiple sessions.

**One exception:**
Mail with `priority: low` that has been read and contains no explicit
action item may be archived by the recipient at their discretion.
Informational low-priority mail should not clutter the inbox
indefinitely.

**Why not time-based:**
Time does not map cleanly to a project that runs in sessions of variable
frequency. A 30-day rule would archive unresolved items during a quiet
period, silently dropping governance obligations. Event-triggered
archival means the inbox reflects reality: open items are open until
they are closed, not until enough time has passed.

---

## [DOC-040] Session authentication and document integrity via public key cryptography
Status: explored
Tags: security, governance, authentication, minisign
Raised: 2026-02-27
Depends on: DOC-035 (plugin security model)
Blocks: —

**The idea:**
Add a challenge-response authentication protocol to sessions using
minisign public key cryptography. The flow:

1. Claude generates a random base64-encoded challenge token
2. Author signs it with their minisign private key
3. Claude verifies the signature against the author's public key
   stored in `.claude/rules/security.md` or CLAUDE.md
4. If valid, the session is authenticated

**The fundamental constraint:**
Claude has no persistent state between sessions and no trusted storage
it controls. The public key in security.md is only as trustworthy as
whoever pasted it into context. An attacker who controls the context
Claude receives can substitute their own public key and a valid
signature, and Claude cannot detect the substitution.

This is the key anchoring problem. The cryptography is sound. The trust
anchor is not. Without an independently verifiable root of trust, the
protocol adds friction against casual impersonation but not against a
targeted attack that controls the context.

**Where it has genuine value — document integrity:**
If the author's public key is committed to the GitHub repository with
a verifiable history, documents signed with that key can be verified
against that anchored record. The signature on a ceremony.toml is
meaningful precisely because the repository is the trust anchor, not
the conversation context. This is a real security property and directly
relevant to the quorum ceremony (DOC-031).

**Two separate problems to design for:**
1. Session authentication — proving to Claude that the person in the
   current conversation is the author. Hard problem. The trust anchor
   must be outside the conversation context. Possible approaches:
   a hardware token, a second channel, or accepting the limitation and
   using the protocol only for friction, not for security guarantees.

2. Document integrity — proving that a signed document was signed by
   the key registered in the repository. Tractable problem. The
   repository is the trust anchor. Minisign is well-suited.

**Open questions:**
- Should minisign signatures be required on DEC- entries above a
  certain severity threshold?
- Should ceremony.toml signatures use minisign specifically, or is the
  signing algorithm left to the governance RFC?
- Is there a second-channel verification approach (e.g. a signed
  commit in the GitHub repo) that could anchor session authentication
  to the repository rather than the conversation context?
- What is the key rotation policy? How does the system handle a
  compromised private key?

**Relationship to DOC-031 (quorum ceremony):**
The ceremony already requires M-of-N signatures. DOC-040 is the
question of which signing tool and what verification path. If minisign
is adopted for document integrity, ceremony.toml signatures should use
the same tool for consistency.

---

## [DEC-011] RFC-001 ratified
Status: resolved
Raised: 2026-02-27
Closes: REG-025 (RFC-001 ratification)

**What was decided:**
RFC-001 (The Company Layer) is ratified. All five open questions
resolved as DEC-006 through DEC-010. No quorum ceremony required —
this is a governance addition, not a security-critical boundary change.
Single DEC- entry (this one) is sufficient.

**What RFC-001 introduces, now in effect:**
- Five roles: CEO, CTO, Project Manager, Security Officer,
  Software Developer (descriptions in RFC-001)
- MAIL- document type with defined structure, threading via .meta,
  inbox as a query not a folder
- STORY- as a separate prefix with acceptance criteria format
- SCRUM primitives adopted: backlog, user stories, kanban, definition
  of done, retrospective
- SCRUM primitives not adopted: sprints, stand-ups, story points,
  burn-down charts
- Formal meeting protocol: when to open, how to run, how to close,
  between-meeting obligations, what distinguishes a meeting from a
  conversation
- Milestone close mail chain (DEC-006)
- CEO cadence by milestone count (DEC-007)
- Mail archival event-triggered not time-based (DEC-010)

**Next action:**
Update REG-006 (docs.rs CLI) to add MAIL- and STORY- to planned
commands. Update CLAUDE.md current state section to reflect RFC-001
ratified. The company layer is now part of the governance system.

---

## [DOC-041] CMD- document type and \command interface
Status: explored
Tags: docs-rs, process, tooling, dx
Raised: 2026-02-27
Depends on: DOC-015, RFC-001
Blocks: REG-006 (docs.rs CLI)

Named, reusable procedures stored as CMD- documents. When invoked by
name in conversation, Claude reads the CMD- document and executes the
defined sequence.

CMD- documents live in docs/COMMANDS.md (their own file, not IDEAS.md).
Commands are operational reference, not exploratory thinking.

**The \command interface:**
- `\ls` / `\list`     — list available commands with short descriptions
- `\version`          — show current interface version (semver)
- `\show [command]`   — show full details of a command
- `\help [command]`   — explain why a command exists (alias or distinct
                        from \show — to be decided in CMD spec)

Interface version is tied to the set of available commands and their
signatures. Breaking changes to command steps bump the version.
Commands are subject to the deprecation policy (DOC-028).

**Key properties:**
- Composable: a command may invoke other commands
- Auditable: commands go through the approval pipeline; ratified
  commands can be trusted; draft commands are proposals
- Discoverable: \ls surfaces all available commands
- Evolvable: updating a CMD- document updates the procedure everywhere
  it is used; no need to update CLAUDE.md or process rules separately

---

## [DEC-012] Terminal document states — deprecated, archived, abandoned
Status: resolved
Raised: 2026-02-27

**What was decided:**
Three terminal states added to the document lifecycle. Any document at
any pipeline stage can move to a terminal state — it does not require
passing through all prior stages first.

**`archived`**
The document completed its purpose and is no longer active. It was
correct when written. Kept for the audit trail. Do not delete.
Example: a DEC- entry superseded by a later DEC-.

**`deprecated`**
The document is still present but must not be followed. Actively warns
readers. Requires `superseded-by` frontmatter pointing to the
replacement. Example: a CMD- whose steps have been replaced, a DOC-
whose idea turned out to be a dead end after promotion.

Required frontmatter for deprecated documents:
```toml
status            = "deprecated"
superseded-by     = "CMD-007"
deprecated-on     = "2026-03-15"
deprecation-notice = "One sentence explaining why and where to go instead."
```

**`abandoned`**
The document was never resolved and is no longer being pursued.
Not wrong — just not being worked on. Distinct from deprecated (which
was once valid) and archived (which completed its purpose).
Example: a Horizon DOC- entry that no longer fits the project's
direction.

**Updated full lifecycle:**
```
Pipeline:  seed → explored → resolved → promoted → published
Approval:  idea → proposal → draft → alpha → beta → rc-N
           → coverage → vote → ceremony → ratified

Terminal:  any stage → archived    (completed, keep for audit trail)
           any stage → deprecated  (do not follow, superseded-by required)
           any stage → abandoned   (not being pursued)
```

**Surfaced by:** FB-001 (Mistral) suggested `abandoned` as a valid
status. Adopted here as part of a complete terminal state set.
