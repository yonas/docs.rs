//! Structured query layer.
//!
//! A [`Query`] is a set of optional filters applied against a [`DocumentIndex`].
//! All active filters are ANDed — a document must satisfy every filter to match.
//!
//! # Examples
//! ```rust,ignore
//! let results = Query::new()
//!     .status("seed")
//!     .tag("software-longevity")
//!     .run(&index);
//! ```

use crate::{Document, DocumentIndex, DocumentStatus, IdKind};

/// A structured query against a [`DocumentIndex`].
///
/// Build with method chaining, execute with [`Query::run`].
#[derive(Debug, Default)]
pub struct Query {
    /// Match a specific document ID (e.g. `"DOC-001"`).
    pub id:       Option<String>,
    /// Match documents of a specific ID kind (DOC, REG, RFC, DEC).
    pub kind:     Option<IdKind>,
    /// Match documents with this status.
    pub status:   Option<DocumentStatus>,
    /// Match documents that carry this tag (case-insensitive).
    pub tag:      Option<String>,
    /// Match documents in this category.
    pub category: Option<String>,
    /// Match documents whose title or body contains this substring.
    pub text:     Option<String>,
    /// Match documents created on or after this date (YYYY-MM-DD).
    pub since:    Option<String>,
    /// Match documents that block the given ID.
    pub blocks:   Option<String>,
    /// Match documents that depend on the given ID.
    pub depends:  Option<String>,
}

impl Query {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into()); self
    }

    pub fn kind(mut self, kind: IdKind) -> Self {
        self.kind = Some(kind); self
    }

    pub fn status(mut self, status: DocumentStatus) -> Self {
        self.status = Some(status); self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into()); self
    }

    pub fn category(mut self, cat: impl Into<String>) -> Self {
        self.category = Some(cat.into()); self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into()); self
    }

    pub fn since(mut self, date: impl Into<String>) -> Self {
        self.since = Some(date.into()); self
    }

    pub fn blocks(mut self, id: impl Into<String>) -> Self {
        self.blocks = Some(id.into()); self
    }

    pub fn depends_on(mut self, id: impl Into<String>) -> Self {
        self.depends = Some(id.into()); self
    }

    /// Execute the query against an index and return matching documents.
    ///
    /// Results are in stable index order (sorted by kind + number).
    ///
    /// # Note on text search
    /// The `text` filter currently uses a naive substring match on the body.
    /// Once `search-rs/lib` is available as a dependency, this will be
    /// replaced with `KrepEngine` for Pomsky patterns and mmap scanning.
    pub fn run<'a>(&self, index: &'a DocumentIndex) -> Vec<&'a Document> {
        index
            .iter()
            .filter(|doc| self.matches(doc))
            .collect()
    }

    fn matches(&self, doc: &Document) -> bool {
        let fm = &doc.frontmatter;

        if let Some(ref id) = self.id {
            if doc.id().to_string().to_uppercase() != id.to_uppercase() {
                return false;
            }
        }

        if let Some(ref kind) = self.kind {
            if &doc.id().kind != kind {
                return false;
            }
        }

        if let Some(ref status) = self.status {
            if doc.status() != status {
                return false;
            }
        }

        if let Some(ref tag) = self.tag {
            let tag_lower = tag.to_lowercase();
            if !fm.tags.iter().any(|t| t.to_lowercase() == tag_lower) {
                return false;
            }
        }

        if let Some(ref cat) = self.category {
            match &fm.category {
                Some(c) if c.to_lowercase() == cat.to_lowercase() => {}
                _ => return false,
            }
        }

        if let Some(ref text) = self.text {
            let text_lower = text.to_lowercase();
            let in_title   = fm.title.to_lowercase().contains(&text_lower);
            let in_body    = doc.body.to_lowercase().contains(&text_lower);
            // TODO: replace with KrepEngine once search-rs/lib is a dependency
            if !in_title && !in_body {
                return false;
            }
        }

        if let Some(ref since) = self.since {
            match &fm.created {
                Some(c) if c.as_str() >= since.as_str() => {}
                _ => return false,
            }
        }

        if let Some(ref blocks_id) = self.blocks {
            let id_upper = blocks_id.to_uppercase();
            if !fm.blocks.iter().any(|b| b.to_uppercase() == id_upper) {
                return false;
            }
        }

        if let Some(ref dep_id) = self.depends {
            let id_upper = dep_id.to_uppercase();
            if !fm.depends_on.iter().any(|d| d.to_uppercase() == id_upper) {
                return false;
            }
        }

        true
    }
}
