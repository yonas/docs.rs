# Testing Conventions — harness.rs Ecosystem

## Philosophy
Tests encode intent, not just current behaviour. A test that passes
because the code happens to work is worth less than a test that would
catch the code becoming wrong. Write tests for the contract, not the
implementation.

The Living Specification (DOC-016) extends this: generated files are
also under test. If engine.rs generates it, there is a test for it.

## Test organisation
```
src/
  lib.rs
  ...
tests/
  integration/
    mod.rs
    capability_graph.rs   ← one file per integration concern
    error_boundary.rs
    ...
```

Unit tests live in `#[cfg(test)]` modules at the bottom of the file
they test. Integration tests live in `tests/`. Generated file contracts
live in `tests/generated/`.

## Naming convention
```rust
#[test]
fn <unit_under_test>_<condition>_<expected_outcome>() { ... }

// Examples:
fn capability_graph_with_missing_dependency_returns_error() { ... }
fn context_framework_state_is_inaccessible_to_app() { ... }
fn harness_init_failure_drops_app_state() { ... }
```

## The beta gate rule (DOC-021)
Tests at the beta stage are expected to FAIL. This is correct and
intentional — the specification is ahead of the implementation.
A test suite that passes before the specification is complete is testing
the wrong thing. Never skip or stub a test just to make CI green at
the beta stage.

## Required coverage
- Alpha: no coverage requirement (code exists, tests may fail)
- Beta: tests exist and fail (spec ahead of implementation)
- RC: tests pass
- Coverage gate: ≥ 90% line coverage on associated code (`cargo tarpaulin`)

## Harness testing
- Test each harness in isolation with a mock FrameworkContext
- Test the capability graph with at least: happy path, missing dependency,
  circular dependency, conflict without prefer, conflict with prefer
- Test init failure drops T (the exit-on-failure guarantee)
- Test that framework state is never readable from app state T

## Error testing
Every public error variant must have a test that:
1. Produces the error via the documented failure path
2. Verifies the SNAFU display message
3. Verifies the Miette diagnostic code
4. Verifies the help text is non-empty

## Generated file testing (Living Specification)
Generated sections are delimited by `// @generated — do not modify`.
Tests apply only to marked sections. Test fixture workflow:
```
tests/fixtures/<template_name>/
  input.toml        ← engine.rs configuration
  expected/         ← expected generated file tree
    src/lib.rs
    Cargo.toml
    ...
```
Run with `cargo test --test generated`.

## IMPORTANT
- `#[ignore]` requires a comment explaining why and a linked TODO-
- No `sleep()` in tests — use channels or condition variables
- No test order dependencies — every test must be able to run in isolation
- `cargo test` must pass before any PR is opened
