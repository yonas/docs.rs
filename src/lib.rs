//! docs-lib
//!
//! Core library for the docs.rs documentation CMS.
//!
//! Parses Markdown files with `+++` TOML frontmatter into typed [`Document`]
//! structs and provides a structured query layer for filtering and searching.
//!
//! # Architecture
//!
//! ```text
//! Markdown files (source of truth)
//!   └── FrontmatterParser  — splits +++ blocks, deserialises TOML fields
//!         └── DocumentIndex  — in-memory index, rebuilt on demand
//!               └── Query    — field-scoped filters (id, tag, status, ...)
//!                     └── search-rs KrepEngine  — body text search (future)
//! ```
//!
//! The search backend is intentionally left as a seam for `search-rs/lib`.
//! Once repos are co-located, `KrepEngine` replaces the naive body scanner.
//!
//! # Frontmatter schema
//! ```toml
//! +++
//! id         = "DOC-001"
//! uuid       = "f47ac10b-58cc-4372-a567-0e02b2c3d479"
//! title      = "The plugin system is itself extensible"
//! status     = "seed"
//! tags       = ["design-principles", "plugin-framework"]
//! category   = "design"
//! created    = "2026-02-26"
//! modified   = "2026-02-26"
//! depends_on = []
//! blocks     = ["REG-005"]
//! +++
//!
//! Body text here.
//! ```

pub mod document;
pub mod errors;
pub mod index;
pub mod query;

pub use document::{Document, DocumentId, DocumentStatus, Frontmatter, IdKind};
pub use errors::{DocsError, DocsResult};
pub use index::DocumentIndex;
pub use query::Query;
