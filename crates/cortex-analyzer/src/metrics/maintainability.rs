//! Maintainability Index (Microsoft 0–100 scale).

use cortex_core::{compute_cognitive_complexity, compute_cyclomatic_complexity};

use super::halstead::compute_halstead;

/// Logical lines of code (non-empty, non-comment-only lines).
pub fn metric_loc(source: &str) -> usize {
    source
        .lines()
        .filter(|line| {
            let t = line.trim();
            !t.is_empty() && !t.starts_with("//") && !t.starts_with('#')
        })
        .count()
        .max(1)
}

/// Microsoft Maintainability Index:
/// `MAX(0, (171 - 5.2*ln(V) - 0.23*CC - 16.2*ln(LOC)) * 100 / 171)`
pub fn maintainability_index(halstead_volume: f64, cyclomatic: u32, loc: usize) -> f64 {
    let v = halstead_volume.max(1.0);
    let loc_f = (loc.max(1)) as f64;
    let raw = 171.0 - 5.2 * v.ln() - 0.23 * f64::from(cyclomatic) - 16.2 * loc_f.ln();
    (raw * 100.0 / 171.0).max(0.0)
}

/// Compute MI from source using Halstead volume + cyclomatic + LOC.
pub fn maintainability_index_from_source(source: &str) -> f64 {
    let hv = compute_halstead(source).volume;
    let cc = compute_cyclomatic_complexity(source);
    let loc = metric_loc(source);
    maintainability_index(hv, cc, loc)
}

/// Re-export cognitive complexity for architecture report aggregation.
pub fn cognitive_complexity(source: &str) -> u32 {
    compute_cognitive_complexity(source)
}

/// Re-export cyclomatic complexity for architecture report aggregation.
pub fn cyclomatic_complexity(source: &str) -> u32 {
    compute_cyclomatic_complexity(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mi_simple_function_is_high() {
        let src = "fn add(a: i32, b: i32) -> i32 { a + b }";
        let mi = maintainability_index_from_source(src);
        assert!(mi > 50.0, "expected high MI for trivial fn, got {mi}");
    }

    #[test]
    fn mi_complex_function_is_lower() {
        let simple = "fn add(a: i32, b: i32) -> i32 { a + b }";
        let complex = r#"
fn messy(x: i32) -> i32 {
    if x > 0 {
        if x > 10 {
            for i in 0..x {
                if i % 2 == 0 && i > 3 || i < 1 {
                    return i;
                }
            }
        } else if x < 0 {
            while x < 0 {
                return x;
            }
        }
    }
    match x {
        1 => 1,
        2 => 2,
        _ => 0,
    }
}
"#;
        let mi_s = maintainability_index_from_source(simple);
        let mi_c = maintainability_index_from_source(complex);
        assert!(mi_c < mi_s, "complex MI {mi_c} should be < simple {mi_s}");
    }

    #[test]
    fn mi_formula_known_values() {
        // V=10, CC=1, LOC=5 → compute expected
        let mi = maintainability_index(10.0, 1, 5);
        let expected = {
            let raw = 171.0 - 5.2 * 10.0_f64.ln() - 0.23 * 1.0 - 16.2 * 5.0_f64.ln();
            (raw * 100.0 / 171.0).max(0.0)
        };
        assert!((mi - expected).abs() < 1e-9);
    }

    #[test]
    fn mi_never_negative() {
        let mi = maintainability_index(1e12, 10_000, 1_000_000);
        assert!(mi >= 0.0);
    }
}
