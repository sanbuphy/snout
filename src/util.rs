//! Small helpers shared across the crate: the debug switch, env knobs and
//! text trimming.

use std::sync::OnceLock;

/// Privacy: snout is silent by default — no log files, no stderr chatter, no
/// history. Set `SNOUT_DEBUG=1` for a diagnostic trace on stderr.
pub fn dlog(msg: std::fmt::Arguments<'_>) {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    if *ENABLED.get_or_init(|| std::env::var_os("SNOUT_DEBUG").is_some()) {
        eprintln!("{msg}");
    }
}

/// Numeric tuning knob from the environment (benchmarking only).
pub fn env_u64(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok())
}

/// Trim `s` to at most `max` characters, marking the cut with an ellipsis.
pub fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{cut}\u{2026}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorten_keeps_short_strings_and_marks_the_cut() {
        assert_eq!(shorten("abc", 5), "abc");
        assert_eq!(shorten("abcdef", 5), "abcd\u{2026}");
        assert_eq!(shorten("abcdefgh", 1), "\u{2026}");
    }
}
