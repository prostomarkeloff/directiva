//! Ingestion: turn `-D` flag values (inline directives or `@file` references) and directive files
//! into parsed directives, tagged with where they came from. Pure concatenation, **no dedup** —
//! duplicates are the caller's responsibility.
//!
//! No `clap` dependency: a tool wires [`cli::expand`] into its own argument parser.

use crate::core::{Directive, ParseError};
use std::path::PathBuf;

pub mod cli;
pub mod file;

/// Where a directive came from — for line-accurate error reporting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A directive given directly on the command line (`-D '…'`).
    Inline,
    /// A directive read from a file (`-D @path`), 1-based line number. The synthetic path
    /// `<stdin>` is used for `-D @-`.
    File { path: PathBuf, line: usize },
}

impl std::fmt::Display for Origin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Inline => f.write_str("<inline>"),
            Self::File { path, line } => write!(f, "{}:{line}", path.display()),
        }
    }
}

/// A parsed directive plus its [`Origin`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sourced<A = String> {
    pub origin: Origin,
    pub directive: Directive<A>,
}

/// Anything that can go wrong while ingesting.
#[derive(Debug)]
pub enum SourceError {
    /// Reading a `@file` (or stdin) failed.
    Io { path: PathBuf, err: std::io::Error },
    /// A directive line failed to parse; `origin` points at the exact source.
    Parse { origin: Origin, err: ParseError },
}

impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, err } => write!(f, "{}: {err}", path.display()),
            Self::Parse { origin, err } => write!(f, "{origin}: {err}"),
        }
    }
}

impl std::error::Error for SourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { err, .. } => Some(err),
            Self::Parse { err, .. } => Some(err),
        }
    }
}
