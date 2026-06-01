//! Line-based directive-file parser.
//!
//! Conventions: a leading UTF-8 BOM is stripped; `\r` (CRLF) is trimmed; trailing line whitespace
//! is trimmed; blank lines and full-line `#` comments are skipped; line numbers are 1-based over
//! *physical* lines (so errors point at the real line); order is preserved. No nested `@include`.

use crate::core::{parse_as, Action};
use crate::source::{Origin, SourceError, Sourced};
use std::path::Path;

/// Read and parse a directive file.
///
/// # Errors
/// [`SourceError::Io`] if the file can't be read; [`SourceError::Parse`] (with the offending
/// `path:line`) on the first malformed directive.
pub fn parse_file<A: Action>(path: &Path) -> Result<Vec<Sourced<A>>, SourceError> {
    let content = std::fs::read_to_string(path).map_err(|err| SourceError::Io {
        path: path.to_path_buf(),
        err,
    })?;
    parse_str::<A>(&content, path)
}

/// Parse directives from any reader (used for `-D @-` / stdin). `path` is the synthetic name shown
/// in errors (e.g. `<stdin>`).
///
/// # Errors
/// As [`parse_file`].
pub fn parse_reader<A: Action, R: std::io::Read>(
    mut r: R,
    path: &Path,
) -> Result<Vec<Sourced<A>>, SourceError> {
    let mut content = String::new();
    r.read_to_string(&mut content)
        .map_err(|err| SourceError::Io {
            path: path.to_path_buf(),
            err,
        })?;
    parse_str::<A>(&content, path)
}

fn parse_str<A: Action>(content: &str, path: &Path) -> Result<Vec<Sourced<A>>, SourceError> {
    let content = content.strip_prefix('\u{FEFF}').unwrap_or(content);
    let mut out = Vec::new();
    for (idx, raw) in content.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw).trim_end();
        let lead = line.trim_start();
        if lead.is_empty() || lead.starts_with('#') {
            continue;
        }
        let origin = Origin::File {
            path: path.to_path_buf(),
            line: idx + 1,
        };
        let directive = parse_as::<A>(line).map_err(|err| SourceError::Parse {
            origin: origin.clone(),
            err,
        })?;
        out.push(Sourced { origin, directive });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::parse_reader;
    use crate::core::ParseError;
    use crate::source::{Origin, SourceError};
    use std::path::Path;

    fn read(content: &str) -> Vec<crate::source::Sourced> {
        parse_reader::<String, _>(content.as_bytes(), Path::new("t.txt")).unwrap()
    }

    #[test]
    fn comments_blanks_and_line_numbers() {
        let v = read("# header\n\nsuppress:foo\n  # indented comment\nnote:bar\n");
        assert_eq!(v.len(), 2);
        assert_eq!(
            v[0].origin,
            Origin::File {
                path: "t.txt".into(),
                line: 3
            }
        );
        assert_eq!(
            v[1].origin,
            Origin::File {
                path: "t.txt".into(),
                line: 5
            }
        );
        assert_eq!(v[0].directive.action, "suppress");
    }

    #[test]
    fn crlf_and_bom() {
        let v = read("\u{FEFF}suppress:foo\r\nnote:bar\r\n");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].directive.name.as_str(), "foo");
    }

    #[test]
    fn parse_error_carries_line() {
        let err =
            parse_reader::<String, _>("good:x\nbad line\n".as_bytes(), Path::new("rules.txt"))
                .unwrap_err();
        match err {
            SourceError::Parse { origin, err } => {
                assert_eq!(
                    origin,
                    Origin::File {
                        path: "rules.txt".into(),
                        line: 2
                    }
                );
                assert_eq!(err, ParseError::MissingColon);
            }
            SourceError::Io { .. } => panic!("expected a parse error"),
        }
    }

    #[test]
    fn trailing_whitespace_trimmed() {
        let v = read("suppress:foo   \n");
        assert_eq!(v[0].directive.name.as_str(), "foo");
    }
}
