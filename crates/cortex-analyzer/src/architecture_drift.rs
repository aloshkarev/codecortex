//! Architecture degradation gate: baseline snapshot, deltas, and layer checks.
//!
//! Martin metrics and Maintainability Index are computed by
//! [`crate::architecture::ArchitectureAnalyzer`]. This module compares a
//! shrink-only baseline with a current snapshot and refuses a high-confidence
//! verdict when index freshness is not `fresh`.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::architecture::ModuleArchitectureMetrics;

/// Gate verdict. `warn` is used when freshness is not trustworthy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriftVerdict {
    Pass,
    Warn,
    Fail,
}

/// Per-crate metrics stored in a shrink-only baseline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CrateBaseline {
    #[serde(rename = "crate")]
    pub crate_name: String,
    #[serde(default)]
    pub ca: usize,
    #[serde(default)]
    pub ce: usize,
    #[serde(default, alias = "I", alias = "i")]
    pub instability: f64,
    #[serde(default, alias = "A", alias = "a")]
    pub abstractness: f64,
    #[serde(default, alias = "D", alias = "d")]
    pub distance: f64,
    #[serde(default, alias = "MI", alias = "mi")]
    pub mi: Option<f64>,
    #[serde(default, alias = "CC_max", alias = "cc_max")]
    pub cc_max: Option<u32>,
    #[serde(default, alias = "Cog_max", alias = "cog_max")]
    pub cog_max: Option<u32>,
    /// `lower` crates must not increase instability (I).
    #[serde(default)]
    pub layer: Option<String>,
}

/// Forbidden graph edge from one crate into another (except allowed path fragments).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LayerConstraint {
    pub from_crates: Vec<String>,
    pub to_crate: String,
    #[serde(default)]
    pub except_path_contains: Vec<String>,
    #[serde(default = "default_edge_types")]
    pub edge_types: Vec<String>,
}

fn default_edge_types() -> Vec<String> {
    vec!["IMPORTS".to_string(), "CALLS".to_string()]
}

/// Thresholds for the shrink-only gate (defaults match the closed-loop plan).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DriftRules {
    #[serde(default = "default_d_max_increase")]
    pub d_max_increase: f64,
    #[serde(default = "default_mi_max_decrease")]
    pub mi_max_decrease: f64,
    #[serde(default = "default_true")]
    pub i_no_increase_lower_layers: bool,
    #[serde(default = "default_true")]
    pub cc_max_shrink_only: bool,
    #[serde(default = "default_true")]
    pub cog_max_shrink_only: bool,
}

fn default_d_max_increase() -> f64 {
    0.05
}
fn default_mi_max_decrease() -> f64 {
    5.0
}
fn default_true() -> bool {
    true
}

impl Default for DriftRules {
    fn default() -> Self {
        Self {
            d_max_increase: default_d_max_increase(),
            mi_max_decrease: default_mi_max_decrease(),
            i_no_increase_lower_layers: true,
            cc_max_shrink_only: true,
            cog_max_shrink_only: true,
        }
    }
}

/// Baseline file format (`docs/architecture/metrics-baseline.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ArchitectureBaseline {
    #[serde(default)]
    pub rules: DriftRules,
    #[serde(default)]
    pub crates: Vec<CrateBaseline>,
    #[serde(default)]
    pub layer_constraints: Vec<LayerConstraint>,
}

/// Current per-crate snapshot used for comparison.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CrateSnapshot {
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub ca: usize,
    pub ce: usize,
    pub instability: f64,
    pub abstractness: f64,
    pub distance: f64,
    pub mi: Option<f64>,
    pub cc_max: Option<u32>,
    pub cog_max: Option<u32>,
}

/// One metric delta for a crate.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MetricDelta {
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub metric: String,
    pub baseline: f64,
    pub current: f64,
    pub delta: f64,
}

/// A rule or layer violation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DriftViolation {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crate_name: Option<String>,
}

/// Output of [`compare_architecture_drift`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArchitectureDriftReport {
    pub verdict: DriftVerdict,
    pub freshness: String,
    #[serde(default)]
    pub high_confidence_claims: String,
    #[serde(default)]
    pub violations: Vec<DriftViolation>,
    #[serde(default)]
    pub deltas: Vec<MetricDelta>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ArchitectureBaseline {
    pub fn from_json_str(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("baseline json: {e}"))
    }

    pub fn load_path(path: &Path) -> Result<Self, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("tsv") || e.eq_ignore_ascii_case("txt"))
        {
            return parse_baseline_tsv(&text);
        }
        Self::from_json_str(&text)
    }
}

/// Compare current crate snapshots against a shrink-only baseline.
///
/// When `freshness` is not `"fresh"`, the verdict is `warn` and
/// `high_confidence_claims` is `refused` — deltas are not treated as a pass/fail.
pub fn compare_architecture_drift(
    baseline: &ArchitectureBaseline,
    current: &[CrateSnapshot],
    layer_hits: &[LayerViolationHit],
    freshness: &str,
    changed_crates: Option<&[String]>,
) -> ArchitectureDriftReport {
    let freshness_l = freshness.to_ascii_lowercase();
    if freshness_l != "fresh" {
        return ArchitectureDriftReport {
            verdict: DriftVerdict::Warn,
            freshness: freshness_l,
            high_confidence_claims: "refused".to_string(),
            violations: Vec::new(),
            deltas: Vec::new(),
            warnings: vec![format!(
                "index freshness is {freshness} — high-confidence architecture verdict refused; repair the index before relying on Martin/MI deltas or layer checks"
            )],
        };
    }

    let current_by: BTreeMap<&str, &CrateSnapshot> =
        current.iter().map(|c| (c.crate_name.as_str(), c)).collect();
    let changed: Option<BTreeSet<&str>> =
        changed_crates.map(|c| c.iter().map(String::as_str).collect());

    let mut violations = Vec::new();
    let mut deltas = Vec::new();
    let rules = &baseline.rules;

    for row in &baseline.crates {
        if let Some(set) = &changed
            && !set.contains(row.crate_name.as_str())
        {
            continue;
        }
        let Some(now) = current_by.get(row.crate_name.as_str()) else {
            continue;
        };
        push_delta(
            &mut deltas,
            &row.crate_name,
            "D",
            row.distance,
            now.distance,
        );
        push_delta(
            &mut deltas,
            &row.crate_name,
            "I",
            row.instability,
            now.instability,
        );
        if let (Some(b), Some(c)) = (row.mi, now.mi) {
            push_delta(&mut deltas, &row.crate_name, "MI", b, c);
        }
        if now.distance > row.distance + rules.d_max_increase + f64::EPSILON {
            violations.push(DriftViolation {
                code: "D_INCREASE".to_string(),
                message: format!(
                    "D grew from {:.3} to {:.3} (max increase {:.3})",
                    row.distance, now.distance, rules.d_max_increase
                ),
                crate_name: Some(row.crate_name.clone()),
            });
        }
        let is_lower = row
            .layer
            .as_deref()
            .is_some_and(|l| l.eq_ignore_ascii_case("lower"));
        if rules.i_no_increase_lower_layers
            && is_lower
            && now.instability > row.instability + f64::EPSILON
        {
            violations.push(DriftViolation {
                code: "I_INCREASE_LOWER_LAYER".to_string(),
                message: format!(
                    "I grew from {:.3} to {:.3} on a lower-layer crate",
                    row.instability, now.instability
                ),
                crate_name: Some(row.crate_name.clone()),
            });
        }
        if let (Some(b), Some(c)) = (row.mi, now.mi)
            && b - c > rules.mi_max_decrease + f64::EPSILON
        {
            violations.push(DriftViolation {
                code: "MI_DROP".to_string(),
                message: format!(
                    "MI dropped from {b:.1} to {c:.1} (max drop {:.1})",
                    rules.mi_max_decrease
                ),
                crate_name: Some(row.crate_name.clone()),
            });
        }
        if rules.cc_max_shrink_only
            && let (Some(b), Some(c)) = (row.cc_max, now.cc_max)
            && c > b
        {
            violations.push(DriftViolation {
                code: "CC_MAX_GROW".to_string(),
                message: format!("CC_max grew from {b} to {c} (shrink-only)"),
                crate_name: Some(row.crate_name.clone()),
            });
        }
        if rules.cog_max_shrink_only
            && let (Some(b), Some(c)) = (row.cog_max, now.cog_max)
            && c > b
        {
            violations.push(DriftViolation {
                code: "COG_MAX_GROW".to_string(),
                message: format!("Cog_max grew from {b} to {c} (shrink-only)"),
                crate_name: Some(row.crate_name.clone()),
            });
        }
    }

    for hit in layer_hits {
        violations.push(DriftViolation {
            code: "LAYER_EDGE".to_string(),
            message: format!(
                "{} -[{}]-> {} ({})",
                hit.from_path, hit.rel_type, hit.to_path, hit.from_crate
            ),
            crate_name: Some(hit.from_crate.clone()),
        });
    }

    let verdict = if violations.is_empty() {
        DriftVerdict::Pass
    } else {
        DriftVerdict::Fail
    };
    ArchitectureDriftReport {
        verdict,
        freshness: "fresh".to_string(),
        high_confidence_claims: "allowed".to_string(),
        violations,
        deltas,
        warnings: Vec::new(),
    }
}

fn push_delta(
    deltas: &mut Vec<MetricDelta>,
    crate_name: &str,
    metric: &str,
    baseline: f64,
    current: f64,
) {
    deltas.push(MetricDelta {
        crate_name: crate_name.to_string(),
        metric: metric.to_string(),
        baseline,
        current,
        delta: current - baseline,
    });
}

/// A forbidden IMPORTS/CALLS hit returned by the layer Cypher query.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LayerViolationHit {
    pub from_crate: String,
    pub from_path: String,
    pub rel_type: String,
    pub to_path: String,
}

/// Build a Cypher query for configured layer constraints.
///
/// Uses path CONTAINS rather than a `crate` property, which the graph does not store.
pub fn layer_constraint_cypher(constraint: &LayerConstraint) -> String {
    let rels = constraint.edge_types.join("|");
    let except = if constraint.except_path_contains.is_empty() {
        String::new()
    } else {
        let clauses: Vec<String> = constraint
            .except_path_contains
            .iter()
            .map(|frag| format!("NOT b.path CONTAINS '{frag}'"))
            .collect();
        format!(" AND {}", clauses.join(" AND "))
    };
    let from_pred = constraint
        .from_crates
        .iter()
        .map(|c| format!("a.path CONTAINS '{c}'"))
        .collect::<Vec<_>>()
        .join(" OR ");
    let to_pred = format!("b.path CONTAINS '{}'", constraint.to_crate);
    format!(
        "MATCH (a)-[r:{rels}]->(b)\n\
         WHERE ({from_pred})\n\
           AND ({to_pred}){except}\n\
         RETURN a.path AS from_path, type(r) AS rel_type, b.path AS to_path"
    )
}

/// Parse graph rows from [`layer_constraint_cypher`] into gate hits.
pub fn layer_hits_from_rows(
    constraint: &LayerConstraint,
    rows: &[serde_json::Value],
) -> Vec<LayerViolationHit> {
    let mut hits = Vec::new();
    for row in rows {
        let from_path = row
            .get("from_path")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string();
        if from_path.is_empty() {
            continue;
        }
        let from_crate = constraint
            .from_crates
            .iter()
            .find(|c| from_path.contains(c.as_str()))
            .cloned()
            .unwrap_or_default();
        hits.push(LayerViolationHit {
            from_crate,
            from_path,
            rel_type: row
                .get("rel_type")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string(),
            to_path: row
                .get("to_path")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string(),
        });
    }
    hits
}

/// Aggregate architecture module rows into crate snapshots (module key = crate name).
pub fn snapshots_from_modules(modules: &[ModuleArchitectureMetrics]) -> Vec<CrateSnapshot> {
    modules
        .iter()
        .map(|m| CrateSnapshot {
            crate_name: crate_name_from_module(&m.module),
            ca: m.ca,
            ce: m.ce,
            instability: m.instability,
            abstractness: m.abstractness,
            distance: m.distance,
            mi: m.maintainability_index,
            cc_max: m.cc_max,
            cog_max: m.cog_max,
        })
        .collect()
}

fn crate_name_from_module(module: &str) -> String {
    // Crate granularity keys are crate directory names; directory keys may be `crates/foo`.
    Path::new(module)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(module)
        .to_string()
}

fn parse_baseline_tsv(text: &str) -> Result<ArchitectureBaseline, String> {
    let mut crates = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split_whitespace().collect();
        if i == 0
            && cols
                .first()
                .is_some_and(|c| c.eq_ignore_ascii_case("crate"))
        {
            continue;
        }
        if cols.len() < 8 {
            return Err(format!(
                "tsv line {} expected 8 columns, got {}",
                i + 1,
                cols.len()
            ));
        }
        crates.push(CrateBaseline {
            crate_name: cols[0].to_string(),
            ca: cols[1].parse().unwrap_or(0),
            ce: cols[2].parse().unwrap_or(0),
            instability: cols[3].parse().unwrap_or(0.0),
            abstractness: cols[4].parse().unwrap_or(0.0),
            distance: cols[5].parse().unwrap_or(0.0),
            mi: cols[6].parse().ok(),
            cc_max: cols[7].parse().ok(),
            cog_max: cols.get(8).and_then(|c| c.parse().ok()),
            layer: None,
        });
    }
    Ok(ArchitectureBaseline {
        rules: DriftRules::default(),
        crates,
        layer_constraints: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn baseline_row() -> CrateBaseline {
        CrateBaseline {
            crate_name: "wmg-cp".into(),
            ca: 12,
            ce: 9,
            instability: 0.43,
            abstractness: 0.18,
            distance: 0.39,
            mi: Some(72.0),
            cc_max: Some(14),
            cog_max: Some(21),
            layer: Some("lower".into()),
        }
    }

    fn current_ok() -> CrateSnapshot {
        CrateSnapshot {
            crate_name: "wmg-cp".into(),
            ca: 12,
            ce: 8,
            instability: 0.40,
            abstractness: 0.18,
            distance: 0.38,
            mi: Some(73.0),
            cc_max: Some(13),
            cog_max: Some(20),
        }
    }

    fn baseline() -> ArchitectureBaseline {
        ArchitectureBaseline {
            rules: DriftRules::default(),
            crates: vec![baseline_row()],
            layer_constraints: Vec::new(),
        }
    }

    #[test]
    fn pass_when_metrics_improve() {
        let report = compare_architecture_drift(&baseline(), &[current_ok()], &[], "fresh", None);
        assert_eq!(report.verdict, DriftVerdict::Pass);
        assert_eq!(report.high_confidence_claims, "allowed");
        assert!(report.violations.is_empty());
    }

    #[test]
    fn fail_when_d_grows_above_threshold() {
        let mut now = current_ok();
        now.distance = 0.50;
        let report = compare_architecture_drift(&baseline(), &[now], &[], "fresh", None);
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(
            report.violations.iter().any(|v| v.code == "D_INCREASE"),
            "{:?}",
            report.violations
        );
    }

    #[test]
    fn fail_when_layer_edge_present() {
        let hit = LayerViolationHit {
            from_crate: "wmg-twif".into(),
            from_path: "crates/wmg-twif/src/lib.rs".into(),
            rel_type: "IMPORTS".into(),
            to_path: "crates/wmg-cp/src/orchestrator.rs".into(),
        };
        let report =
            compare_architecture_drift(&baseline(), &[current_ok()], &[hit], "fresh", None);
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "LAYER_EDGE"));
    }

    #[test]
    fn warn_and_refuse_verdict_when_index_stale() {
        let mut now = current_ok();
        now.distance = 0.99;
        let report = compare_architecture_drift(&baseline(), &[now], &[], "stale", None);
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "refused");
        assert!(report.violations.is_empty());
        assert!(report.deltas.is_empty());
        assert!(report.warnings.iter().any(|w| w.contains("stale")));
    }

    #[test]
    fn fail_when_lower_layer_instability_grows() {
        let mut now = current_ok();
        now.instability = 0.60;
        let report = compare_architecture_drift(&baseline(), &[now], &[], "fresh", None);
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(
            report
                .violations
                .iter()
                .any(|v| v.code == "I_INCREASE_LOWER_LAYER")
        );
    }

    #[test]
    fn fail_when_mi_drops_more_than_five() {
        let mut now = current_ok();
        now.mi = Some(66.0);
        let report = compare_architecture_drift(&baseline(), &[now], &[], "fresh", None);
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "MI_DROP"));
    }

    #[test]
    fn fail_when_cc_max_grows() {
        let mut now = current_ok();
        now.cc_max = Some(20);
        let report = compare_architecture_drift(&baseline(), &[now], &[], "fresh", None);
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "CC_MAX_GROW"));
    }

    #[test]
    fn layer_hits_from_rows_maps_crate() {
        let c = LayerConstraint {
            from_crates: vec!["wmg-twif".into(), "wmg-tngf-cp".into()],
            to_crate: "wmg-cp".into(),
            except_path_contains: vec!["ports".into()],
            edge_types: vec!["IMPORTS".into(), "CALLS".into()],
        };
        let rows = vec![serde_json::json!({
            "from_path": "crates/wmg-twif/src/lib.rs",
            "rel_type": "IMPORTS",
            "to_path": "crates/wmg-cp/src/orchestrator.rs"
        })];
        let hits = layer_hits_from_rows(&c, &rows);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].from_crate, "wmg-twif");
    }

    #[test]
    fn layer_cypher_includes_ports_exception() {
        let c = LayerConstraint {
            from_crates: vec!["wmg-twif".into(), "wmg-tngf-cp".into()],
            to_crate: "wmg-cp".into(),
            except_path_contains: vec!["ports".into()],
            edge_types: vec!["IMPORTS".into(), "CALLS".into()],
        };
        let q = layer_constraint_cypher(&c);
        assert!(q.contains("a.path CONTAINS 'wmg-twif'"));
        assert!(q.contains("a.path CONTAINS 'wmg-tngf-cp'"));
        assert!(q.contains("b.path CONTAINS 'wmg-cp'"));
        assert!(q.contains("NOT b.path CONTAINS 'ports'"));
        assert!(q.contains("IMPORTS|CALLS"));
    }
}
