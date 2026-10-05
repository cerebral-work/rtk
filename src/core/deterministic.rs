//! RTK_DETERMINISTIC: suppress run-varying output (wall-clock durations,
//! relative dates, conditional warnings) so repeated runs over the same data
//! emit byte-identical text.
//!
//! Motivation: agent harnesses cache prompts; a single changed byte in a
//! cached prefix forfeits the cache discount for everything after it
//! (estate TOD-285..291). Analytics output is the offender class covered
//! here: `rtk gain` exec-time cells and hook-status warnings.

/// True when deterministic output is requested via RTK_DETERMINISTIC
/// ("1", "true", "yes"; case-insensitive).
pub fn enabled() -> bool {
    std::env::var("RTK_DETERMINISTIC")
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
}

// No env-mutating unit tests: edition 2024 marks set_var/remove_var unsafe
// (E0133), and rightly so under a parallel test runner. The gate is verified
// behaviorally at the binary level: with RTK_DETERMINISTIC=1, `rtk gain` is
// byte-identical across runs and omits the exec-time cells.
