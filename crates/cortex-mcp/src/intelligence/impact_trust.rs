//! Uniform refuse/warn policy for high-confidence impact tools when index freshness degrades.

use cortex_core::{
    FileParseRecord, ParseCompleteness, ParseCompletenessTrust, classify_parse_completeness,
    compute_parse_completeness, include_paths_are_repository_scope, parse_completeness_reason,
};
use serde_json::{Value, json};

pub use cortex_core::{
    PARSE_COMPLETENESS_HARD_THRESHOLD, PARSE_COMPLETENESS_SOFT_THRESHOLD,
    REASON_PARSE_COMPLETENESS, REASON_PARSE_COMPLETENESS_UNKNOWN,
};

/// Snapshot these numbers were read from. Revisit if the indexed language mix changes.
pub const PARSE_COMPLETENESS_CALIBRATION_NOTE: &str = "T20 thresholds calibrated on TWAG tt-trust-campaign snapshot 1800/2005 (File-row 1799/2004 ≈ 0.8977, margin 0.048 to soft 0.85; 199/205 parse errors in concept/); revisit if the language mix changes";

/// Machine-readable reason: index freshness is stale.
pub const REASON_STALE_INDEX: &str = "stale_index";
/// Machine-readable reason: freshness is partial.
pub const REASON_FRESHNESS_PARTIAL: &str = "freshness_partial";
/// Machine-readable reason: freshness is unknown.
pub const REASON_FRESHNESS_UNKNOWN: &str = "freshness_unknown";
/// Machine-readable reason: freshness is warming.
pub const REASON_FRESHNESS_WARMING: &str = "freshness_warming";
/// Whether the response may carry authoritative blast-radius / completeness claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighConfidenceClaims {
    Allowed,
    /// Stale index: withhold blast-radius narrative; still return raw graph rows.
    Refused,
    /// Partial, unknown, or warming: disclose limitation before strong claims.
    Limited,
}

impl HighConfidenceClaims {
    pub fn label(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::Refused => "refused",
            Self::Limited => "limited",
        }
    }
}

/// How the completeness denominator was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseCompletenessScope {
    /// No include_paths, or include_paths is only the repository root.
    Repository,
    /// Completeness is over File nodes matching include_paths.
    IncludePaths,
}

impl ParseCompletenessScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Repository => "repository",
            Self::IncludePaths => "include_paths",
        }
    }
}

/// Freshness guard applied to impact/relationship tools.
#[derive(Debug, Clone, PartialEq)]
pub struct HighConfidenceImpactGuard {
    pub partial: bool,
    pub warnings: Vec<String>,
    pub claims: HighConfidenceClaims,
    pub reasons: Vec<String>,
    pub parse_completeness: ParseCompleteness,
    pub parse_completeness_scope: ParseCompletenessScope,
}

/// Classify whether include_paths mean the whole repository.
pub fn parse_completeness_scope_kind(
    repository_path: &str,
    include_paths: &[String],
) -> ParseCompletenessScope {
    if include_paths_are_repository_scope(repository_path, include_paths) {
        ParseCompletenessScope::Repository
    } else {
        ParseCompletenessScope::IncludePaths
    }
}

impl HighConfidenceImpactGuard {
    pub fn with_scope(mut self, scope: ParseCompletenessScope) -> Self {
        self.parse_completeness_scope = scope;
        self
    }
}

struct GuardSide {
    claims: HighConfidenceClaims,
    partial: bool,
    warning: Option<String>,
    reason: Option<&'static str>,
}

fn worse_claims(left: HighConfidenceClaims, right: HighConfidenceClaims) -> HighConfidenceClaims {
    match (left, right) {
        (HighConfidenceClaims::Refused, _) | (_, HighConfidenceClaims::Refused) => {
            HighConfidenceClaims::Refused
        }
        (HighConfidenceClaims::Limited, _) | (_, HighConfidenceClaims::Limited) => {
            HighConfidenceClaims::Limited
        }
        _ => HighConfidenceClaims::Allowed,
    }
}

fn freshness_side(freshness_label: &str, tool_name: &str) -> GuardSide {
    match freshness_label.to_ascii_lowercase().as_str() {
        "stale" => GuardSide {
            claims: HighConfidenceClaims::Refused,
            partial: true,
            warning: Some(format!(
                "index freshness is stale — high-confidence impact claims refused for {tool_name}; repair index before relying on blast radius or caller completeness"
            )),
            reason: Some(REASON_STALE_INDEX),
        },
        "partial" => GuardSide {
            claims: HighConfidenceClaims::Limited,
            partial: true,
            warning: Some(format!(
                "index freshness is partial — one modality is stale or missing; disclose limitation before high-confidence impact claims from {tool_name}"
            )),
            reason: Some(REASON_FRESHNESS_PARTIAL),
        },
        "unknown" => GuardSide {
            claims: HighConfidenceClaims::Limited,
            partial: true,
            warning: Some(format!(
                "index freshness is unknown — avoid high-confidence impact claims from {tool_name}; run check_health and index_status first"
            )),
            reason: Some(REASON_FRESHNESS_UNKNOWN),
        },
        "warming" => GuardSide {
            claims: HighConfidenceClaims::Limited,
            partial: false,
            warning: Some(format!(
                "index freshness is warming — impact results from {tool_name} may change; retry after indexing completes"
            )),
            reason: Some(REASON_FRESHNESS_WARMING),
        },
        _ => GuardSide {
            claims: HighConfidenceClaims::Allowed,
            partial: false,
            warning: None,
            reason: None,
        },
    }
}

fn completeness_side(completeness: &ParseCompleteness, tool_name: &str) -> GuardSide {
    let trust = classify_parse_completeness(completeness);
    let claims = match trust {
        ParseCompletenessTrust::Allowed => HighConfidenceClaims::Allowed,
        ParseCompletenessTrust::Limited => HighConfidenceClaims::Limited,
        ParseCompletenessTrust::Refused => HighConfidenceClaims::Refused,
    };
    let warning = match completeness {
        ParseCompleteness::Unknown => Some(format!(
            "parse completeness is unknown — high-confidence impact claims limited for {tool_name}; empty scope or failed file-row load is not completeness 1.0"
        )),
        ParseCompleteness::Known {
            ratio,
            files_ok,
            files_in_scope,
            files_with_error,
            ..
        } if claims != HighConfidenceClaims::Allowed => Some(format!(
            "parse completeness {ratio:.4} ({files_ok}/{files_in_scope} files ok, {files_with_error} with errors) — high-confidence impact claims {} for {tool_name}; unparsed files hide edges",
            claims.label()
        )),
        ParseCompleteness::Known { .. } => None,
    };
    GuardSide {
        claims,
        partial: claims != HighConfidenceClaims::Allowed,
        warning,
        reason: parse_completeness_reason(completeness),
    }
}

/// Completeness from loaded File rows. A failed load is unknown, never 1.0.
pub fn parse_completeness_from_load(records: Option<Vec<FileParseRecord>>) -> ParseCompleteness {
    match records {
        Some(rows) => compute_parse_completeness(rows),
        None => ParseCompleteness::Unknown,
    }
}

/// Apply DEVPLAN-aligned policy: stale refuses high-confidence narrative; partial discloses.
///
/// Scoped parse completeness is folded into the same Allowed/Limited/Refused decision.
/// The worse of freshness and completeness wins; completeness cannot raise trust.
pub fn apply_high_confidence_freshness_guard(
    freshness_label: &str,
    tool_name: &str,
    parse_completeness: &ParseCompleteness,
) -> HighConfidenceImpactGuard {
    let freshness = freshness_side(freshness_label, tool_name);
    let completeness = completeness_side(parse_completeness, tool_name);
    let claims = worse_claims(freshness.claims, completeness.claims);
    let mut reasons = Vec::new();
    if freshness.claims != HighConfidenceClaims::Allowed {
        if let Some(reason) = freshness.reason {
            reasons.push(reason.to_string());
        }
    }
    if completeness.claims != HighConfidenceClaims::Allowed {
        if let Some(reason) = completeness.reason {
            reasons.push(reason.to_string());
        }
    }
    let mut warnings = Vec::new();
    if let Some(warning) = freshness.warning {
        warnings.push(warning);
    }
    if let Some(warning) = completeness.warning {
        warnings.push(warning);
    }
    HighConfidenceImpactGuard {
        partial: freshness.partial || completeness.partial,
        warnings,
        claims,
        reasons,
        parse_completeness: parse_completeness.clone(),
        parse_completeness_scope: ParseCompletenessScope::Repository,
    }
}

fn claims_from_label(label: &str) -> Option<HighConfidenceClaims> {
    match label {
        "refused" => Some(HighConfidenceClaims::Refused),
        "limited" => Some(HighConfidenceClaims::Limited),
        "allowed" => Some(HighConfidenceClaims::Allowed),
        _ => None,
    }
}

fn existing_claims(obj: &serde_json::Map<String, Value>) -> HighConfidenceClaims {
    obj.get("high_confidence_claims")
        .and_then(Value::as_str)
        .and_then(claims_from_label)
        .unwrap_or(HighConfidenceClaims::Allowed)
}

fn existing_reasons(obj: &serde_json::Map<String, Value>) -> Vec<String> {
    match obj.get("high_confidence_reason") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        Some(Value::String(s)) if !s.is_empty() => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn merge_reason_lists(existing: Vec<String>, incoming: &[String]) -> Vec<String> {
    let mut reasons = existing;
    for reason in incoming {
        if !reasons.iter().any(|r| r == reason) {
            reasons.push(reason.clone());
        }
    }
    reasons
}

/// Stamp can only lower an existing claim. Worse of payload vs guard wins;
/// already-named reasons are kept.
fn stamp_trust_fields(obj: &mut serde_json::Map<String, Value>, guard: &HighConfidenceImpactGuard) {
    obj.insert(
        "parse_completeness".to_string(),
        json!(guard.parse_completeness),
    );
    obj.insert(
        "parse_completeness_scope".to_string(),
        json!(guard.parse_completeness_scope.as_str()),
    );
    let claims = worse_claims(existing_claims(obj), guard.claims);
    let reasons = merge_reason_lists(existing_reasons(obj), &guard.reasons);
    if claims == HighConfidenceClaims::Allowed {
        return;
    }
    obj.insert("high_confidence_claims".to_string(), json!(claims.label()));
    obj.insert("high_confidence_reason".to_string(), json!(reasons));
}

/// Withhold blast-radius narrative when claims are refused; always stamp disclosure field.
pub fn annotate_impact_payload(payload: &mut Value, guard: &HighConfidenceImpactGuard) {
    let Some(obj) = payload.as_object_mut() else {
        return;
    };

    stamp_trust_fields(obj, guard);

    if guard.claims != HighConfidenceClaims::Refused {
        return;
    }

    let Some(summary) = obj.get_mut("summary").and_then(Value::as_object_mut) else {
        return;
    };

    if let Some(blast) = summary.get("blast_radius").cloned() {
        summary.insert("blast_radius_withheld".to_string(), blast);
    }
    summary.insert("blast_radius".to_string(), json!("unknown"));
    summary.insert("high_confidence_narrative".to_string(), json!("refused"));
}

/// Stamp relationship-tool payloads with the claims disclosure field.
pub fn annotate_relationship_payload(payload: &mut Value, guard: &HighConfidenceImpactGuard) {
    if let Some(obj) = payload.as_object_mut() {
        stamp_trust_fields(obj, guard);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_refuses_high_confidence_and_marks_partial() {
        let guard =
            apply_high_confidence_freshness_guard("stale", "get_impact_graph", &fully_parsed());
        assert!(guard.partial);
        assert_eq!(guard.claims, HighConfidenceClaims::Refused);
        assert!(
            guard.warnings[0].contains("refused"),
            "expected refusal wording, got {:?}",
            guard.warnings
        );
    }

    #[test]
    fn partial_discloses_limitation() {
        let guard = apply_high_confidence_freshness_guard(
            "partial",
            "analyze_code_relationships",
            &fully_parsed(),
        );
        assert!(guard.partial);
        assert_eq!(guard.claims, HighConfidenceClaims::Limited);
        assert!(guard.warnings[0].contains("partial"));
    }

    #[test]
    fn fresh_allows_high_confidence() {
        let guard =
            apply_high_confidence_freshness_guard("fresh", "get_impact_graph", &fully_parsed());
        assert!(!guard.partial);
        assert_eq!(guard.claims, HighConfidenceClaims::Allowed);
        assert!(guard.warnings.is_empty());
    }

    #[test]
    fn stale_withholds_blast_radius_narrative() {
        let guard =
            apply_high_confidence_freshness_guard("stale", "get_impact_graph", &fully_parsed());
        let mut payload = json!({
            "summary": { "blast_radius": "high", "direct_callers": 3 }
        });
        annotate_impact_payload(&mut payload, &guard);
        assert_eq!(payload["high_confidence_claims"], "refused");
        assert_eq!(payload["summary"]["blast_radius"], "unknown");
        assert_eq!(payload["summary"]["blast_radius_withheld"], "high");
        assert_eq!(payload["summary"]["high_confidence_narrative"], "refused");
    }

    #[test]
    fn partial_stamps_limited_claims_without_withholding_rows() {
        let guard =
            apply_high_confidence_freshness_guard("partial", "get_impact_graph", &fully_parsed());
        let mut payload = json!({
            "summary": { "blast_radius": "medium" },
            "direct_callers": []
        });
        annotate_impact_payload(&mut payload, &guard);
        assert_eq!(payload["high_confidence_claims"], "limited");
        assert_eq!(payload["summary"]["blast_radius"], "medium");
    }

    fn fully_parsed() -> ParseCompleteness {
        known_parse(1, 1, 0)
    }

    fn known_parse(
        files_ok: usize,
        files_in_scope: usize,
        files_with_error: usize,
    ) -> ParseCompleteness {
        ParseCompleteness::Known {
            ratio: files_ok as f64 / files_in_scope as f64,
            files_ok,
            files_in_scope,
            files_with_error,
            files_unreached: 0,
            by_language: Vec::new(),
        }
    }

    fn guard(freshness: &str, completeness: &ParseCompleteness) -> HighConfidenceImpactGuard {
        apply_high_confidence_freshness_guard(freshness, "get_impact_graph", completeness)
    }

    #[test]
    fn unknown_parse_completeness_limits_fresh_index() {
        let g = guard("fresh", &ParseCompleteness::Unknown);
        assert_eq!(g.claims, HighConfidenceClaims::Limited);
        assert!(g.partial);
        assert_eq!(
            g.reasons,
            vec![REASON_PARSE_COMPLETENESS_UNKNOWN.to_string()]
        );
    }

    #[test]
    fn stale_wins_over_full_parse_completeness() {
        let g = guard("stale", &fully_parsed());
        assert_eq!(g.claims, HighConfidenceClaims::Refused);
        assert_eq!(g.reasons, vec![REASON_STALE_INDEX.to_string()]);
        assert!(!g.reasons.iter().any(|r| r.contains("parse_completeness")));
    }

    #[test]
    fn parse_completeness_cannot_upgrade_stale() {
        let g = guard("stale", &fully_parsed());
        assert_eq!(g.claims, HighConfidenceClaims::Refused);
    }

    #[test]
    fn twag_rust_crate_stays_allowed_when_fresh() {
        // Live TWAG 2026-08-17: Rust 694/694.
        let g = guard("fresh", &known_parse(694, 694, 0));
        assert_eq!(g.claims, HighConfidenceClaims::Allowed);
        assert!(g.reasons.is_empty());
    }

    #[test]
    fn twag_c_catalog_is_limited_when_fresh() {
        // Live TWAG 2026-08-17: C 537/724 ≈ 0.7417, below soft 0.85, at/above hard 0.70.
        assert!(537.0 / 724.0 < PARSE_COMPLETENESS_SOFT_THRESHOLD);
        assert!(537.0 / 724.0 >= PARSE_COMPLETENESS_HARD_THRESHOLD);
        let g = guard("fresh", &known_parse(537, 724, 187));
        assert_eq!(g.claims, HighConfidenceClaims::Limited);
        assert_eq!(g.reasons, vec![REASON_PARSE_COMPLETENESS.to_string()]);
    }

    #[test]
    fn twag_cpp_catalog_is_refused_when_fresh() {
        // Live TWAG 2026-08-17: C++ 23/37 ≈ 0.6216, below hard 0.70.
        assert!(23.0 / 37.0 < PARSE_COMPLETENESS_HARD_THRESHOLD);
        let g = guard("fresh", &known_parse(23, 37, 14));
        assert_eq!(g.claims, HighConfidenceClaims::Refused);
        assert_eq!(g.reasons, vec![REASON_PARSE_COMPLETENESS.to_string()]);
    }

    #[test]
    fn twag_whole_index_stays_allowed_when_fresh() {
        // Live TWAG 2026-08-17: 1800/2005 ≈ 0.8978, above soft 0.85.
        assert!(1800.0 / 2005.0 >= PARSE_COMPLETENESS_SOFT_THRESHOLD);
        assert!(!PARSE_COMPLETENESS_CALIBRATION_NOTE.is_empty());
        let g = guard("fresh", &known_parse(1800, 2005, 205));
        assert_eq!(g.claims, HighConfidenceClaims::Allowed);
    }

    #[test]
    fn worse_of_partial_freshness_and_refused_completeness_is_refused() {
        let g = guard("partial", &known_parse(23, 37, 14));
        assert_eq!(g.claims, HighConfidenceClaims::Refused);
        assert_eq!(
            g.reasons,
            vec![
                REASON_FRESHNESS_PARTIAL.to_string(),
                REASON_PARSE_COMPLETENESS.to_string()
            ]
        );
    }

    #[test]
    fn annotate_stamps_machine_readable_reason_and_counts_without_paths() {
        let g = guard("fresh", &known_parse(537, 724, 187));
        let mut payload = json!({"results": []});
        annotate_relationship_payload(&mut payload, &g);
        assert_eq!(payload["high_confidence_claims"], "limited");
        assert_eq!(
            payload["high_confidence_reason"],
            json!(["parse_completeness"])
        );
        assert_eq!(payload["parse_completeness"]["files_in_scope"], 724);
        assert_eq!(payload["parse_completeness"]["files_with_error"], 187);
        assert_eq!(payload["parse_completeness"]["files_ok"], 537);
        let dumped = payload.to_string();
        assert!(
            !dumped.contains(".c") && !dumped.contains('/'),
            "published completeness must not include file paths: {dumped}"
        );
    }

    #[test]
    fn annotate_always_publishes_completeness_numbers_when_allowed() {
        let g = guard("fresh", &fully_parsed());
        let mut payload = json!({"results": []});
        annotate_relationship_payload(&mut payload, &g);
        assert!(payload.get("high_confidence_claims").is_none());
        assert_eq!(payload["parse_completeness"]["files_in_scope"], 1);
        assert_eq!(payload["parse_completeness_scope"], "repository");
    }

    #[test]
    fn repo_root_include_paths_are_repository_scope() {
        assert_eq!(
            parse_completeness_scope_kind("/repo", &["/repo".to_string()]),
            ParseCompletenessScope::Repository
        );
        assert_eq!(
            parse_completeness_scope_kind("/repo", &[]),
            ParseCompletenessScope::Repository
        );
        assert_eq!(
            parse_completeness_scope_kind("/repo", &["crates/wmg-cp".to_string()]),
            ParseCompletenessScope::IncludePaths
        );
    }

    #[test]
    fn failed_file_row_load_is_unknown_not_one() {
        assert!(parse_completeness_from_load(None).is_unknown());
        let empty = parse_completeness_from_load(Some(Vec::new()));
        assert!(empty.is_unknown());
    }

    #[test]
    fn stamp_cannot_raise_existing_refused_or_drop_reasons() {
        let guard = guard("fresh", &ParseCompleteness::Unknown);
        assert_eq!(guard.claims, HighConfidenceClaims::Limited);
        let mut payload = json!({
            "high_confidence_claims": "refused",
            "high_confidence_reason": ["no_crates_scored"],
            "verdict": "warn",
        });
        annotate_relationship_payload(&mut payload, &guard);
        assert_eq!(payload["high_confidence_claims"], "refused");
        let reasons = payload["high_confidence_reason"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(
            reasons.iter().any(|r| r == "no_crates_scored"),
            "{reasons:?}"
        );
    }
}
