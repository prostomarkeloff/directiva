#![no_main]
//! Fuzz the directive parser: it must be *total* — return a `Result`, never panic — on any input,
//! and any `Ok` must uphold the grammar's invariants (non-empty action + NAME).

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(spec) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(d) = directiva::parse(spec) {
        assert!(!d.action.is_empty(), "parsed an empty action: {spec:?}");
        assert!(
            !d.name.as_str().is_empty(),
            "parsed an empty name: {spec:?}"
        );
    }
});
