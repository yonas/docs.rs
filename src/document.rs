//! Document model.
//!
//! Every Markdown file in the docs directory is a [`Document`].
//! Fields map 1:1 to TOML frontmatter keys between `+++` delimiters.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::errors::{DocsResult, FrontmatterParseSnafu, FrontmatterMissingSnafu, IoReadSnafu};

// ---------------------------------------------------------------------------
// ID kind
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum IdKind {
    /// Idea, observation, constraint, or open question.
    Doc,
    /// Registered document (in DOCUMENT_REGISTER.md).
    Reg,
    /// Technical proposal.
    Rfc,
    /// Decision record (what was chosen and why).
    Dec,
}

impl std::fmt::Display for IdKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IdKind::Doc => write!(f, "DOC"),
            IdKind::Reg => write!(f, "REG"),
            IdKind::Rfc => write!(f, "RFC"),
            IdKind::Dec => write!(f, "DEC"),
        }
    }
}

// ---------------------------------------------------------------------------
// DocumentId — e.g. "DOC-001"
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentId {
    pub kind:   IdKind,
    pub number: u32,
}

impl DocumentId {
    pub fn parse(s: &str) -> Option<Self> {
        let (prefix, num) = s.split_once('-')?;
        let kind = match prefix.to_uppercase().as_str() {
            "DOC" => IdKind::Doc,
            "REG" => IdKind::Reg,
            "RFC" => IdKind::Rfc,
            "DEC" => IdKind::Dec,
            _     => return None,
        };
        Some(Self { kind, number: num.parse().ok()? })
    }
}

impl std::fmt::Display for DocumentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{:03}", self.kind, self.number)
    }
}

impl<'de> Deserialize<'de> for DocumentId {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        DocumentId::parse(&s)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid document ID: `{s}`")))
    }
}

impl Serialize for DocumentId {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

// ---------------------------------------------------------------------------
// DocumentStatus
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocumentStatus {
    // IDEAS.md pipeline
    Seed, Explored, Resolved, Promoted, Published,
    // DOCUMENT_REGISTER.md pipeline
    Planned, Drafting, Review, Approved, Living, Archived,
}

impl std::fmt::Display for DocumentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            DocumentStatus::Seed      => "seed",
            DocumentStatus::Explored  => "explored",
            DocumentStatus::Resolved  => "resolved",
            DocumentStatus::Promoted  => "promoted",
            DocumentStatus::Published => "published",
            DocumentStatus::Planned   => "planned",
            DocumentStatus::Drafting  => "drafting",
            DocumentStatus::Review    => "review",
            DocumentStatus::Approved  => "approved",
            DocumentStatus::Living    => "living",
            DocumentStatus::Archived  => "archived",
        };
        write!(f, "{s}")
    }
}

// ---------------------------------------------------------------------------
// Frontmatter
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Frontmatter {
    pub id:         DocumentId,
    pub uuid:       Option<String>,
    pub title:      String,
    pub status:     DocumentStatus,
    #[serde(default)]
    pub tags:       Vec<String>,
    pub category:   Option<String>,
    pub created:    Option<String>,
    pub modified:   Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub blocks:     Vec<String>,
    pub location:   Option<String>,
    #[serde(default)]
    pub feeds_from: Vec<String>,
    /// Absorbs any future frontmatter fields without breaking parsing.
    #[serde(flatten)]
    pub extra:      std::collections::HashMap<String, toml::Value>,
}

// ---------------------------------------------------------------------------
// Document
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Document {
    pub frontmatter: Frontmatter,
    /// Markdown body — everything after the closing `+++`.
    pub body:        String,
    /// The file this document was loaded from.
    pub path:        PathBuf,
}

impl Document {
    /// Parse a Markdown file with `+++` TOML frontmatter.
    pub fn from_file(path: &std::path::Path) -> DocsResult<Self> {
        use snafu::ResultExt;
        let raw = std::fs::read_to_string(path)
            .context(IoReadSnafu { path: path.display().to_string() })?;
        Self::from_str(&raw, path.to_path_buf())
    }

    /// Parse a document from a raw string.
    pub fn from_str(content: &str, path: PathBuf) -> DocsResult<Self> {
        use snafu::ResultExt;
        let content = content.trim_start();
        let path_s  = path.display().to_string();

        let rest = content.strip_prefix("+++\n")
            .ok_or_else(|| snafu::NoneError)
            .context(FrontmatterMissingSnafu { path: path_s.clone() })?;

        let end = rest.find("\n+++")
            .ok_or_else(|| snafu::NoneError)
            .context(FrontmatterMissingSnafu { path: path_s.clone() })?;

        let fm_str = &rest[..end];
        let body   = rest[end + 4..].trim_start().to_string();

        let frontmatter: Frontmatter = toml::from_str(fm_str)
            .context(FrontmatterParseSnafu { path: path_s })?;

        Ok(Self { frontmatter, body, path })
    }

    pub fn id(&self)     -> &DocumentId     { &self.frontmatter.id }
    pub fn title(&self)  -> &str            { &self.frontmatter.title }
    pub fn status(&self) -> &DocumentStatus { &self.frontmatter.status }
    pub fn tags(&self)   -> &[String]       { &self.frontmatter.tags }

    /// One-line summary for list views.
    pub fn summary_line(&self) -> String {
        format!(
            "[{}] {} — {}",
            self.frontmatter.id,
            self.frontmatter.title,
            self.frontmatter.status,
        )
    }
}
