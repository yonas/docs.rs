//! doc — documentation CMS CLI
//!
//! Searches and manages plain Markdown files with TOML frontmatter.
//! The Markdown files are always the source of truth. No database.
//!
//! # Commands
//!
//! ```text
//! doc list                            # all documents
//! doc list --status seed              # filter by status
//! doc list --tag software-longevity   # filter by tag
//! doc list --kind doc                 # filter by ID kind
//! doc search "plugin extensibility"   # full-text body search
//! doc show DOC-001                    # show a document in full
//! doc edit DOC-001                    # open in $EDITOR
//! doc new idea                        # scaffold a new DOC- entry
//! doc new rfc                         # scaffold a new RFC- entry
//! doc new dec                         # scaffold a new DEC- entry
//! doc status DOC-001 explored         # update the status field
//! ```
//!
//! # Error handling
//! Follows the search-rs boundary pattern:
//!   run() → Result<_, DocsError>  (typed, ergonomic with ?)
//!   main() → MietteResult<()>     (wraps into LibReport for rendering)

use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

use clap::{Parser, Subcommand, ValueEnum};
use colored::Colorize;
use docs_lib::{
    Document, DocumentIndex, DocumentStatus, DocsError, DocsResult, IdKind, Query,
};
use errors_lib::{LibReport, rootcause::Report};
use miette::Result as MietteResult;

// ---------------------------------------------------------------------------
// CLI definition
// ---------------------------------------------------------------------------

#[derive(Parser, Debug)]
#[command(
    name    = "doc",
    version,
    about   = "Documentation CMS — search and manage Markdown+frontmatter files",
    long_about = "Manages plain Markdown files with TOML frontmatter. \
                  The files are always the source of truth. No database.",
)]
struct Cli {
    /// Path to the docs directory [default: DOCS_DIR env var or ./docs]
    #[arg(long, global = true, env = "DOCS_DIR")]
    docs_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: DocCommand,
}

#[derive(Subcommand, Debug)]
enum DocCommand {
    /// List documents, optionally filtered
    List {
        #[arg(long)]
        status: Option<StatusArg>,
        #[arg(long)]
        tag:    Option<String>,
        #[arg(long)]
        kind:   Option<KindArg>,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Full-text search across document titles and bodies
    Search {
        query: String,
        #[arg(long)]
        status: Option<StatusArg>,
        #[arg(long)]
        tag:    Option<String>,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Show a single document in full
    Show {
        id: String,
    },
    /// Open a document in $EDITOR
    Edit {
        id: String,
    },
    /// Scaffold a new document entry
    New {
        #[arg(value_enum)]
        kind: KindArg,
        /// Optional title (can be set later)
        title: Option<String>,
    },
    /// Update a document's status field
    Status {
        id:     String,
        status: StatusArg,
    },
}

#[derive(Debug, Clone, ValueEnum)]
enum KindArg {
    Doc, Reg, Rfc, Dec,
}

impl From<KindArg> for IdKind {
    fn from(k: KindArg) -> Self {
        match k {
            KindArg::Doc => IdKind::Doc,
            KindArg::Reg => IdKind::Reg,
            KindArg::Rfc => IdKind::Rfc,
            KindArg::Dec => IdKind::Dec,
        }
    }
}

#[derive(Debug, Clone, ValueEnum)]
enum StatusArg {
    Seed, Explored, Resolved, Promoted, Published,
    Planned, Drafting, Review, Approved, Living, Archived,
}

impl From<StatusArg> for DocumentStatus {
    fn from(s: StatusArg) -> Self {
        match s {
            StatusArg::Seed      => DocumentStatus::Seed,
            StatusArg::Explored  => DocumentStatus::Explored,
            StatusArg::Resolved  => DocumentStatus::Resolved,
            StatusArg::Promoted  => DocumentStatus::Promoted,
            StatusArg::Published => DocumentStatus::Published,
            StatusArg::Planned   => DocumentStatus::Planned,
            StatusArg::Drafting  => DocumentStatus::Drafting,
            StatusArg::Review    => DocumentStatus::Review,
            StatusArg::Approved  => DocumentStatus::Approved,
            StatusArg::Living    => DocumentStatus::Living,
            StatusArg::Archived  => DocumentStatus::Archived,
        }
    }
}

// ---------------------------------------------------------------------------
// run() — all logic, typed DocsError, ergonomic ?
// ---------------------------------------------------------------------------

fn run(cli: Cli) -> DocsResult<()> {
    let docs_dir = resolve_docs_dir(cli.docs_dir);
    let index    = DocumentIndex::build(&docs_dir)?;

    match cli.command {
        DocCommand::List { status, tag, kind, json } => {
            let mut q = Query::new();
            if let Some(s) = status { q = q.status(s.into()); }
            if let Some(t) = tag    { q = q.tag(t); }
            if let Some(k) = kind   { q = q.kind(k.into()); }

            let results = q.run(&index);

            if json {
                print_json_list(&results);
            } else {
                print_list(&results, &index);
            }
        }

        DocCommand::Search { query, status, tag, json } => {
            let mut q = Query::new().text(&query);
            if let Some(s) = status { q = q.status(s.into()); }
            if let Some(t) = tag    { q = q.tag(t); }

            let results = q.run(&index);

            if json {
                print_json_list(&results);
            } else {
                println!(
                    "{} {} {} {}",
                    "Search:".cyan().bold(),
                    query.bold(),
                    "—".dimmed(),
                    format!("{} result(s)", results.len()).green(),
                );
                println!("{}", "─".repeat(60).dimmed());
                print_list(&results, &index);
            }
        }

        DocCommand::Show { id } => {
            let doc = index.get(&id)
                .ok_or_else(|| DocsError::NotFound { id: id.clone() })?;
            print_document(doc);
        }

        DocCommand::Edit { id } => {
            let doc = index.get(&id)
                .ok_or_else(|| DocsError::NotFound { id: id.clone() })?;
            open_editor(&doc.path)?;
        }

        DocCommand::New { kind, title } => {
            let next_id = next_id_for_kind(&index, &kind.clone().into());
            let title   = title.unwrap_or_else(|| "Untitled".to_string());
            let uuid    = uuid::Uuid::new_v4().to_string();
            let today   = chrono::Local::now().format("%Y-%m-%d").to_string();
            let kind_str = IdKind::from(kind).to_string().to_lowercase();

            let filename = format!("{next_id}.md");
            let path     = docs_dir.join(&filename);

            let default_status = match IdKind::from(KindArg::Doc) {
                IdKind::Doc => "seed",
                _           => "planned",
            };

            let content = format!(
r#"+++
id         = "{next_id}"
uuid       = "{uuid}"
title      = "{title}"
status     = "{default_status}"
tags       = []
category   = ""
created    = "{today}"
modified   = "{today}"
depends_on = []
blocks     = []
+++

<!-- Write your content here -->
"#
            );

            std::fs::write(&path, &content)
                .map_err(|e| DocsError::IoRead {
                    path: path.display().to_string(),
                    source: e,
                })?;

            println!(
                "{} {} ({})",
                "Created:".green().bold(),
                next_id,
                path.display()
            );

            open_editor(&path)?;
        }

        DocCommand::Status { id, status } => {
            let doc = index.get(&id)
                .ok_or_else(|| DocsError::NotFound { id: id.clone() })?;

            let new_status = DocumentStatus::from(status);
            let path       = doc.path.clone();

            let raw = std::fs::read_to_string(&path)
                .map_err(|e| DocsError::IoRead {
                    path: path.display().to_string(),
                    source: e,
                })?;

            // Replace the status line in the frontmatter block.
            let old_status_line = format!("status     = \"{}\"", doc.status());
            let new_status_line = format!("status     = \"{}\"", new_status);
            let updated = raw.replace(&old_status_line, &new_status_line);

            std::fs::write(&path, updated)
                .map_err(|e| DocsError::IoRead {
                    path: path.display().to_string(),
                    source: e,
                })?;

            println!(
                "{} {} → {}",
                id.bold(),
                doc.status().to_string().yellow(),
                new_status.to_string().green(),
            );
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn resolve_docs_dir(arg: Option<PathBuf>) -> PathBuf {
    arg.unwrap_or_else(|| PathBuf::from("docs"))
}

fn next_id_for_kind(index: &DocumentIndex, kind: &IdKind) -> String {
    let max = index
        .iter()
        .filter(|d| &d.id().kind == kind)
        .map(|d| d.id().number)
        .max()
        .unwrap_or(0);
    format!("{}-{:03}", kind, max + 1)
}

fn open_editor(path: &Path) -> DocsResult<()> {
    let editor = env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
    Command::new(&editor)
        .arg(path)
        .status()
        .map_err(|e| DocsError::IoRead {
            path: editor,
            source: e,
        })?;
    Ok(())
}

fn print_list(docs: &[&Document], index: &DocumentIndex) {
    if docs.is_empty() {
        println!("{}", "No documents matched.".dimmed());
        return;
    }
    println!(
        "{:>8}  {:10}  {}",
        "ID".bold(),
        "STATUS".bold(),
        "TITLE".bold(),
    );
    println!("{}", "─".repeat(60).dimmed());
    for doc in docs {
        let status_col = match doc.status() {
            DocumentStatus::Seed     => doc.status().to_string().yellow(),
            DocumentStatus::Approved | DocumentStatus::Living => {
                doc.status().to_string().green()
            }
            DocumentStatus::Archived => doc.status().to_string().dimmed(),
            _ => doc.status().to_string().cyan(),
        };
        println!(
            "{:>8}  {:10}  {}",
            doc.id().to_string().bold(),
            status_col,
            doc.title(),
        );
    }
    println!("{}", "─".repeat(60).dimmed());
    println!("{} document(s)", docs.len());
}

fn print_document(doc: &Document) {
    println!();
    println!("{}", doc.id().to_string().bold().cyan());
    println!("{}", doc.title().bold());
    println!("{}", "─".repeat(60).dimmed());
    println!("Status:   {}", doc.status().to_string().yellow());
    if !doc.tags().is_empty() {
        println!("Tags:     {}", doc.tags().join(", ").dimmed());
    }
    if !doc.frontmatter.depends_on.is_empty() {
        println!("Depends:  {}", doc.frontmatter.depends_on.join(", "));
    }
    if !doc.frontmatter.blocks.is_empty() {
        println!("Blocks:   {}", doc.frontmatter.blocks.join(", "));
    }
    println!("File:     {}", doc.path.display().to_string().dimmed());
    println!();
    println!("{}", doc.body);
}

fn print_json_list(docs: &[&Document]) {
    let entries: Vec<_> = docs.iter().map(|d| {
        serde_json::json!({
            "id":     d.id().to_string(),
            "title":  d.title(),
            "status": d.status().to_string(),
            "tags":   d.tags(),
            "path":   d.path.display().to_string(),
        })
    }).collect();
    println!("{}", serde_json::to_string_pretty(&entries)
        .unwrap_or_else(|_| "[]".to_string()));
}

// ---------------------------------------------------------------------------
// main() — the boundary: wraps DocsError into LibReport for rendering
// ---------------------------------------------------------------------------

fn main() -> MietteResult<()> {
    miette::set_panic_hook();

    let cli = Cli::parse();

    match run(cli) {
        Ok(()) => Ok(()),
        Err(err) => {
            // Typed hints before wrapping
            match &err {
                DocsError::NotFound { id } => {
                    eprintln!(
                        "Hint: `{id}` was not found. Run `doc list` to see all IDs."
                    );
                }
                DocsError::DocsDir { path } => {
                    eprintln!(
                        "Hint: set DOCS_DIR or pass --docs-dir to point to `{path}`"
                    );
                }
                _ => {}
            }

            let report  = LibReport(Report::new(err));
            let api_err = report.to_api_error();
            eprintln!("\n[Diagnostic ID: {}]", api_err.correlation_id);

            Err(miette::Report::new(report))
        }
    }
}
