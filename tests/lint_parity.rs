//! End-to-end smoke test of the public surface: ingest `-D`-style values via `source::cli`, then
//! apply them with the `lint` pack.

use directiva::lint::{self, LintAction, Severity};
use directiva::source::cli;
use directiva::{Pattern, Target};

/// A lint-style target: a kind, one-or-more (alias) names, and member file paths.
struct Finding {
    kind: &'static str,
    names: Vec<&'static str>,
    files: Vec<&'static str>,
}

impl Target for Finding {
    fn qualifier(&self) -> Option<&str> {
        Some(self.kind)
    }
    fn matches_name(&self, p: &Pattern) -> bool {
        self.names.iter().any(|n| p.matches(n)) || p.matches(&self.names.join("/"))
    }
    fn matches_scope(&self, p: &Pattern) -> bool {
        self.files.iter().any(|f| p.matches(f))
    }
}

fn directives() -> Vec<directiva::Directive<LintAction>> {
    cli::expand_all::<LintAction, _, _>([
        "de-escalate:<method>get_*@*/tests/*=test fixtures",
        "suppress:<function>init@*/vendor/*=vendored copy",
        "set:max-name-group=256",
    ])
    .unwrap()
    .into_iter()
    .map(|s| s.directive)
    .collect()
}

#[test]
fn deescalates_test_method_with_note() {
    let d = directives();
    let f = Finding {
        kind: "method",
        names: vec!["get_user"],
        files: vec!["src/tests/api.rs"],
    };
    let out = lint::fold(Severity::Error, &f, &d);
    assert_eq!(out.severity, Severity::Warning);
    assert!(!out.dropped);
    assert_eq!(out.notes, vec!["test fixtures".to_owned()]);
}

#[test]
fn suppresses_vendored_function() {
    let d = directives();
    let g = Finding {
        kind: "function",
        names: vec!["init"],
        files: vec!["src/vendor/x.rs"],
    };
    let out = lint::fold(Severity::Error, &g, &d);
    assert!(out.dropped);
    assert_eq!(out.notes, vec!["vendored copy".to_owned()]);
}

#[test]
fn untouched_finding_keeps_severity() {
    let d = directives();
    // wrong kind for the de-escalate, wrong path for the suppress → no rule applies
    let f = Finding {
        kind: "function",
        names: vec!["get_user"],
        files: vec!["src/api.rs"],
    };
    let out = lint::fold(Severity::Error, &f, &d);
    assert_eq!(out.severity, Severity::Error);
    assert!(!out.dropped);
    assert!(out.notes.is_empty());
}

#[test]
fn settings_extracted_and_ignored_by_fold() {
    let d = directives();
    assert_eq!(
        lint::extract_settings(&d),
        vec![("max-name-group".to_owned(), "256".to_owned())]
    );
}
