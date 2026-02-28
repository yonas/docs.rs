//! Document index.
//!
//! Walks a directory, parses every `*.md` file as a [`Document`], and
//! builds an in-memory index keyed by [`DocumentId`].
//!
//! The index is rebuilt on demand — no database, no lock-in.
//! The Markdown files are always the source of truth.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use walkdir::WalkDir;

use crate::{
    Document, DocumentId,
    errors::{DocsDir, DocsResult},
};

pub struct DocumentIndex {
    /// All documents, ordered by discovery (directory walk order).
    pub documents: Vec<Document>,
    /// Fast lookup by document ID.
    by_id: HashMap<String, usize>,
    /// The directory this index was built from.
    pub root: PathBuf,
}

impl DocumentIndex {
    /// Build an index from all `*.md` files under `root`.
    ///
    /// Files that fail to parse are skipped with a warning on stderr rather
    /// than failing the entire index build — a single malformed file should
    /// not prevent you from searching the rest.
    pub fn build(root: &Path) -> DocsResult<Self> {
        use snafu::ensure;

        ensure!(root.is_dir(), DocsDir { path: root.display().to_string() });

        let mut documents = Vec::new();
        let mut by_id     = HashMap::new();

        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_type().is_file()
                    && e.path().extension().is_some_and(|ext| ext == "md")
            })
        {
            match Document::from_file(entry.path()) {
                Ok(doc) => {
                    let key = doc.id().to_string();
                    let idx = documents.len();
                    by_id.insert(key, idx);
                    documents.push(doc);
                }
                Err(e) => {
                    eprintln!(
                        "warn: skipping {} — {e}",
                        entry.path().display()
                    );
                }
            }
        }

        // Sort by ID number within each kind for stable output.
        documents.sort_by(|a, b| {
            let ak = a.id().kind.to_string();
            let bk = b.id().kind.to_string();
            ak.cmp(&bk).then(a.id().number.cmp(&b.id().number))
        });

        // Rebuild by_id after sort.
        by_id.clear();
        for (i, doc) in documents.iter().enumerate() {
            by_id.insert(doc.id().to_string(), i);
        }

        Ok(Self { documents, by_id, root: root.to_path_buf() })
    }

    /// Look up a document by its string ID (e.g. `"DOC-001"`).
    pub fn get(&self, id: &str) -> Option<&Document> {
        let id = DocumentId::parse(id)?.to_string();
        self.by_id.get(&id).map(|&i| &self.documents[i])
    }

    /// Iterate over all documents.
    pub fn iter(&self) -> impl Iterator<Item = &Document> {
        self.documents.iter()
    }

    pub fn len(&self) -> usize {
        self.documents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }
}
