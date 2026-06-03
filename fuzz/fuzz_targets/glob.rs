#![no_main]
//! Fuzz the glob engine: `compile` must stay bounded (never exceed `MAX_BRACE_ALTS`, the brace-bomb
//! guard) and `matches` must terminate without panicking on any (pattern, text) pair. The first
//! line of the input is the pattern; the remainder is the text matched against it.

use libfuzzer_sys::fuzz_target;

use directiva::core::glob::MAX_BRACE_ALTS;
use directiva::Pattern;

fuzz_target!(|data: &[u8]| {
    let Ok(s) = std::str::from_utf8(data) else {
        return;
    };
    let (pat, text) = s.split_once('\n').unwrap_or((s, ""));

    let p = Pattern::compile(pat);
    // The brace-expansion cap must hold even on adversarial `{a,b}{a,b}…` input — otherwise this is
    // a compile-time OOM, not a matching slowdown.
    assert!(
        p.alt_count() <= MAX_BRACE_ALTS,
        "unbounded compile: {} alts for {pat:?}",
        p.alt_count()
    );
    let _ = p.matches(text);
});
