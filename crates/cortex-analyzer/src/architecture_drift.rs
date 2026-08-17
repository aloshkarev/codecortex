//! Architecture degradation gate: baseline snapshot, deltas, and layer checks.
//!
//! Martin metrics and Maintainability Index are computed by
//! [`crate::architecture::ArchitectureAnalyzer`]. This module compares a
//! shrink-only baseline with a current snapshot and refuses a high-confidence
//! verdict when index freshness is not `fresh`.

use cortex_core::{
    EdgeKind, ParseCompleteness, classify_parse_completeness, parse_completeness_reason,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::architecture::ModuleArchitectureMetrics;

/// Machine-readable reason: no baseline crate was scored against the snapshot.
///
/// Distinct from `parse_completeness` and `stale_index`. Covers an empty
/// baseline and a non-empty baseline with zero intersection after filters.
/// Zero deltas after a scored crate is not this reason.
pub const REASON_NO_CRATES_SCORED: &str = "no_crates_scored";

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
    /// Machine-readable reasons when claims are not `allowed` (`stale_index`,
    /// `parse_completeness`, `parse_completeness_unknown`, `no_crates_scored`).
    /// Empty when allowed.
    #[serde(default)]
    pub high_confidence_reason: Vec<String>,
    /// Completeness of the drift analysis scope. Always published; unknown is
    /// not omitted and is not treated as 1.0.
    #[serde(default)]
    pub parse_completeness: ParseCompleteness,
    #[serde(default)]
    pub violations: Vec<DriftViolation>,
    #[serde(default)]
    pub deltas: Vec<MetricDelta>,
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Crates present in the current snapshot but absent from the baseline.
    /// They are not scored; the operator should extend the baseline.
    #[serde(default)]
    pub unbaselined_crates: Vec<String>,
    /// Crates present in the baseline but missing from the current snapshot.
    #[serde(default)]
    pub missing_baseline_crates: Vec<String>,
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
/// Scoped parse completeness and an empty score set are folded in after
/// scoring: they cannot raise trust, cannot hide a `fail`, and do not erase
/// scored violations or deltas. Zero scored crates is `no_crates_scored`,
/// not a pass.
pub fn compare_architecture_drift(
    baseline: &ArchitectureBaseline,
    current: &[CrateSnapshot],
    layer_hits: &[LayerViolationHit],
    freshness: &str,
    changed_crates: Option<&[String]>,
    parse_completeness: &ParseCompleteness,
) -> ArchitectureDriftReport {
    let freshness_l = freshness.to_ascii_lowercase();
    if freshness_l != "fresh" {
        let mut reasons = vec!["stale_index".to_string()];
        if let Some(reason) = parse_completeness_reason(parse_completeness) {
            reasons.push(reason.to_string());
        }
        return ArchitectureDriftReport {
            verdict: DriftVerdict::Warn,
            freshness: freshness_l,
            high_confidence_claims: "refused".to_string(),
            high_confidence_reason: reasons,
            parse_completeness: parse_completeness.clone(),
            violations: Vec::new(),
            deltas: Vec::new(),
            warnings: vec![format!(
                "index freshness is {freshness} — high-confidence architecture verdict refused; repair the index before relying on Martin/MI deltas or layer checks"
            )],
            unbaselined_crates: Vec::new(),
            missing_baseline_crates: Vec::new(),
        };
    }

    let current_by: BTreeMap<&str, &CrateSnapshot> =
        current.iter().map(|c| (c.crate_name.as_str(), c)).collect();
    let changed: Option<BTreeSet<&str>> =
        changed_crates.map(|c| c.iter().map(String::as_str).collect());

    let mut violations = Vec::new();
    let mut deltas = Vec::new();
    let mut crates_scored = 0usize;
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
        crates_scored += 1;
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

    let (unbaselined_crates, missing_baseline_crates, warnings) =
        crate_inventory(baseline, current);

    let verdict = if violations.is_empty() {
        DriftVerdict::Pass
    } else {
        DriftVerdict::Fail
    };
    let mut report = ArchitectureDriftReport {
        verdict,
        freshness: "fresh".to_string(),
        high_confidence_claims: "allowed".to_string(),
        high_confidence_reason: Vec::new(),
        parse_completeness: parse_completeness.clone(),
        violations,
        deltas,
        warnings,
        unbaselined_crates,
        missing_baseline_crates,
    };
    apply_parse_completeness_to_drift(&mut report, parse_completeness);
    apply_no_crates_scored(&mut report, crates_scored);
    report
}

/// Fold an empty score set into a drift report.
///
/// Findings stay. Scoring nothing cannot raise trust. A `fail` stays `fail`.
/// Zero scored crates (empty baseline or zero intersection) downgrades `pass`
/// to `warn` and refuses high-confidence claims. Zero deltas after a crate
/// was scored is not this condition.
fn apply_no_crates_scored(report: &mut ArchitectureDriftReport, crates_scored: usize) {
    if crates_scored > 0 {
        return;
    }
    report
        .high_confidence_reason
        .push(REASON_NO_CRATES_SCORED.to_string());
    report.high_confidence_claims = "refused".to_string();
    if report.verdict == DriftVerdict::Pass {
        report.verdict = DriftVerdict::Warn;
    }
    report.warnings.push(
        "no baseline crate was scored against the current snapshot — high-confidence architecture verdict refused; empty baseline or zero intersection is not a pass".to_string(),
    );
}

/// Fold scoped parse completeness into a scored drift report.
///
/// Findings stay. Completeness cannot raise trust. A `fail` stays `fail`.
/// Unknown or below-threshold completeness downgrades `pass` to `warn`.
fn apply_parse_completeness_to_drift(
    report: &mut ArchitectureDriftReport,
    completeness: &ParseCompleteness,
) {
    let trust = classify_parse_completeness(completeness);
    let Some(reason) = parse_completeness_reason(completeness) else {
        return;
    };
    report.high_confidence_reason.push(reason.to_string());
    report.high_confidence_claims = trust.label().to_string();
    if report.verdict == DriftVerdict::Pass {
        report.verdict = DriftVerdict::Warn;
    }
    let warning = match completeness {
        ParseCompleteness::Unknown => {
            "parse completeness is unknown — high-confidence architecture verdict limited; empty scope or failed file-row load is not completeness 1.0".to_string()
        }
        ParseCompleteness::Known {
            ratio,
            files_ok,
            files_in_scope,
            files_with_error,
            ..
        } => format!(
            "parse completeness {ratio:.4} ({files_ok}/{files_in_scope} files ok, {files_with_error} with errors) — high-confidence architecture verdict {}; unparsed files hide edges",
            trust.label()
        ),
    };
    report.warnings.push(warning);
}

/// Crates in `current` but not in the baseline, and the reverse.
///
/// Inventory gaps are warnings, not gate failures: a new crate is unevaluated
/// until the operator extends the baseline; a removed crate is reported so it
/// cannot disappear from the report silently.
fn crate_inventory(
    baseline: &ArchitectureBaseline,
    current: &[CrateSnapshot],
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let baseline_names: BTreeSet<&str> = baseline
        .crates
        .iter()
        .map(|c| c.crate_name.as_str())
        .collect();
    let current_names: BTreeSet<&str> = current.iter().map(|c| c.crate_name.as_str()).collect();

    let mut unbaselined = Vec::new();
    let mut missing = Vec::new();
    let mut warnings = Vec::new();
    for name in current_names.difference(&baseline_names) {
        unbaselined.push((*name).to_string());
        warnings.push(format!(
            "crate `{name}` is in the current snapshot but not in the baseline — it was not scored; update the baseline"
        ));
    }
    for name in baseline_names.difference(&current_names) {
        missing.push((*name).to_string());
        warnings.push(format!(
            "crate `{name}` is in the baseline but missing from the current snapshot — it was not scored"
        ));
    }
    (unbaselined, missing, warnings)
}

/// Map changed file paths to crate directory names (`crates/<name>/...`).
pub fn crates_from_changed_paths(paths: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for p in paths {
        let mut parts = p.split(['/', '\\']);
        let mut found = false;
        while let Some(seg) = parts.next() {
            if seg == "crates"
                && let Some(name) = parts.next()
            {
                if !out.iter().any(|c: &String| c == name) {
                    out.push(name.to_string());
                }
                found = true;
                break;
            }
        }
        if !found
            && let Some(name) = Path::new(p).file_name().and_then(|s| s.to_str())
            && !out.iter().any(|c: &String| c == name)
        {
            out.push(name.to_string());
        }
    }
    out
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

/// Parameterized Cypher for a layer constraint plus bound string parameters.
///
/// Relationship types in `MATCH (a)-[r:TYPE|...]->(b)` cannot be parameterized;
/// they are validated against [`EdgeKind::cypher_rel_type`] and rejected otherwise.
///
/// **Matching limitation:** predicates use `path CONTAINS $param`, not a dedicated
/// `crate` property (Module nodes do not store `crate`). Substring matches can
/// false-positive (`wmg-cp` vs `wmg-cp-bin`) or miss crates whose path does not
/// contain the crate directory name. Changing this requires graph-layout data
/// and is out of scope for this gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerConstraintQuery {
    pub cypher: String,
    pub params: Vec<(String, String)>,
}

impl LayerConstraintQuery {
    /// Bindings for [`cortex_graph::GraphClient::query_with_params`].
    pub fn params_for_graph(&self) -> Vec<(&str, String)> {
        self.params
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect()
    }
}

/// Build a parameterized Cypher query for configured layer constraints.
///
/// String values (`from_crates`, `to_crate`, `except_path_contains`) are bound as
/// `$from_N` / `$to_crate` / `$except_N` — never interpolated into the query text.
/// `edge_types` are allow-listed; anything else returns an error.
pub fn layer_constraint_query(
    constraint: &LayerConstraint,
) -> Result<LayerConstraintQuery, String> {
    if constraint.from_crates.is_empty() {
        return Err("layer constraint from_crates must not be empty".to_string());
    }
    if constraint.to_crate.is_empty() {
        return Err("layer constraint to_crate must not be empty".to_string());
    }
    let rels = validated_rel_types(&constraint.edge_types)?;

    let mut params = Vec::new();
    let mut from_preds = Vec::new();
    for (i, crate_name) in constraint.from_crates.iter().enumerate() {
        let key = format!("from_{i}");
        from_preds.push(format!("a.path CONTAINS ${key}"));
        params.push((key, crate_name.clone()));
    }
    params.push(("to_crate".to_string(), constraint.to_crate.clone()));

    let mut except = String::new();
    for (i, frag) in constraint.except_path_contains.iter().enumerate() {
        let key = format!("except_{i}");
        except.push_str(&format!(" AND NOT b.path CONTAINS ${key}"));
        params.push((key, frag.clone()));
    }

    let from_pred = from_preds.join(" OR ");
    let cypher = format!(
        "MATCH (a)-[r:{rels}]->(b)\n\
         WHERE ({from_pred})\n\
           AND (b.path CONTAINS $to_crate){except}\n\
         RETURN a.path AS from_path, type(r) AS rel_type, b.path AS to_path"
    );
    Ok(LayerConstraintQuery { cypher, params })
}

fn validated_rel_types(types: &[String]) -> Result<String, String> {
    if types.is_empty() {
        return Err("layer constraint edge_types must not be empty".to_string());
    }
    let mut rels = Vec::new();
    for raw in types {
        let rel = allow_listed_rel_type(raw)?;
        if !rels.contains(&rel) {
            rels.push(rel);
        }
    }
    Ok(rels.join("|"))
}

fn allow_listed_rel_type(raw: &str) -> Result<&'static str, String> {
    for kind in EDGE_KIND_ALLOW_LIST {
        if kind.cypher_rel_type() == raw {
            return Ok(kind.cypher_rel_type());
        }
    }
    Err(format!(
        "layer constraint edge type {raw:?} is not on the allow-list of graph relationship types"
    ))
}

const EDGE_KIND_ALLOW_LIST: &[EdgeKind] = &[
    EdgeKind::Contains,
    EdgeKind::Calls,
    EdgeKind::Imports,
    EdgeKind::Inherits,
    EdgeKind::Implements,
    EdgeKind::HasParameter,
    EdgeKind::DefinedIn,
    EdgeKind::References,
    EdgeKind::Uses,
    EdgeKind::Throws,
    EdgeKind::Returns,
    EdgeKind::HasField,
    EdgeKind::HasMethod,
    EdgeKind::HasProperty,
    EdgeKind::Documents,
    EdgeKind::Annotates,
    EdgeKind::MemberOf,
    EdgeKind::TypeReference,
    EdgeKind::FieldAccess,
    EdgeKind::SimilarTo,
    EdgeKind::Overrides,
    EdgeKind::ControlFlow,
    EdgeKind::EmitsSpan,
    EdgeKind::EmitsMetric,
];

/// Parse graph rows from [`layer_constraint_query`] into gate hits.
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

    fn concept_scope() -> ParseCompleteness {
        // Live TWAG concept/ File rows: 613/812 ≈ 0.7549.
        known_parse(613, 812, 199)
    }

    fn crates_scope() -> ParseCompleteness {
        // Live TWAG crates/ File rows: 405/405.
        known_parse(405, 405, 0)
    }

    #[test]
    fn pass_when_metrics_improve() {
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &fully_parsed(),
        );
        assert_eq!(report.verdict, DriftVerdict::Pass);
        assert_eq!(report.high_confidence_claims, "allowed");
        assert!(report.violations.is_empty());
    }

    #[test]
    fn fail_when_d_grows_above_threshold() {
        let mut now = current_ok();
        now.distance = 0.50;
        let report =
            compare_architecture_drift(&baseline(), &[now], &[], "fresh", None, &fully_parsed());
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
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[hit],
            "fresh",
            None,
            &fully_parsed(),
        );
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "LAYER_EDGE"));
    }

    #[test]
    fn warn_and_refuse_verdict_when_index_stale() {
        let mut now = current_ok();
        now.distance = 0.99;
        let report =
            compare_architecture_drift(&baseline(), &[now], &[], "stale", None, &fully_parsed());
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
        let report =
            compare_architecture_drift(&baseline(), &[now], &[], "fresh", None, &fully_parsed());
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
        let report =
            compare_architecture_drift(&baseline(), &[now], &[], "fresh", None, &fully_parsed());
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "MI_DROP"));
    }

    #[test]
    fn fail_when_cc_max_grows() {
        let mut now = current_ok();
        now.cc_max = Some(20);
        let report =
            compare_architecture_drift(&baseline(), &[now], &[], "fresh", None, &fully_parsed());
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
        let q = layer_constraint_query(&c).expect("valid constraint");
        assert!(q.cypher.contains("$from_0"));
        assert!(q.cypher.contains("$from_1"));
        assert!(q.cypher.contains("$to_crate"));
        assert!(q.cypher.contains("$except_0"));
        assert!(q.cypher.contains("IMPORTS|CALLS"));
        assert_eq!(param(&q, "from_0"), Some("wmg-twif"));
        assert_eq!(param(&q, "from_1"), Some("wmg-tngf-cp"));
        assert_eq!(param(&q, "to_crate"), Some("wmg-cp"));
        assert_eq!(param(&q, "except_0"), Some("ports"));
    }

    fn param<'a>(q: &'a LayerConstraintQuery, name: &str) -> Option<&'a str> {
        q.params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    fn injection_constraint() -> LayerConstraint {
        LayerConstraint {
            from_crates: vec!["x' OR '1'='1".into()],
            to_crate: r#"wmg-cp'; MATCH (n) DETACH DELETE n //"#.into(),
            except_path_contains: vec![r#"ports\'; CREATE (x:Pwned) //"#.into()],
            edge_types: vec!["IMPORTS".into()],
        }
    }

    #[test]
    fn layer_cypher_treats_apostrophe_backslash_and_or_injection_as_params() {
        let q = layer_constraint_query(&injection_constraint()).expect("valid constraint");
        assert!(
            !q.cypher.contains("OR '1'='1"),
            "boolean injection leaked into Cypher: {}",
            q.cypher
        );
        assert!(
            !q.cypher.contains("DETACH DELETE"),
            "appended operator leaked into Cypher: {}",
            q.cypher
        );
        assert!(
            !q.cypher.contains("CREATE (x:Pwned)"),
            "appended operator leaked into Cypher: {}",
            q.cypher
        );
        assert!(
            !q.cypher.contains(r#"ports\'"#),
            "backslash payload leaked into Cypher: {}",
            q.cypher
        );
        assert_eq!(param(&q, "from_0"), Some("x' OR '1'='1"));
        assert_eq!(
            param(&q, "to_crate"),
            Some(r#"wmg-cp'; MATCH (n) DETACH DELETE n //"#)
        );
        assert_eq!(
            param(&q, "except_0"),
            Some(r#"ports\'; CREATE (x:Pwned) //"#)
        );
    }

    #[test]
    fn layer_cypher_rejects_edge_type_not_on_allow_list() {
        let c = LayerConstraint {
            from_crates: vec!["wmg-twif".into()],
            to_crate: "wmg-cp".into(),
            except_path_contains: Vec::new(),
            edge_types: vec!["IMPORTS|CALLS]->(x) RETURN 1//".into()],
        };
        let err = layer_constraint_query(&c).expect_err("injected rel type must be rejected");
        assert!(
            err.contains("allow-list") || err.contains("edge type"),
            "expected allow-list error, got {err}"
        );
    }

    #[test]
    fn new_crate_absent_from_baseline_is_warned_not_failed() {
        let extra = CrateSnapshot {
            crate_name: "wmg-new".into(),
            ca: 1,
            ce: 1,
            instability: 0.5,
            abstractness: 0.5,
            distance: 0.0,
            mi: Some(80.0),
            cc_max: Some(5),
            cog_max: Some(5),
        };
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok(), extra],
            &[],
            "fresh",
            None,
            &fully_parsed(),
        );
        assert_eq!(report.verdict, DriftVerdict::Pass);
        assert_eq!(report.unbaselined_crates, vec!["wmg-new".to_string()]);
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("wmg-new") && w.contains("baseline")),
            "{:?}",
            report.warnings
        );
    }

    #[test]
    fn removed_crate_missing_from_current_is_warned_not_failed() {
        let report =
            compare_architecture_drift(&baseline(), &[], &[], "fresh", None, &fully_parsed());
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "refused");
        assert_eq!(
            report.high_confidence_reason,
            vec!["no_crates_scored".to_string()]
        );
        assert_eq!(report.missing_baseline_crates, vec!["wmg-cp".to_string()]);
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("wmg-cp") && w.contains("missing")),
            "{:?}",
            report.warnings
        );
        assert!(report.deltas.is_empty());
        assert!(report.violations.is_empty());
    }

    fn empty_baseline() -> ArchitectureBaseline {
        ArchitectureBaseline {
            rules: DriftRules::default(),
            crates: Vec::new(),
            layer_constraints: Vec::new(),
        }
    }

    #[test]
    fn empty_baseline_is_not_pass_allowed() {
        let report = compare_architecture_drift(
            &empty_baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &crates_scope(),
        );
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "refused");
        assert_eq!(
            report.high_confidence_reason,
            vec!["no_crates_scored".to_string()]
        );
        assert_eq!(report.unbaselined_crates, vec!["wmg-cp".to_string()]);
        assert!(report.deltas.is_empty());
        assert!(report.violations.is_empty());
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("no crate") || w.contains("not scored")),
            "{:?}",
            report.warnings
        );
    }

    #[test]
    fn zero_baseline_intersection_is_not_pass_allowed() {
        let other = CrateSnapshot {
            crate_name: "wmg-up".into(),
            ca: 1,
            ce: 1,
            instability: 0.5,
            abstractness: 0.5,
            distance: 0.0,
            mi: Some(80.0),
            cc_max: Some(5),
            cog_max: Some(5),
        };
        let report =
            compare_architecture_drift(&baseline(), &[other], &[], "fresh", None, &crates_scope());
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "refused");
        assert_eq!(
            report.high_confidence_reason,
            vec!["no_crates_scored".to_string()]
        );
        assert!(report.deltas.is_empty());
        assert_eq!(report.unbaselined_crates, vec!["wmg-up".to_string()]);
        assert_eq!(report.missing_baseline_crates, vec!["wmg-cp".to_string()]);
    }

    #[test]
    fn empty_deltas_after_scoring_is_not_no_crates_scored() {
        // A scored crate always emits D/I today; this locks the criterion to
        // "zero intersection", not "zero deltas".
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &fully_parsed(),
        );
        assert!(!report.deltas.is_empty());
        assert!(
            !report
                .high_confidence_reason
                .iter()
                .any(|r| r == "no_crates_scored")
        );
        assert_eq!(report.verdict, DriftVerdict::Pass);
        assert_eq!(report.high_confidence_claims, "allowed");
    }

    #[test]
    fn fail_is_not_demoted_when_no_crates_scored() {
        let hit = LayerViolationHit {
            from_crate: "wmg-twif".into(),
            from_path: "crates/wmg-twif/src/lib.rs".into(),
            rel_type: "IMPORTS".into(),
            to_path: "crates/wmg-cp/src/orchestrator.rs".into(),
        };
        let report = compare_architecture_drift(
            &empty_baseline(),
            &[current_ok()],
            &[hit],
            "fresh",
            None,
            &crates_scope(),
        );
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "LAYER_EDGE"));
        assert_eq!(
            report.high_confidence_reason,
            vec!["no_crates_scored".to_string()]
        );
        assert_eq!(report.high_confidence_claims, "refused");
    }

    #[test]
    fn no_crates_scored_does_not_raise_completeness_limited() {
        let report = compare_architecture_drift(
            &empty_baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &concept_scope(),
        );
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "refused");
        assert!(
            report
                .high_confidence_reason
                .iter()
                .any(|r| r == "no_crates_scored"),
            "{:?}",
            report.high_confidence_reason
        );
        assert!(
            report
                .high_confidence_reason
                .iter()
                .any(|r| r == cortex_core::REASON_PARSE_COMPLETENESS),
            "{:?}",
            report.high_confidence_reason
        );
    }

    #[test]
    fn crates_from_changed_paths_extracts_crate_dir() {
        let names = crates_from_changed_paths(&[
            "crates/wmg-cp/src/lib.rs".into(),
            "crates/wmg-up/src/fwd.rs".into(),
            "crates/wmg-cp/src/attach.rs".into(),
        ]);
        assert_eq!(names, vec!["wmg-cp".to_string(), "wmg-up".to_string()]);
    }

    #[test]
    fn concept_scope_downgrades_pass_and_keeps_deltas() {
        let completeness = concept_scope();
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &completeness,
        );
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "limited");
        assert_eq!(
            report.high_confidence_reason,
            vec![cortex_core::REASON_PARSE_COMPLETENESS.to_string()]
        );
        assert!(report.violations.is_empty());
        assert!(
            !report.deltas.is_empty(),
            "completeness must not wipe deltas"
        );
        assert_eq!(report.parse_completeness, completeness);
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("parse completeness") && w.contains("0.7549")),
            "{:?}",
            report.warnings
        );
    }

    #[test]
    fn crates_scope_does_not_fire_parse_completeness() {
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &crates_scope(),
        );
        assert_eq!(report.verdict, DriftVerdict::Pass);
        assert_eq!(report.high_confidence_claims, "allowed");
        assert!(report.high_confidence_reason.is_empty());
        assert!(
            !report
                .high_confidence_reason
                .iter()
                .any(|r| r.contains("parse_completeness"))
        );
    }

    #[test]
    fn unknown_parse_completeness_is_not_pass() {
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[],
            "fresh",
            None,
            &ParseCompleteness::Unknown,
        );
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_ne!(report.high_confidence_claims, "allowed");
        assert_eq!(
            report.high_confidence_reason,
            vec![cortex_core::REASON_PARSE_COMPLETENESS_UNKNOWN.to_string()]
        );
        assert!(!report.deltas.is_empty());
    }

    #[test]
    fn fail_is_not_demoted_when_parse_completeness_is_low() {
        let mut now = current_ok();
        now.distance = 0.50;
        let hit = LayerViolationHit {
            from_crate: "wmg-twif".into(),
            from_path: "crates/wmg-twif/src/lib.rs".into(),
            rel_type: "IMPORTS".into(),
            to_path: "crates/wmg-cp/src/orchestrator.rs".into(),
        };
        let report = compare_architecture_drift(
            &baseline(),
            &[now],
            &[hit],
            "fresh",
            None,
            &concept_scope(),
        );
        assert_eq!(report.verdict, DriftVerdict::Fail);
        assert!(report.violations.iter().any(|v| v.code == "D_INCREASE"));
        assert!(report.violations.iter().any(|v| v.code == "LAYER_EDGE"));
        assert_eq!(
            report.high_confidence_reason,
            vec![cortex_core::REASON_PARSE_COMPLETENESS.to_string()]
        );
        assert!(!report.deltas.is_empty());
    }

    #[test]
    fn parse_completeness_cannot_upgrade_stale() {
        let report = compare_architecture_drift(
            &baseline(),
            &[current_ok()],
            &[],
            "stale",
            None,
            &crates_scope(),
        );
        assert_eq!(report.verdict, DriftVerdict::Warn);
        assert_eq!(report.high_confidence_claims, "refused");
        assert!(
            report
                .high_confidence_reason
                .iter()
                .any(|r| r == "stale_index"),
            "{:?}",
            report.high_confidence_reason
        );
        assert!(
            !report
                .high_confidence_reason
                .iter()
                .any(|r| r.contains("parse_completeness"))
        );
    }
}
