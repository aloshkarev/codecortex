//! Uniform refuse/warn policy for high-confidence impact tools when index freshness degrades.

use serde_json::{Value, json};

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

/// Freshness guard applied to impact/relationship tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighConfidenceImpactGuard {
    pub partial: bool,
    pub warnings: Vec<String>,
    pub claims: HighConfidenceClaims,
}

/// Apply DEVPLAN-aligned policy: stale refuses high-confidence narrative; partial discloses.
pub fn apply_high_confidence_freshness_guard(
    freshness_label: &str,
    tool_name: &str,
) -> HighConfidenceImpactGuard {
    match freshness_label.to_ascii_lowercase().as_str() {
        "stale" => HighConfidenceImpactGuard {
            partial: true,
            warnings: vec![format!(
                "index freshness is stale — high-confidence impact claims refused for {tool_name}; repair index before relying on blast radius or caller completeness"
            )],
            claims: HighConfidenceClaims::Refused,
        },
        "partial" => HighConfidenceImpactGuard {
            partial: true,
            warnings: vec![format!(
                "index freshness is partial — one modality is stale or missing; disclose limitation before high-confidence impact claims from {tool_name}"
            )],
            claims: HighConfidenceClaims::Limited,
        },
        "unknown" => HighConfidenceImpactGuard {
            partial: true,
            warnings: vec![format!(
                "index freshness is unknown — avoid high-confidence impact claims from {tool_name}; run check_health and index_status first"
            )],
            claims: HighConfidenceClaims::Limited,
        },
        "warming" => HighConfidenceImpactGuard {
            partial: false,
            warnings: vec![format!(
                "index freshness is warming — impact results from {tool_name} may change; retry after indexing completes"
            )],
            claims: HighConfidenceClaims::Limited,
        },
        _ => HighConfidenceImpactGuard {
            partial: false,
            warnings: Vec::new(),
            claims: HighConfidenceClaims::Allowed,
        },
    }
}

/// Withhold blast-radius narrative when claims are refused; always stamp disclosure field.
pub fn annotate_impact_payload(payload: &mut Value, guard: &HighConfidenceImpactGuard) {
    let Some(obj) = payload.as_object_mut() else {
        return;
    };

    if guard.claims != HighConfidenceClaims::Allowed {
        obj.insert(
            "high_confidence_claims".to_string(),
            json!(guard.claims.label()),
        );
    }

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
    if guard.claims == HighConfidenceClaims::Allowed {
        return;
    }
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "high_confidence_claims".to_string(),
            json!(guard.claims.label()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_refuses_high_confidence_and_marks_partial() {
        let guard = apply_high_confidence_freshness_guard("stale", "get_impact_graph");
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
        let guard = apply_high_confidence_freshness_guard("partial", "analyze_code_relationships");
        assert!(guard.partial);
        assert_eq!(guard.claims, HighConfidenceClaims::Limited);
        assert!(guard.warnings[0].contains("partial"));
    }

    #[test]
    fn fresh_allows_high_confidence() {
        let guard = apply_high_confidence_freshness_guard("fresh", "get_impact_graph");
        assert!(!guard.partial);
        assert_eq!(guard.claims, HighConfidenceClaims::Allowed);
        assert!(guard.warnings.is_empty());
    }

    #[test]
    fn stale_withholds_blast_radius_narrative() {
        let guard = apply_high_confidence_freshness_guard("stale", "get_impact_graph");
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
        let guard = apply_high_confidence_freshness_guard("partial", "get_impact_graph");
        let mut payload = json!({
            "summary": { "blast_radius": "medium" },
            "direct_callers": []
        });
        annotate_impact_payload(&mut payload, &guard);
        assert_eq!(payload["high_confidence_claims"], "limited");
        assert_eq!(payload["summary"]["blast_radius"], "medium");
    }
}
