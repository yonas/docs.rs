# Design Principles

### harness.rs is the belief that Hello World and production software should have the same shape.

### harness.rs exists so that you never write the same infrastructure code twice, never chase a dependency update, and never rewrite your application because your vendor changed.

---

*This document is the founding record of the harness.rs ecosystem. It is
written in the first person singular where it describes present conviction,
and in the first person plural where it describes what this project is
building toward. The shift in pronoun is not stylistic. It marks exactly
where present reality ends and stated aspiration begins.*

*It is intended to age well. Every principle named here should be as true
in ten years as it is today. Anything that could not survive that test was
left out.*

---

## Preface

I started harness.rs because I kept writing the same code.

Not similar code. The same code — the same CLI wiring, the same config
loading, the same tracing setup, the same graceful shutdown logic — in
every project, every time, with minor variations that made it impossible
to share. The infrastructure that every application needs to exist was
something every application had to reinvent. And every time it was
reinvented, it was one more thing to maintain, one more place for a
dependency to drift, one more reason a codebase would eventually become
too expensive to keep alive.

The observation that followed was simple: the problem is not that
developers are writing this code wrong. The problem is that they are
writing it at all.

harness.rs is the attempt to make that problem disappear. Not by
providing better templates, or better documentation, or a more ergonomic
API for the same underlying assembly work — but by pushing all of that
work down into layers that the application never has to touch. The
application developer writes application code. The framework absorbs
everything else.

The starting point — Hello World — ships with a CLI, a configuration
system, structured logging, a plugin framework, and the full capability
graph already in place. Not as stubs to be filled in. As working,
tested, production-grade infrastructure. The application grows into that
structure. It does not bolt things onto a minimal core.

This is not minimalism. Minimalism pushes decisions up to the user.
harness.rs pushes decisions down into layers, then surfaces the results
as pre-assembled capabilities. The user's application is simple because
the layers beneath it are not.

This project is, right now, one person's conviction. The governance
structure described in this document — the approval pipeline, the quorum
ceremony, the M-of-N ratification — is what we are building toward as
the contributor base grows. I use "I" where I am describing what exists.
I use "we" where I am describing what this project commits to becoming.

---

## Non-Goals

Every design document should say what it refuses to do. A project that
cannot name its refusals has not thought hard enough about its scope.
What follows is not a list of features we have not built yet. It is a
list of properties we have deliberately chosen not to optimise for,
with the reason why each refusal follows from the founding sentence.

**We are not trying to be minimal.**
Minimalism is a philosophy that pushes decisions up to the user. You
choose the router. You choose the config format. You wire the pieces
together. The framework stays small by making the application do more
work. harness.rs inverts this: decisions go down into layers, and the
results surface as pre-assembled capabilities. If Hello World and
production software are to have the same shape, that shape must be
complete from the start. A minimal Hello World cannot be the same
shape as a production system — it is, by definition, missing things.
The refusal of minimalism is not a preference. It is a consequence of
the founding sentence.

**We do not leave infrastructure decisions to the application developer.**
A framework that provides primitives and asks the developer to assemble
them is a framework that has outsourced its job. The assembly work is
the boilerplate. The boilerplate is the problem. Asking the developer
to assemble a CLI harness, a config system, and a tracing subscriber
before writing a line of application code is asking them to solve the
problem harness.rs exists to solve. We solve it instead. The developer
writes application code on day one.

**We do not treat runtime performance as the primary constraint at
boot time.**
The capability graph, the type map, the topological sort — these add
overhead at startup that a purely performance-optimised framework would
reject. We accept that overhead because boot time is not the hot path.
An application starts once. It serves requests millions of times.
Spending ten milliseconds at boot to guarantee correct initialisation
is a trade we make without hesitation. We are not willing to trade
correctness for startup speed.

**We do not accept application-level lock-in to harness.rs internals.**
The application depends on capability contracts, not on the
implementation details of the harness that fulfils them. An application
that reaches into harness internals — bypassing the capability system,
depending on private types, coupling to implementation rather than
interface — has created a dependency that makes the recompile guarantee
impossible to honour. We refuse to design APIs that make this
tempting. The framework that saves applications from vendor lock-in
must not itself become the vendor.

**We do not optimise for our own survival.**
Most frameworks treat their own longevity as a goal. We do not. The
goal is the longevity of applications built with harness.rs. If a
better framework exists tomorrow, the right answer for application
developers is to migrate to it. harness.rs should make that migration
as cheap as possible — a recompile for harnesses, a swap for plugins —
not resist it. A framework that is hard to leave is a framework that
has confused its own interests with the interests of the people using
it. We will not make that confusion.

---

## I. Software Longevity

The goal of harness.rs is not its own survival. The goal is the survival
of applications built with it.

This distinction matters more than it might appear. A framework that
optimises for its own longevity tends toward lock-in — making it expensive
to leave, making the application dependent on framework internals, making
migration feel like a rewrite. harness.rs optimises for the opposite: it
should be as easy as possible to replace harness.rs itself, because the
thing worth protecting is the application, not the framework.

The mechanism is marketplace theory. harness.rs does not intend to survive
by being irreplaceable. It intends to survive by being the best current
option in an open market. When something better exists, the market should
move to it. The framework's job is to make that transition as painless as
possible for the application — not to prevent the transition from
happening.

This produces two concrete guarantees:

**The recompile guarantee.** For harnesses — first-party, compiled, deep
integrations — the worst-case migration cost for an application developer
is a recompile. Not a rewrite. The application's own code is untouched.
The harness swaps underneath it. This is a hard engineering commitment.
It means the harness API contract must be stable enough that a new harness
implementing the same capability can be dropped in without the application
knowing. The capability system exists in part to make this possible:
capabilities are the unit of contract, not the implementation that fulfils
them.

**The swap guarantee.** For external plugins — dynamic, runtime-loaded,
language-agnostic — the migration cost is a swap. No recompile. No source
change. Drop in the new plugin, remove the old one, restart. This is a
stronger commitment than the recompile guarantee, and it is what the open
plugin system was always building toward.

The covenant these two guarantees form is this: an application developer
who builds on harness.rs today is making a bet that their application code
will still be running in a form they recognise in 100 years — not because
harness.rs will still exist, but because the guarantee travels with the
application, not with the framework.

The framework that saves applications from vendor lock-in must not itself
become the vendor.

### What the guarantees mean precisely

These guarantees are stated as commitments, not aspirations. A commitment
requires a definition precise enough to be violated. Here is what each
guarantee means in terms that can be checked:

**The recompile guarantee, defined:**
A crate compiled against `harness` v1.x will compile without source
modification against any `harness` v1.y where y > x, with two
exceptions: modules explicitly marked `#[unstable]`, and items
explicitly deprecated per the deprecation policy (§IX). The unit of
contract is the capability ID, not the harness type name. Renaming a
harness type is not a breaking change if the capability ID it provides
remains stable. Changing a capability ID is always a breaking change
regardless of what else stays the same.

*Boundary case:* a harness that provides `rs.framework.cli:parsed-cli@1`
is replaced by a new harness that also provides
`rs.framework.cli:parsed-cli@1`. The application, which depends on the
capability, compiles against the new harness without modification. This
is the guarantee working as intended. If the new harness changes the
capability ID to `rs.framework.cli:parsed-cli@2`, the application must
be updated — that is a breaking change, and the deprecation policy
(§IX) governs how it is announced and when it takes effect.

**The swap guarantee, defined:**
A plugin compiled against `plugin-abi` v1.x will load correctly into
any host compiled against `plugin-abi` v1.y where y > x. The plugin
ABI is versioned independently of the harness API. A plugin swap —
removing one plugin file and adding another — must not require
recompiling the host application or modifying any source file. If a
swap requires a source change, it is not a swap; it is a migration, and
the recompile guarantee governs it instead.

*Boundary case:* a Python plugin providing a language backend is
replaced by a newer version of the same plugin with bug fixes. The
host application is not recompiled. The only required action is
replacing the plugin file and restarting. If the newer plugin changes
its declared capability ID, the host must be updated — that is a
breaking change in the plugin ABI, not a swap.

**What neither guarantee covers:**
Neither guarantee applies to items marked `#[unstable]`. Unstable
items are explicitly outside the stability contract and may change
in any release. Callers that depend on unstable items accept the
risk. A future version of this document will define the criteria
for graduating an item from unstable to stable.

These definitions are a draft. They are precise enough to reason about
but not yet ratified as a stability contract. Formalisation — including
semver mapping for the full ecosystem, the criteria for unstable
graduation, and the interaction with the plugin security model — is
tracked as DOC-032 and required before the document advances past
review.

### The open plugin system

Most extensibility systems have a fixed list of extension points. You can
add new plugins, but you cannot add new *kinds* of plugins. The harness.rs
plugin system is different. It is itself extensible via plugins.

A WASM plugin can register a new plugin backend. A scripting plugin can
register a new scripting runtime. The set of supported programming
languages is open, not closed. Python, Lua, Mojo, or any language that
does not yet exist can be added by dropping in a plugin — no recompilation
of the host binary required. The binary you ship today does not need to
anticipate what languages will matter in five years. It only needs to know
how to load a plugin that teaches it a new language.

This is second-order extensibility: the ability to extend the extension
mechanism itself. It is the architectural requirement that makes the swap
guarantee possible across language backends that do not yet exist.

The performance tradeoff is real and documented, not hidden. A Python
plugin running through a WASM bridge through the native runtime has more
layers than a native Rust plugin. This is a deliberate tradeoff in favour
of longevity and accessibility over maximum throughput. The bridge layer
is the price of the guarantee. It is worth paying.

---

## II. Separation of Concerns

Every application has two kinds of state.

The first kind is framework state: the parsed CLI arguments, the loaded
configuration, the tracing subscriber, the database connection pool. These
are things the framework knows how to produce, in a specific order, with
specific dependencies between them. They are inspectable, structured, and
owned by the framework.

The second kind is application state: whatever your application actually
needs to do its job. This might be a cache, a domain model, a set of
active sessions, a queue of pending work. The framework has no opinion
about its shape. It should not.

harness.rs separates these explicitly. `Context<T>` carries
`framework: FrameworkContext`, owned and managed by the framework, and
`app: T`, owned entirely by the application. The framework never reads or
writes the application's state. Harnesses communicate through
`FrameworkContext`. The application communicates through `T`. The two
do not mix.

This resolves a problem that is easy to underestimate: field-name coupling.
In a framework where harnesses and application state share a single struct,
every harness must know the names of the fields it depends on. Change a
field name, move a field, restructure the state — and the harness breaks.
The harness is coupled to the application's internal structure, which is
exactly the coupling that makes codebases brittle over time.

`CliHarness` works with any application state type because it never touches
state. It deposits `ParsedCli` into `FrameworkContext` and leaves. The
application can have any shape it needs. The harness does not care.

---

## III. Boot-time Correctness

An application should know at boot time whether it can run — not at the
moment it fails.

The standard approach to application startup is optimistic: assemble what
you can, and discover missing pieces when they are needed. This produces
runtime errors that are difficult to diagnose, in production, under load,
at the worst possible time.

harness.rs takes a different position. Harnesses declare, statically, what
capabilities they provide and what capabilities they require. Before any
harness initialises, the framework validates the full dependency graph:
missing capabilities are detected, conflicts are surfaced, cycles are
rejected. If the graph is invalid, the application does not start.
Declaration order is irrelevant — the framework sorts harnesses
topologically and initialises them in the correct order regardless of how
they were registered.

This transforms a class of runtime failures into boot-time guarantees.
A harness that requires a database connection pool will never run before
the pool is available. A configuration harness will never be skipped
because it was registered after the harness that depends on it.

The capability system also provides the stable contract that makes the
recompile guarantee possible. When a harness is replaced, the replacement
declares the same capabilities. The application, which depends on
capabilities rather than on named harnesses, notices nothing.

If a harness fails during initialisation, the application exits. There
is no attempt to recover partially initialised state. A harness that
needs to release resources on failure must do so within its own `init`
before returning the error. The framework does not speculate about the
invariants of an object whose construction was interrupted.

---

## IV. High-Fidelity Diagnostics

An error message is a conversation with a developer under stress.

Most error handling treats errors as implementation details — things to
log, things to catch, things to propagate until something handles them.
harness.rs treats errors as first-class output, with the same care given
to the shape of the error as to the shape of the API that produced it.

The diagnostic architecture has three layers:

**Definition** via SNAFU. Every error type in the ecosystem is a typed,
matchable enum variant with a human-readable display, a machine-readable
code, and structured help text. An error is not a string. It is a value
with a type, and that type can be matched, introspected, and extended.

**Propagation** via error-stack. Error context accumulates as the error
travels up the call stack. By the time an error reaches the user, it
carries the full chain of what happened and where — not just the terminal
failure, but the sequence of decisions that led to it.

**Presentation** via Miette and Problemo. At the terminal, errors render
with source spans, colour, and structured help. Over an API, errors
serialise to RFC 7807 Problem Details — a standard format that API clients
can parse, route, and display without custom handling. The same error,
rendered appropriately for its audience.

This architecture is not theoretical. It is in production use in search-rs,
a high-performance search CLI that uses the full stack: SNAFU error
definitions, LibReport wrapping at the CLI boundary, to_api_error() for
correlation IDs, and Miette for terminal rendering. The design was proven
against a real codebase before being adopted as an ecosystem standard.

The canonical pattern for all ecosystem applications is the two-function
boundary:

```rust
fn run(cli: Cli) -> Result<(), DomainError> {
    // All logic lives here. Typed errors. Ergonomic ?.
}

fn main() -> MietteResult<()> {
    // The boundary. Wrap into LibReport. Add typed hints. Render.
    match run(Cli::parse()) {
        Ok(()) => Ok(()),
        Err(err) => {
            // Type-safe introspection before wrapping
            match &err { ... }
            Err(miette::Report::new(LibReport(Report::new(err))))
        }
    }
}
```

The split is what makes typed introspection possible. You match on the
error before wrapping it, which lets you add per-variant hints — specific,
actionable guidance — without losing the structured error for downstream
reporting.

---

## V. The Living Specification

A specification that cannot be verified is a hope.

Every file generated by engine.rs — the ecosystem's scaffolding tool —
has its behavioural contract verified by automated tests. Tests cover
structure, behaviour, and ecosystem compatibility. When a dependency
upgrades, when a refactor touches generated code, when a new Rust edition
changes default behaviour — the tests catch it before production does.

Generated projects are not snapshots. They are continuously verified
members of the ecosystem. A developer who upgrades harness.rs a year after
starting their project can run the test suite and know immediately whether
anything changed. The tests encode the intent behind every structural
decision, not just the current output.

This closes a loop that most ecosystems leave open: testing applied to
tooling output, not just tooling itself. It is the difference between
a scaffolder that produces code and a scaffolder that produces code it
stands behind.

---

## VI. The Error Boundary

Documentation that cannot be verified against the code it describes is
a liability.

Rust's standard doc comments are untyped: a parameter can be renamed,
removed, or retyped, and the documentation referring to it continues to
compile without complaint. The documentation and the code drift apart
silently, and the drift accelerates as the codebase grows.

harness.rs adopts doxidize as a standard practice across the ecosystem.
The `#[doxidize]` attribute makes it a compile-time error to reference
a non-existent parameter or generic in a doc comment via `@{param}`
syntax. Documentation that refers to a parameter that no longer exists
fails to compile. The refactor and the documentation stay in sync by
construction.

This is a small discipline with a large payoff. Documentation written
with doxidize is documentation that can be trusted after a refactor —
which is the only documentation worth having.

---

## VII. Lifecycle and Deprecation

A framework that ships a deprecation policy on day one makes a statement
about how seriously it takes its users' time.

Most frameworks deprecate informally — a comment in a changelog, a note
in the docs, eventual removal with a major version bump and a migration
guide. The gap between "deprecated" and "gone" is unpredictable, and the
signal reaches users only if they are paying attention.

harness.rs deprecates formally, in three phases:

**Announcement.** The intent to retire is published in the changelog and
in the documentation for the deprecated item. The timeline is stated
explicitly. Users who read release notes will know.

**Warning.** Closer to the retirement date, the deprecated item emits
warnings at `cargo build`, in REST API response headers per RFC 8594
(`Deprecation` and `Sunset`), and in CLI output. Users who do not read
release notes will know.

**Error.** After the retirement date, use of the deprecated item becomes
a hard error. The grace period has ended. The migration path has been
documented since the announcement. There are no surprises.

Changelogs are generated, not hand-maintained. They are accessible via
CLI, REST API, and the `meta` endpoint — not only as a file in a
repository. A developer who wants to know what changed between two
versions should not have to leave their terminal.

---

## VIII. Governance and Ceremony

*This section describes what this project is building toward. The
structures named here activate as the contributor base grows. They are
not current operational procedures. They are commitments about the shape
this project will take — written now so that potential contributors know
exactly what they are joining.*

### How decisions are made today

I decide. I record the reasoning in DEC- entries. The audit trail is
public. Anyone can read it, disagree with it, and raise a counter-argument
as a DOC- entry. If the counter-argument is sound, the decision changes
and a new DEC- entry is written explaining why.

This is not a governance structure. It is a solo project with a public
reasoning trail. The reasoning trail is the beginning of governance, not
a substitute for it.

There is a second problem that the governance structure alone cannot
solve: contributor sustainability. A project with perfect API stability
and a single maintainer is one burnout event away from abandonment.
This is not a theoretical concern — it is the most common cause of
ecosystem collapse. Software longevity requires not just API stability
but a project that can outlive any single contributor. The quorum
ceremony, the M-of-N ratification, and the approval pipeline are
partial answers to this problem: they distribute ownership and make
the reasoning trail legible to someone who joins later. But they
are only as good as the contributors who use them. Growing a
contributor base that can carry the project forward is not a
governance problem. It is a human one, and it requires the same
deliberate attention as any other architectural decision.

### The approval pipeline

As the project grows, decisions will move through a formal pipeline. Each
stage requires everything from prior stages plus:

| Stage    | Additional requirement                                      |
|----------|-------------------------------------------------------------|
| idea     | Captured in IDEAS.md                                        |
| proposal | Written rationale, open questions listed                    |
| draft    | Structure and content present                               |
| alpha    | Associated code exists + git repository exists at declared path |
| beta     | Failing tests exist (specification is ahead of code)        |
| rc-N     | Passing tests exist                                         |
| coverage | ≥ 90% code coverage on associated code                      |
| vote     | Majority vote from authorised signatories                   |
| ceremony | M-of-N quorum ceremony completed                            |
| ratified | ceremony.toml verified, document sealed                     |

The beta stage is intentional and important. Tests that are failing mean
the specification is ahead of the implementation. That is the correct
order. You write the contract before you write the code that fulfils it.
A test suite that passes before the specification is complete is a test
suite that is testing the wrong thing.

Pre-commit hooks will enforce gate requirements. Attempting to advance a
document without meeting its gate is a commit error, not a warning.

### The quorum ceremony

The highest stage of ratification involves a quorum ceremony. A document
at `stage: ceremony-required` cannot advance to `stage: ratified` without
a `ceremony.toml` signed by M-of-N designated keyholders. The CLI knows
how to verify this file. The pre-commit hook rejects advancement without
it.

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

The `notes` field is free-form and required. Force people to write
something human about the moment.

This connects to a concept from cryptographic key management: certificate
authority root key ceremonies, hardware security module initialisation,
Shamir's Secret Sharing. The physical presence requirement combined with
token exchange maps to M-of-N signing — require M out of N designated
keyholders to sign before a document can advance. No single person can
unilaterally ratify.

The social bonding function of ceremony is real and not incidental.
Satoshi Nakamoto understood this — the Bitcoin genesis block has a
newspaper headline embedded in it. That is ceremony. It creates a shared
memory and a point of no return.

The `ceremony` stage is optional in the approval pipeline. Projects that
do not need it never encounter it. Projects that do — security policies,
breaking API changes, governance decisions — have a verifiable, auditable
record that the moment happened and who was present.

---

## A Note on This Document

This document was written at a specific moment, from a specific vantage
point, with specific information. It will be wrong about some things. The
principles will hold; the predictions will not all survive contact with
reality.

When a principle in this document turns out to be wrong, the right
response is to write a DEC- entry explaining what was learned and why the
principle is being revised — not to quietly update the document as if the
original position was never held. The reasoning trail is the point. A
project that revises its principles without explaining why is a project
that cannot be trusted to mean what it says.

This document is itself subject to the approval pipeline. When the project
is ready, ratifying it through the quorum ceremony will be one of the
first acts of collective governance. Until then, it is one person's best
current thinking, offered in good faith, held with appropriate uncertainty.

*— harness.rs, 2026*

---

*Document ID: REG-005*
*Status: alpha*
*Milestone: design-principles-v1*
*Feeds from: DEC-001, DEC-002, DEC-003, DEC-004, DEC-005,*
*            DOC-001, DOC-002, DOC-003, DOC-009, DOC-016,*
*            DOC-020, DOC-025, DOC-028, DOC-029, DOC-031,*
*            DOC-032, DOC-033, DOC-034*
