//! Error types for docs-lib.
//!
//! Follows the errors.rs architecture:
//! - SNAFU definition with Miette #[diagnostic] attributes
//! - SearchError-style: typed, matchable, ergonomic with `?`
//! - Wrapped into LibReport at the CLI boundary (in docs/cli)

use miette::Diagnostic;
use snafu::prelude::*;

#[derive(Debug, Snafu, Diagnostic)]
#[snafu(visibility(pub))]
pub enum DocsError {
    #[snafu(display("Could not read file `{path}`: {source}"))]
    #[diagnostic(
        code(docs::io::read_failed),
        help("Check that the file exists and you have read permissions.")
    )]
    IoRead {
        path:   String,
        source: std::io::Error,
    },

    #[snafu(display("Missing or malformed frontmatter block in `{path}`"))]
    #[diagnostic(
        code(docs::parse::frontmatter_missing),
        help("Frontmatter must be a TOML block between +++ delimiters at the top of the file.")
    )]
    FrontmatterMissing {
        path:   String,
        source: snafu::NoneError,
    },

    #[snafu(display("Failed to parse frontmatter in `{path}`: {source}"))]
    #[diagnostic(
        code(docs::parse::frontmatter_invalid),
        help("Check that all required fields (id, title, status) are present and valid TOML.")
    )]
    FrontmatterParse {
        path:   String,
        source: toml::de::Error,
    },

    #[snafu(display("Invalid document ID `{raw}`"))]
    #[diagnostic(
        code(docs::id::invalid),
        help("Document IDs must be in the form PREFIX-NNN (e.g. DOC-001, REG-012).")
    )]
    InvalidId { raw: String },

    #[snafu(display("Document `{id}` not found"))]
    #[diagnostic(
        code(docs::id::not_found),
        help("Run `doc list` to see all known document IDs.")
    )]
    NotFound { id: String },

    #[snafu(display("Docs directory `{path}` does not exist"))]
    #[diagnostic(
        code(docs::dir::not_found),
        help("Set the DOCS_DIR environment variable or pass --docs-dir to point to your docs folder.")
    )]
    DocsDir { path: String },
}

pub type DocsResult<T> = Result<T, DocsError>;
