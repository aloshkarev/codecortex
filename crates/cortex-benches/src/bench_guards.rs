//! Environment and freshness gates for opt-in benchmark paths.

/// Token-efficiency TWAG harness (`CORTEX_TEST_TWAG=1`).
pub const TWAG_BENCH_ENV: &str = "CORTEX_TEST_TWAG";

/// Heavy LanceDB open smoke bench (`CORTEX_BENCH_VECTOR=1`).
pub const VECTOR_BENCH_ENV: &str = "CORTEX_BENCH_VECTOR";

pub fn env_enabled(var: &str) -> bool {
    std::env::var(var).ok().as_deref() == Some("1")
}

/// Returns `true` when the caller should register/run gated benchmarks.
pub fn require_env(var: &str, hint: &str) -> bool {
    if env_enabled(var) {
        return true;
    }
    eprintln!("skip: set {var}=1 — {hint}");
    false
}

/// Freshness labels that invalidate high-confidence capsule/impact/token benchmarks.
pub fn freshness_blocks_high_confidence(freshness: &str) -> bool {
    matches!(freshness, "stale" | "partial")
}

pub fn reject_stale_freshness(freshness: &str, context: &str) -> Result<(), String> {
    if freshness_blocks_high_confidence(freshness) {
        Err(format!(
            "{context}: index freshness is {freshness} — repair index before benchmark"
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freshness_gate_blocks_stale_and_partial() {
        assert!(freshness_blocks_high_confidence("stale"));
        assert!(freshness_blocks_high_confidence("partial"));
        assert!(!freshness_blocks_high_confidence("fresh"));
        assert!(!freshness_blocks_high_confidence("unknown"));
    }

    #[test]
    fn reject_stale_freshness_errors() {
        let err = reject_stale_freshness("stale", "token benchmark").unwrap_err();
        assert!(err.contains("repair index"));
        assert!(reject_stale_freshness("fresh", "token benchmark").is_ok());
    }
}
