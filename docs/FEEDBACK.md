# FEEDBACK.md — External Review Log

Captured feedback on design documents from external reviewers and LLMs.
Each entry is dated, rated, and indexed. Recurring themes that reveal design
gaps are promoted to DOC- entries. Positive validation is noted in context.

**Rating scale:** High — Moderate — Low
**Status pipeline:** captured → discussed → actioned → archived

---

## [FB-001] Mistral — Initial design docs review
Date: 2026-02-27
Rating: High
Status: captured
Documents reviewed: DESIGN_PRINCIPLES.md, IDEAS.md, DOCUMENT_REGISTER.md,
                    HARNESS_CONTEXT_DESIGN.md, TODO.md

### Strengths identified

**Philosophical clarity.** The Preface in DESIGN_PRINCIPLES.md was called one
of the best mission statements seen for a framework. The "Hello World and
production software should have the same shape" framing was specifically
highlighted as reframing the problem from minimalism to completeness.

**Marketplace theory** (DEC-005) was called refreshing and rare — explicitly
designing for replaceability rather than irreplaceability.

**Architectural rigour.** The Context<T> separation, capability-driven
ordering, and SNAFU + Miette + Problemo stack were each called production-grade
and worth adopting independently.

**Governance and process.** The approval pipeline's beta stage (failing tests
mean spec is ahead of implementation) and the Quorum Ceremony were both
highlighted as bold and innovative. The DEC- audit trail was called invaluable.

**Developer experience.** "Hitting Meta" was called fantastic and something
most frameworks lack. The Living Specification was called a game-changer.

### Refinements suggested

**Pipeline clarity:** Explicit artifact requirements per stage would help.
Suggests `status: abandoned` or `status: blocked` as additional status values.
→ Promoted to DOC- consideration. The approval pipeline table (DOC-021)
already covers artifact requirements; `blocked` is a valid addition to track.

**Tagging taxonomy:** Current tags are inconsistent. Suggests hierarchical
scheme: Domain / Stage / Impact / Component. Enforce with linting.
→ Valid. Tracked as open question in IDEAS.md.

**Governance process — keyholder selection:** Who decides who the keyholders
are? How are they added or removed? What happens if quorum cannot be achieved?
→ These are intentionally deferred to the governance RFC. The ceremony spec
(DOC-031) covers the mechanics; the authority model is Part A of §VIII
("how decisions are made today") and will grow organically.

**Tooling automation:** Auto-promote DOC- to DEC- when resolved; auto-generate
ceremony.toml templates; static analysis via `cargo harness check`.
→ All valid. `cargo harness check` is particularly strong — should be a DOC-.

**Horizon items — migration paths:** DOC-026 (reflection) and DOC-030 (code.rs)
need clearer integration paths.
→ Acknowledged. Both are correctly in Horizon for this reason.

**Community and adoption:** Suggests CONTRIBUTING.md with guidelines for
submitting DOC- and DEC- entries.
→ Valid. Should be an early deliverable once governance ratification happens.

### Opportunities identified
- Plugin marketplace / registry as the plugin system matures
- `cargo harness` direct integration
- IDE support for real-time capability conflict warnings
- DESIGN_PRINCIPLES.md published as a standalone manifesto

### Reviewer's suggested next steps
1. Finalise and ratify DESIGN_PRINCIPLES.md through Quorum Ceremony
2. Implement docs.rs CLI fully (all document types)
3. Dogfood with a non-trivial application
4. Engage Rust community via blog posts and conference talks

---

## [FB-002] ChatGPT — Initial design docs review
Date: 2026-02-27
Rating: High
Status: captured
Documents reviewed: DESIGN_PRINCIPLES.md, IDEAS.md, DOCUMENT_REGISTER.md

### Strengths identified

**Software longevity as first-class goal.** Called enterprise thinking, rare
in hobby frameworks. The recompile/swap guarantees, deprecation discipline,
and architectural boundaries put this in a different category.

**Architecture intent over features.** "You're not designing a crate. You're
designing a governed system." The guarantees aim to make certain classes of
breakage structurally impossible.

**Boot-time correctness and determinism.** Called one of the most solid ideas.
Eliminating hidden runtime initialisation and guaranteeing deterministic
startup graphs eliminates a huge class of production bugs.

**Deprecation and governance awareness.** Designing policy before scale was
noted as signalling long-horizon thinking.

### Critical concerns raised

**The guarantees are underspecified.** ⚠️ High priority.
"Recompile guarantee" and "swap guarantee" currently feel aspirational rather
than mechanically defined. Specific questions:
- What exactly constitutes a swap boundary?
- Does swap apply to minor versions? Major?
- What is allowed to change between versions?
- What is considered breaking?
→ This is the most actionable criticism. The guarantees need formal
definitions before the document can move from review to ratified.
Promoted to DOC-032.

**High ambition + small team = risk.**
The document explains how stable it will be, but not yet why someone would
choose this over Axum + Tokio + Serde + custom wiring. Stability alone rarely
drives early adoption.
→ Noted. The "10-minute benefit" framing (see below) is the right lens.

**Rigidity vs evolution.**
Risk of freezing the architecture before discovering what people actually need.
Over-constraining early is a common failure mode in designed ecosystems.
→ This is why the Horizon tier exists — to record beliefs without
requiring near-term implementation. The risk is real but the architecture
is aware of it.

**Missing threat model.** Maintainer burnout, bus factor, contributor
onboarding cost, and cognitive load of rules are not addressed.
→ Promoted to DOC-033. Longevity isn't just API stability. It's contributor
sustainability.

### Tightening suggestions

**Convert principles into enforceable rules.** For every guarantee, add:
a concrete example, a failure mode it prevents, and a boundary case.
→ Directly actionable. Feeds DOC-032 (guarantee formalisation).

**Separate vision from spec.** Suggests splitting into:
1. Vision Document
2. Stability & Compatibility Spec
3. Governance Model
4. Contributor Guide
→ This is the natural evolution of DESIGN_PRINCIPLES.md as the project
matures. The current document is correctly a unified vision statement for
this stage. Splitting happens when each part needs to grow independently.

**Add a Non-Goals section.** Strong frameworks define what they refuse to do.
Examples: no macro magic, no runtime reflection, no hidden global state,
no implicit dependency injection.
→ Directly actionable. Should be added to DESIGN_PRINCIPLES.md.
Promoted to DOC-034.

**Define the first tactical win.** "What is the smallest, compelling,
adoptable slice? If someone reads this, what do they build tomorrow?"
→ This is the alpha question. It is what we are now working on.

### Strategic observations
- Currently strongest in enterprise-grade stability (3 of 4 ecosystem
  gravity requirements). Needs one more: killer technical differentiator,
  radical ergonomics improvement, or tooling integration.
- Biggest long-term enemy is not instability — it is feature pressure.
- Difference between "visionary" and "overbuilt" depends on: start narrow,
  enforce invariants early, ship something small and uncompromising.

### Reviewer's framing
"This reads like someone trying to build a Rust-era Spring Framework —
but intentionally disciplined."

---

## [FB-003] GitHub Copilot — Holistic ecosystem analysis
Date: 2026-02-27
Rating: Moderate
Status: captured
Documents reviewed: Full corpus

### Strengths identified

**Constitutional clarity.** The full corpus functions as a living
specification, governance blueprint, and technical architecture simultaneously.
Called extremely rare.

**Unified lexicon.** Terms are consistent across all documents with no
collisions, synonyms, or drift. Called the single strongest predictor of
long-term maintainability.

**Self-reinforcing architecture.** The capability graph, error boundary,
living specification, governance pipeline, and deprecation policy each
enforce their own correctness. Called a rare example of architecture as a
closed loop.

**The documents already behave like the system they describe.** Called the
single most important insight. The corpus is capability-driven, versioned,
validated, governed, extensible, self-documenting, and future-proof.

### Cross-document tensions identified

**Capability versioning is underspecified.** ⚠️ High priority.
Capabilities have a `version: &'static str` but the documents never define:
whether versions follow semver, whether breaking changes are allowed, whether
capabilities can be renamed, whether version bumps require deprecation cycles,
whether two versions of the same capability can coexist.
Called "the single largest missing invariant in the entire corpus."
→ Same concern as FB-002. Feeds DOC-032.

**Plugin security model is implied but not explicit.**
Trust boundaries, isolation guarantees, capability-level permissions, and
malicious plugin containment are not defined.
→ Promoted to DOC-035.

**Governance pipeline is complete but authority is not.**
The pipeline defines how documents advance, but not who can propose, vote,
sign ceremonies, veto, or merge.
→ Intentionally deferred. Correct for solo stage. Must be formalised before
ratification.

**Living specification needs a contract for user-modified files.**
If a user modifies generated files, do the tests still apply? How does the
system distinguish user intent from drift?
→ Promoted to DOC-036.

**Meta system is powerful but undefined at the API boundary.**
The schema of meta responses, how meta interacts with errors.rs, whether
meta is a capability, whether meta is a plugin — all undefined.
→ Promoted to DOC-037.

### Missing items identified
1. Formal capability evolution policy (feeds DOC-032)
2. Plugin security model (DOC-035)
3. Meta as a formal capability (DOC-037)
4. Contract for user-modified generated files (DOC-036)
5. Cross-repo glossary

---

## [FB-004] Anthropic (Claude) — Meta-layer architecture assessment
Date: 2026-02-26
Rating: High
Status: archived
Documents reviewed: DOC-021 through DOC-030

Note: This was the internal review that produced the Near Term / Horizon
split in IDEAS.md and the structured DOC- entries for workflows, Meta,
doxidize, deprecation, changelogs, and code.rs. Archived because its
recommendations have been fully actioned.

Key contributions:
- Near Term / Horizon tier structure
- DOC-021 through DOC-031 formally recorded
- LLM integration for Meta correctly identified as optional backend,
  not core requirement
- code.rs correctly flagged as multi-year research project

---

## Themes across all external reviews

The following concerns appeared in two or more reviews and are considered
confirmed gaps rather than individual opinions:

**[THEME-1] Guarantee formalisation** (FB-001, FB-002, FB-003)
The recompile and swap guarantees need mechanical definitions with boundary
cases before the document can be considered a stability contract.
→ DOC-032

**[THEME-2] Non-goals section** (FB-002, FB-003 implicitly)
What harness.rs refuses to do is as important as what it does.
→ DOC-034

**[THEME-3] First tactical win / alpha slice** (FB-001, FB-002)
The earliest adoptable version needs to be defined concretely.
→ Active work item — this session.

**[THEME-4] Contributor sustainability** (FB-002)
Longevity requires contributor health, not just API stability.
→ DOC-033

**[THEME-5] Plugin security model** (FB-003)
The open plugin system needs a trust and isolation model.
→ DOC-035
