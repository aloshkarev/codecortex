//! Test Oracles & Authoritative Value Derivation
//!
//! Contains independent reference algorithms and contract specification verifiers
//! used to derive expected outputs for E2E test assertions across CodeCortex crates.

use cortex_core::{FreshnessReport, IndexFreshness};

/// Reference Cyclomatic Complexity Oracle
///
/// Computes cyclomatic complexity based on decision point keywords according to standard formulas:
/// V(G) = 1 + decision_points
pub fn oracle_cyclomatic_complexity(code: &str) -> u32 {
    let decision_keywords = [
        "if", "else if", "while", "for", "match", "case", "&&", "||", "catch", "guard",
    ];

    let mut count = 1u32;
    for line in code.lines() {
        let trimmed = line.trim();
        // Skip pure comments
        if trimmed.starts_with("//") || trimmed.starts_with("#") || trimmed.starts_with("/*") {
            continue;
        }
        for kw in decision_keywords.iter() {
            // Count occurrences of decision points
            let matches = line.matches(kw).count() as u32;
            count += matches;
        }
    }
    count
}

/// Reference Token Count Oracle (Chars/4 Heuristic Baseline)
///
/// Provides the standard upper bound char heuristic for token estimation.
pub fn oracle_estimate_tokens_char_heuristic(text: &str) -> usize {
    let chars = text.chars().count();
    (chars + 3) / 4
}

/// Verifies that a FreshnessReport respects the symmetry contract:
/// When graph or vector is stale, both must be stale, OR report partial explicitly.
pub fn oracle_verify_freshness_symmetry(report: &FreshnessReport) -> bool {
    match (report.graph_freshness, report.vector_freshness) {
        (IndexFreshness::Fresh, IndexFreshness::Fresh) => true,
        (IndexFreshness::Stale, IndexFreshness::Stale) => true,
        (IndexFreshness::Warming, IndexFreshness::Warming) => true,
        (IndexFreshness::Unknown, IndexFreshness::Unknown) => true,
        _ => false, // Asymmetry implies Partial state
    }
}
