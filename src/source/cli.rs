//! The `-D` flag overload: one flag, two forms.
//!
//! - `-D 'suppress:foo@*/x/*=why'` — an inline directive.
//! - `-D @rules.txt` — a directive file (one per line, [`super::file`] conventions).
//! - `-D @-` — read directives from stdin.
//!
//! A **leading `@` is unconditionally a file**, so a CLI action token must not start with `@`
//! (still reachable via [`crate::parse_as`]). No `clap` dependency — wire [`expand`] into your own
//! argument parser, once per `-D` value.

use crate::core::{Action, parse_as};
use crate::source::{Origin, SourceError, Sourced, file};
use std::path::Path;

/// Expand one `-D` value into zero or more directives.
///
/// # Errors
/// [`SourceError`] on a failed file read or a malformed directive.
pub fn expand<A: Action>(value: &str) -> Result<Vec<Sourced<A>>, SourceError> {
    if let Some(rest) = value.strip_prefix('@') {
        if rest == "-" {
            let stdin = std::io::stdin();
            file::parse_reader::<A, _>(stdin.lock(), Path::new("<stdin>"))
        } else {
            file::parse_file::<A>(Path::new(rest))
        }
    } else {
        let directive = parse_as::<A>(value).map_err(|err| SourceError::Parse {
            origin: Origin::Inline,
            err,
        })?;
        Ok(vec![Sourced {
            origin: Origin::Inline,
            directive,
        }])
    }
}

/// Expand many `-D` values in order, concatenating — pure `+`, **no dedup**.
///
/// # Errors
/// The first [`SourceError`] encountered.
pub fn expand_all<A, I, S>(values: I) -> Result<Vec<Sourced<A>>, SourceError>
where
    A: Action,
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut out = Vec::new();
    for v in values {
        out.extend(expand::<A>(v.as_ref())?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{expand, expand_all};
    use crate::source::{Origin, SourceError};

    #[test]
    fn inline_directive() {
        let v = expand::<String>("suppress:foo").unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].origin, Origin::Inline);
        assert_eq!(v[0].directive.action, "suppress");
    }

    #[test]
    fn inline_parse_error_is_inline_origin() {
        match expand::<String>("a=b:c").unwrap_err() {
            SourceError::Parse { origin, .. } => assert_eq!(origin, Origin::Inline),
            SourceError::Io { .. } => panic!("expected parse error"),
        }
    }

    #[test]
    fn missing_file_is_io_error() {
        let err = expand::<String>("@/no/such/directiva/file.txt").unwrap_err();
        assert!(matches!(err, SourceError::Io { .. }));
    }

    // pure concatenation, no dedup: the same inline directive twice yields two entries.
    #[test]
    fn no_dedup_on_concat() {
        let v = expand_all::<String, _, _>(["suppress:foo", "suppress:foo"]).unwrap();
        assert_eq!(v.len(), 2);
    }
}
