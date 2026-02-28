# Process Rules — harness.rs Ecosystem

## The document system is the source of truth
Before writing code, there must be a DOC- entry.
Before making a decision, there must be a DEC- entry.
Before advancing a document, its gate requirements must be met.
These rules are not suggestions.

## ID assignment
IDs are assigned sequentially and never reused. To get the next ID,
read the highest existing ID of that type in IDEAS.md and increment.
Never guess — always check.

## Gate requirements by stage
| Stage    | Requirements                                                   |
|----------|----------------------------------------------------------------|
| idea     | Entry in IDEAS.md with status: seed                            |
| proposal | Written rationale, open questions listed                       |
| draft    | Structure and content present                                  |
| alpha    | Associated code exists + git repo exists at declared path      |
| beta     | Failing tests exist (spec ahead of implementation)             |
| rc-N     | Passing tests exist                                            |
| coverage | ≥ 90% line coverage                                            |
| vote     | Majority vote from authorised signatories                      |
| ceremony | ceremony.toml signed by M-of-N keyholders                      |
| ratified | ceremony.toml verified, document sealed                        |

**Terminal states (DEC-012) — reachable from any stage:**
| State        | Meaning                                                  |
|--------------|----------------------------------------------------------|
| `archived`   | Completed its purpose. Kept for audit trail. Do not delete. |
| `deprecated` | Must not be followed. Requires `superseded-by` frontmatter. |
| `abandoned`  | No longer being pursued. Not wrong, just stopped.        |

Deprecated documents must include:
```toml
superseded-by      = "DOC-XXX"
deprecated-on      = "YYYY-MM-DD"
deprecation-notice = "One sentence: why, and where to go instead."
```

The beta stage has failing tests BY DESIGN. Do not skip.
The alpha stage requires a git repo (DOC-038). Local-only is acceptable.

## Meeting discipline
- Every working session with a GOAL produces a MEET- entry
- MEET- entries use the standard template (docs/templates/MEET-template.md)
- Minutes are written at the close of the session, not during
- The Summary section is written for the next session's cold boot,
  not for posterity — it must answer "where do we start tomorrow?"

## MEM- documents
- MEM-001.md is Claude's exclusive working memory
- The author does not edit MEM- documents
- If something in MEM-001 prompts a conversation, that conversation
  produces DOC- or DEC- entries in the normal system
- MEM- documents are not subject to the approval pipeline

## GOAL and MEET discipline
- A GOAL is opened when a meaningful objective is identified
- A GOAL closes when its output criteria are met — not before
- A MEET references exactly one GOAL (its primary GOAL)
- A MEET may reference secondary GOALs if work crossed boundaries
- GOAL and MEET entries live in IDEAS.md with REG- entries in the register

## DEC- entries are closed
Once a DEC- entry is written, it does not change. If a decision is
reversed, a new DEC- entry is written explaining the reversal and
referencing the original. The original entry is not modified.

## FAQ- entries are stable
FAQ entries do not evolve. If a FAQ reveals a design gap, promote it
to a DOC- entry. The FAQ entry notes the promotion. The FAQ itself
is not edited.

## CLAUDE.md maintenance
Update CLAUDE.md when:
- A new decision changes the project's direction
- A new tool or command becomes essential
- The current state section becomes stale
- A new rule is adopted that every session needs to know
Keep CLAUDE.md under 300 lines. Move detail to @imported files.
