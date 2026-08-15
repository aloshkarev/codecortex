//! Compact implementer task pack: findings → symbols → scoped fix task.
//!
//! Assembly is pure (no graph I/O). Callers compose existing analyzer/MCP
//! queries (`find_span_emitters`, impact, tests, API contract) and pass the
//! results here so the orchestrator pays for one bounded payload instead of
//! four–five full tool envelopes.

use crate::telemetry::SpanEmitter;
use cortex_core::count_tokens;
use serde::{Deserialize, Serialize};

/// Input gathered from existing graph tools (not re-queried here).
#[derive(Debug, Clone, Default)]
pub struct FixTaskInputs {
    pub span_names: Vec<String>,
    pub chain_stage: Option<String>,
    pub broken_at: Option<String>,
    pub include_paths_hint: Vec<String>,
    pub emitters: Vec<SpanEmitter>,
    pub direct_callers: usize,
    pub transitive_callers: usize,
    pub affected_crates: Vec<String>,
    pub existing_tests: Vec<String>,
    pub api_signature: Option<String>,
    pub api_public: bool,
    pub crate_layer: Option<String>,
    /// Martin's D for the primary crate. `None` means not measured — never treat as 0.0.
    pub d_metric: Option<f64>,
    pub freshness: String,
    /// Other crates/subsystems visible in the repo (generic; not product-specific).
    pub known_crates: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrimarySymbol {
    pub file: String,
    pub symbol: String,
    pub line: u32,
    #[serde(rename = "crate")]
    pub crate_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlastRadius {
    pub direct_callers: usize,
    pub transitive_callers: usize,
    pub affected_crates: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TestPack {
    pub existing: Vec<String>,
    pub gaps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiContract {
    pub signature: String,
    pub public: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArchRisk {
    pub crate_layer: String,
    /// Omitted when the distance metric was not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d_metric: Option<f64>,
    pub layer_violation_risk: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FixTaskPack {
    pub primary_symbols: Vec<PrimarySymbol>,
    pub blast_radius: BlastRadius,
    pub tests: TestPack,
    pub api_contract: ApiContract,
    pub arch_risk: ArchRisk,
    pub suggested_include_paths: Vec<String>,
    pub suggested_forbidden_paths: Vec<String>,
    pub freshness: String,
    pub high_confidence: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub estimated_tokens: usize,
}

impl Default for FixTaskPack {
    fn default() -> Self {
        Self {
            primary_symbols: Vec::new(),
            blast_radius: BlastRadius {
                direct_callers: 0,
                transitive_callers: 0,
                affected_crates: Vec::new(),
            },
            tests: TestPack {
                existing: Vec::new(),
                gaps: Vec::new(),
            },
            api_contract: ApiContract {
                signature: String::new(),
                public: false,
            },
            arch_risk: ArchRisk {
                crate_layer: String::new(),
                d_metric: None,
                layer_violation_risk: "unknown".to_string(),
            },
            suggested_include_paths: Vec::new(),
            suggested_forbidden_paths: Vec::new(),
            freshness: "unknown".to_string(),
            high_confidence: false,
            explanation: None,
            warnings: Vec::new(),
            estimated_tokens: 0,
        }
    }
}

/// Generic vendor / generated / build-output prefixes that an implementer
/// must not rewrite. Product-specific crates are added from `known_crates`.
pub fn default_forbidden_prefixes() -> Vec<String> {
    vec![
        "third_party/".to_string(),
        "vendor/".to_string(),
        "node_modules/".to_string(),
        "target/".to_string(),
        ".git/".to_string(),
        "generated/".to_string(),
    ]
}

pub fn crate_name_from_path(path: &str) -> String {
    let mut parts = path.split(['/', '\\']);
    while let Some(p) = parts.next() {
        if p == "crates"
            && let Some(name) = parts.next()
            && !name.is_empty()
        {
            return name.to_string();
        }
    }
    String::new()
}

pub fn source_dir_for_file(path: &str) -> String {
    if let Some(idx) = path.rfind('/') {
        let dir = &path[..idx + 1];
        if let Some(src) = dir.find("/src/") {
            return format!("{}src/", &dir[..=src]);
        }
        return dir.to_string();
    }
    path.to_string()
}

fn hint_allows_crate(include_paths: &[String], crate_name: &str) -> bool {
    if crate_name.is_empty() {
        return true;
    }
    let needle = format!("crates/{crate_name}");
    include_paths
        .iter()
        .any(|p| p.contains(&needle) || p.contains(crate_name))
}

/// Build `suggested_forbidden_paths`: always vendor/generated prefixes, plus
/// sibling crates that are not in the write scope.
pub fn suggest_forbidden_paths(include_paths: &[String], known_crates: &[String]) -> Vec<String> {
    let mut out = default_forbidden_prefixes();
    for crate_name in known_crates {
        if crate_name.is_empty() {
            continue;
        }
        if hint_allows_crate(include_paths, crate_name) {
            continue;
        }
        let path = format!("crates/{crate_name}/");
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out.sort();
    out.dedup();
    out
}

fn freshness_is_fresh(label: &str) -> bool {
    label.eq_ignore_ascii_case("fresh")
}

fn layer_risk(freshness: &str, d_metric: Option<f64>) -> String {
    if !freshness_is_fresh(freshness) {
        return "unknown".to_string();
    }
    let Some(d_metric) = d_metric else {
        return "unknown".to_string();
    };
    if d_metric > 0.7 {
        "high".to_string()
    } else if d_metric > 0.4 {
        "medium".to_string()
    } else {
        "low".to_string()
    }
}

fn test_gaps(symbol: &str, existing: &[String]) -> Vec<String> {
    if existing.is_empty() && !symbol.is_empty() {
        vec![format!("no tests found for {symbol}")]
    } else {
        Vec::new()
    }
}

fn pack_tokens(pack: &FixTaskPack) -> usize {
    let json = serde_json::to_string(pack).unwrap_or_default();
    count_tokens(&json).0
}

fn shrink_to_budget(mut pack: FixTaskPack, budget_tokens: usize) -> FixTaskPack {
    let budget = budget_tokens.max(256);
    pack.estimated_tokens = pack_tokens(&pack);
    if pack.estimated_tokens <= budget {
        return pack;
    }
    pack.warnings.push("truncated_for_budget".to_string());
    while pack.primary_symbols.len() > 1 && pack_tokens(&pack) > budget {
        pack.primary_symbols.pop();
    }
    while pack.blast_radius.affected_crates.len() > 2 && pack_tokens(&pack) > budget {
        pack.blast_radius.affected_crates.pop();
    }
    while pack.tests.existing.len() > 2 && pack_tokens(&pack) > budget {
        pack.tests.existing.pop();
    }
    pack.estimated_tokens = pack_tokens(&pack);
    pack
}

/// Assemble a compact fix-task pack. Does not invent symbols when emitters are empty.
pub fn assemble_fix_task(inputs: FixTaskInputs, budget_tokens: usize) -> FixTaskPack {
    let freshness = if inputs.freshness.trim().is_empty() {
        "unknown".to_string()
    } else {
        inputs.freshness.clone()
    };
    let high_confidence = freshness_is_fresh(&freshness);
    let mut warnings = Vec::new();
    if !high_confidence {
        warnings.push(format!(
            "index freshness is {freshness}; do not treat this pack as a high-confidence verdict"
        ));
    }
    if inputs.d_metric.is_none() {
        warnings.push(
            "arch_risk.d_metric was not measured (no architecture row or unusable index); layer_violation_risk is unknown, not low".to_string(),
        );
    }

    let mut primary_symbols: Vec<PrimarySymbol> = Vec::new();
    for emitter in &inputs.emitters {
        if emitter.name.is_empty() {
            continue;
        }
        primary_symbols.push(PrimarySymbol {
            crate_name: crate_name_from_path(&emitter.file),
            file: emitter.file.clone(),
            symbol: emitter.name.clone(),
            line: emitter.line,
        });
    }

    let explanation = if primary_symbols.is_empty() {
        let spans = if inputs.span_names.is_empty() {
            "no span names provided".to_string()
        } else {
            format!(
                "no emitters for span name(s): {}",
                inputs.span_names.join(", ")
            )
        };
        Some(format!(
            "{spans}; refusing to invent symbols. Route to TemporalCorrelator if findings lack symbol_refs."
        ))
    } else {
        None
    };

    let primary = primary_symbols.first();
    let crate_layer = inputs
        .crate_layer
        .clone()
        .or_else(|| primary.map(|p| p.crate_name.clone()))
        .unwrap_or_default();

    let mut include_paths = inputs.include_paths_hint.clone();
    if let Some(sym) = primary {
        let src = source_dir_for_file(&sym.file);
        if !src.is_empty()
            && !include_paths
                .iter()
                .any(|p| p == &src || src.starts_with(p))
        {
            include_paths.push(src);
        }
    }
    include_paths.sort();
    include_paths.dedup();

    let mut known = inputs.known_crates.clone();
    known.extend(inputs.affected_crates.iter().cloned());
    if let Some(sym) = primary.filter(|s| !s.crate_name.is_empty()) {
        known.push(sym.crate_name.clone());
    }
    known.sort();
    known.dedup();

    let forbidden = suggest_forbidden_paths(&include_paths, &known);
    let symbol_name = primary.map(|p| p.symbol.as_str()).unwrap_or("");
    let existing_tests = inputs.existing_tests.clone();
    let gaps = test_gaps(symbol_name, &existing_tests);

    let signature = inputs.api_signature.clone().unwrap_or_else(|| {
        if symbol_name.is_empty() {
            String::new()
        } else {
            format!("{symbol_name}(...)")
        }
    });

    let pack = FixTaskPack {
        blast_radius: BlastRadius {
            direct_callers: inputs.direct_callers,
            transitive_callers: inputs.transitive_callers,
            affected_crates: inputs.affected_crates.clone(),
        },
        tests: TestPack {
            existing: existing_tests,
            gaps,
        },
        api_contract: ApiContract {
            signature,
            public: inputs.api_public,
        },
        arch_risk: ArchRisk {
            crate_layer,
            d_metric: inputs.d_metric,
            layer_violation_risk: layer_risk(&freshness, inputs.d_metric),
        },
        suggested_include_paths: include_paths,
        suggested_forbidden_paths: forbidden,
        freshness,
        high_confidence,
        explanation,
        warnings,
        estimated_tokens: 0,
        primary_symbols,
    };
    shrink_to_budget(pack, budget_tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emitter(file: &str, name: &str, line: u32) -> SpanEmitter {
        SpanEmitter {
            file: file.to_string(),
            name: name.to_string(),
            line,
            callers: vec!["ingress".to_string(), "retry".to_string()],
        }
    }

    fn realistic_inputs() -> FixTaskInputs {
        FixTaskInputs {
            span_names: vec!["app.session.create".to_string()],
            chain_stage: Some("gtpc".to_string()),
            broken_at: Some("create_session".to_string()),
            include_paths_hint: vec!["crates/session-cp/src/".to_string()],
            emitters: vec![emitter(
                "crates/session-cp/src/orchestrator.rs",
                "handle_create_session",
                42,
            )],
            direct_callers: 3,
            transitive_callers: 11,
            affected_crates: vec!["session-cp".to_string(), "session-up".to_string()],
            existing_tests: vec![
                "crates/session-cp/src/orchestrator.rs::tests::create_ok".to_string(),
            ],
            api_signature: Some("pub async fn handle_create_session(...)".to_string()),
            api_public: true,
            crate_layer: Some("session-cp".to_string()),
            d_metric: Some(0.21),
            freshness: "fresh".to_string(),
            known_crates: vec![
                "session-cp".to_string(),
                "session-up".to_string(),
                "telemetry".to_string(),
            ],
        }
    }

    #[test]
    fn pack_has_required_fields_and_fits_budget() {
        let pack = assemble_fix_task(realistic_inputs(), 600);
        assert!(!pack.primary_symbols.is_empty());
        assert_eq!(pack.primary_symbols[0].symbol, "handle_create_session");
        assert_eq!(pack.primary_symbols[0].crate_name, "session-cp");
        assert_eq!(pack.blast_radius.direct_callers, 3);
        assert_eq!(pack.blast_radius.transitive_callers, 11);
        assert!(!pack.tests.existing.is_empty());
        assert!(!pack.api_contract.signature.is_empty());
        assert_eq!(pack.arch_risk.crate_layer, "session-cp");
        assert!(!pack.suggested_include_paths.is_empty());
        assert!(!pack.suggested_forbidden_paths.is_empty());
        assert_eq!(pack.freshness, "fresh");
        assert!(pack.high_confidence);
        assert!(
            pack.estimated_tokens <= 600,
            "estimated_tokens={} exceeds budget",
            pack.estimated_tokens
        );
        // Realistic pack measured 202 tokens (chars/4) vs 5×800=4000 for five envelopes.
        assert!(
            pack.estimated_tokens < 400,
            "pack grew to {} tokens; keep it well under one envelope",
            pack.estimated_tokens
        );
        let five_call_floor = 5 * 800;
        assert!(
            pack.estimated_tokens < five_call_floor,
            "pack ({}) must be smaller than five separate ~800-token envelopes",
            pack.estimated_tokens
        );
    }

    #[test]
    fn stale_index_is_not_high_confidence() {
        let mut inputs = realistic_inputs();
        inputs.freshness = "stale".to_string();
        let pack = assemble_fix_task(inputs, 2000);
        assert_eq!(pack.freshness, "stale");
        assert!(!pack.high_confidence);
        assert!(pack.warnings.iter().any(|w| w.contains("stale")));
        assert_eq!(pack.arch_risk.layer_violation_risk, "unknown");
    }

    #[test]
    fn unknown_span_returns_empty_symbols_with_explanation() {
        let inputs = FixTaskInputs {
            span_names: vec!["does.not.exist".to_string()],
            freshness: "fresh".to_string(),
            include_paths_hint: vec!["crates/session-cp/src/".to_string()],
            known_crates: vec!["session-cp".to_string(), "telemetry".to_string()],
            ..FixTaskInputs::default()
        };
        let pack = assemble_fix_task(inputs, 2000);
        assert!(pack.primary_symbols.is_empty());
        let explanation = pack
            .explanation
            .expect("honest empty result needs explanation");
        assert!(explanation.contains("does.not.exist"));
        assert!(!explanation.contains("handle_create_session"));
        assert!(!pack.suggested_forbidden_paths.is_empty());
    }

    #[test]
    fn forbidden_paths_not_empty_on_realistic_input() {
        let pack = assemble_fix_task(realistic_inputs(), 2000);
        assert!(
            pack.suggested_forbidden_paths
                .iter()
                .any(|p| p == "third_party/"),
            "vendor tree must be forbidden: {:?}",
            pack.suggested_forbidden_paths
        );
        assert!(
            pack.suggested_forbidden_paths
                .iter()
                .any(|p| p.contains("telemetry")),
            "out-of-scope sibling crate must be forbidden: {:?}",
            pack.suggested_forbidden_paths
        );
        assert!(
            !pack
                .suggested_forbidden_paths
                .iter()
                .any(|p| p.contains("session-cp")),
            "in-scope crate must not be forbidden: {:?}",
            pack.suggested_forbidden_paths
        );
    }

    #[test]
    fn layer_violation_risk_changes_with_measured_d_metric() {
        for (d, risk) in [(0.21, "low"), (0.41, "medium"), (0.71, "high")] {
            let mut inputs = realistic_inputs();
            inputs.d_metric = Some(d);
            let pack = assemble_fix_task(inputs, 2000);
            assert_eq!(pack.arch_risk.d_metric, Some(d));
            assert_eq!(
                pack.arch_risk.layer_violation_risk, risk,
                "d_metric={d} should classify as {risk}"
            );
        }
    }

    #[test]
    fn measured_zero_d_metric_is_low_unmeasured_is_unknown() {
        let mut measured = realistic_inputs();
        measured.d_metric = Some(0.0);
        let pack = assemble_fix_task(measured, 2000);
        assert_eq!(pack.arch_risk.d_metric, Some(0.0));
        assert_eq!(pack.arch_risk.layer_violation_risk, "low");

        let mut unmeasured = realistic_inputs();
        unmeasured.d_metric = None;
        let pack = assemble_fix_task(unmeasured, 2000);
        assert_eq!(pack.arch_risk.d_metric, None);
        assert_eq!(pack.arch_risk.layer_violation_risk, "unknown");
        assert!(
            pack.warnings
                .iter()
                .any(|w| w.contains("d_metric was not measured")),
            "unmeasured metric must warn, not look like low risk: {:?}",
            pack.warnings
        );
        let json = serde_json::to_value(&pack).expect("serialize");
        assert!(
            json["arch_risk"].get("d_metric").is_none(),
            "unmeasured d_metric must be omitted, not serialized as 0.0: {}",
            json["arch_risk"]
        );
    }

    #[test]
    fn pack_uses_architecture_distance_from_known_coupling() {
        use crate::architecture::{ArchitectureAnalyzer, d_metric_for_module};
        use crate::context::{ProjectAnalysisContext, ProjectSymbolIndex, TypeDefInfo};
        use std::collections::{HashMap, HashSet};

        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert("a".into(), HashSet::from(["pain".into()]));
        module_dependencies.insert("b".into(), HashSet::from(["pain".into()]));
        module_dependencies.insert("c".into(), HashSet::from(["pain".into()]));
        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            type_definitions: vec![TypeDefInfo {
                name: "PainStruct".into(),
                file_path: "pain/mod.rs".into(),
                line_number: 1,
                kind: "STRUCT".into(),
            }],
            ..Default::default()
        });
        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        let d = d_metric_for_module(&report.modules, "pain").expect("pain D");
        assert!(d > 0.7, "zone-of-pain fixture must be high D, got {d}");
        let mut inputs = realistic_inputs();
        inputs.crate_layer = Some("pain".into());
        inputs.d_metric = Some(d);
        let pack = assemble_fix_task(inputs, 2000);
        assert_eq!(pack.arch_risk.d_metric, Some(d));
        assert_eq!(pack.arch_risk.layer_violation_risk, "high");
        assert_eq!(pack.arch_risk.crate_layer, "pain");
    }
}
