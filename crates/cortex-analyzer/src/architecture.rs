//! Architecture quality scorecard: Martin metrics + MI + hotspots.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::context::ProjectAnalysisContext;
use crate::coupling::{CouplingAnalyzer, extract_module_from_path};
use crate::metrics::{
    cognitive_complexity, cyclomatic_complexity, maintainability_index_from_source, metric_loc,
};

/// Martin main-sequence zone classification for a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchitectureZone {
    /// Near the ideal line A + I ≈ 1.
    MainSequence,
    /// Concrete and stable (hard to change, widely depended on) — high D risk.
    ZoneOfPain,
    /// Abstract and unstable (generalizations that still churn) — high D risk.
    ZoneOfUselessness,
}

impl ArchitectureZone {
    /// Classify from abstractness and instability.
    ///
    /// Thresholds: pain if A < 0.3 and I < 0.3; uselessness if A > 0.7 and I > 0.7;
    /// otherwise main sequence (including ideal unstable-concrete / stable-abstract).
    pub fn classify(abstractness: f64, instability: f64) -> Self {
        if abstractness < 0.3 && instability < 0.3 {
            Self::ZoneOfPain
        } else if abstractness > 0.7 && instability > 0.7 {
            Self::ZoneOfUselessness
        } else {
            Self::MainSequence
        }
    }
}

/// Per-module architecture metrics row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleArchitectureMetrics {
    pub module: String,
    pub ca: usize,
    pub ce: usize,
    pub instability: f64,
    pub abstractness: f64,
    pub distance: f64,
    pub zone: ArchitectureZone,
    pub type_count: usize,
    pub abstract_type_count: usize,
    pub cohesion_score: Option<f64>,
    pub lcom: Option<f64>,
    /// How cohesion was derived (`call_graph` or `field_access`).
    pub cohesion_basis: Option<String>,
    pub maintainability_index: Option<f64>,
    pub avg_cyclomatic: Option<f64>,
    pub avg_cognitive: Option<f64>,
    pub sampled_loc: Option<usize>,
}

/// Ranked hotspot lists for agent prioritization.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArchitectureHotspots {
    /// Modules farthest from the main sequence (high D).
    pub high_distance: Vec<String>,
    /// Concrete + stable modules with inbound dependents (zone of pain).
    pub zone_of_pain: Vec<String>,
    /// Abstract + unstable modules (zone of uselessness).
    pub zone_of_uselessness: Vec<String>,
    /// High afferent coupling with high instability (odd / risky mix).
    pub rigid_dependency_risk: Vec<String>,
    /// Lowest maintainability index modules.
    pub low_maintainability: Vec<String>,
}

/// Aggregate scorecard for agent-facing summaries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureSummary {
    pub module_count: usize,
    pub mean_distance: f64,
    pub mean_instability: f64,
    pub mean_abstractness: f64,
    pub mean_maintainability_index: Option<f64>,
    pub zone_of_pain_count: usize,
    pub zone_of_uselessness_count: usize,
    pub main_sequence_count: usize,
    pub cycle_count: usize,
    pub unstable_module_count: usize,
}

/// Bounded architecture / quantitative quality report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureQualityReport {
    pub summary: ArchitectureSummary,
    pub modules: Vec<ModuleArchitectureMetrics>,
    pub hotspots: ArchitectureHotspots,
    pub system_coupling_score: f64,
    pub duplication_pct: Option<f64>,
    pub circular_dependencies: Vec<Vec<String>>,
    pub unstable_modules: Vec<String>,
    pub warnings: Vec<String>,
    pub suggested_next_tools: Vec<String>,
}

/// Builds architecture quality reports from project analysis context.
pub struct ArchitectureAnalyzer {
    coupling: CouplingAnalyzer,
    context: ProjectAnalysisContext,
}

impl ArchitectureAnalyzer {
    pub fn from_context(context: ProjectAnalysisContext) -> Self {
        let coupling = CouplingAnalyzer::from_context(&context);
        Self { coupling, context }
    }

    /// Analyze architecture metrics with path filters and budgets.
    ///
    /// **Budget semantics**
    /// - `top_n == 0` and/or `budget_tokens == 0` → **full project**: no module-row cap,
    ///   high MI file sampling (whole-repo analysis).
    /// - Otherwise `max_modules = min(top_n, budget_tokens/50)` (no low artificial ceiling).
    pub fn analyze(
        &self,
        include_path_prefixes: &[String],
        top_n: usize,
        budget_tokens: usize,
    ) -> ArchitectureQualityReport {
        let mut warnings = Vec::new();

        let unlimited = top_n == 0 || budget_tokens == 0;
        // When limited: ~50 tokens per module row (soft). No hard 500-module clamp —
        // monorepos routinely exceed that for whole-project analysis.
        let max_modules = if unlimited {
            usize::MAX
        } else {
            top_n
                .max(1)
                .min((budget_tokens / 50).max(1))
                .min(50_000)
        };
        // Hotspot list length (still bounded so agents get a short priority list).
        let hotspot_n = if unlimited {
            100
        } else {
            top_n.max(1).min(500)
        };
        // Global MI source sample budget; scales with token budget.
        let max_files = if unlimited {
            10_000
        } else {
            (budget_tokens / 40).clamp(80, 5_000)
        };
        // Files sampled per module for MI/CC.
        let files_per_module = if unlimited { 16 } else { 8 };

        let all_modules: HashSet<String> = self
            .coupling_modules()
            .into_iter()
            .filter(|m| path_allowed(m, include_path_prefixes))
            .collect();

        if all_modules.is_empty() || is_sparse_architecture_index(self.context.symbols()) {
            warnings.push(architecture_data_warning(
                &self.context,
                all_modules.is_empty(),
            ));
        }

        // Prefer sampling files that define the most symbols in each module.
        let mut files_by_module: HashMap<String, HashMap<String, usize>> = HashMap::new();
        for locs in self.context.symbols().definitions.values() {
            for loc in locs {
                let module = extract_module_from_path(&loc.file_path);
                if !path_allowed(&module, include_path_prefixes) {
                    continue;
                }
                *files_by_module
                    .entry(module)
                    .or_default()
                    .entry(loc.file_path.clone())
                    .or_default() += 1;
            }
        }

        let mut modules: Vec<ModuleArchitectureMetrics> = Vec::new();
        let mut files_read = 0usize;

        for module in &all_modules {
            let coupling = self.coupling.analyze_coupling(module);
            let (type_count, abstract_type_count) = self.coupling.type_counts_for(module);
            let zone = ArchitectureZone::classify(coupling.abstractness, coupling.instability);

            let (methods, fields) = methods_and_fields_for_module(&self.context, module);
            let (cohesion_score, lcom, cohesion_basis) =
                compute_module_cohesion(&self.context, module, &methods, &fields, &self.coupling);

            let mut mi_weighted = 0.0;
            let mut weight_sum = 0.0;
            let mut cc_sum = 0.0;
            let mut cog_sum = 0.0;
            let mut mi_count = 0usize;
            let mut sampled_loc = 0usize;

            if let Some(file_weights) = files_by_module.get(module) {
                let mut ranked: Vec<(&String, usize)> =
                    file_weights.iter().map(|(p, c)| (p, *c)).collect();
                ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

                for (file, _) in ranked.into_iter().take(files_per_module) {
                    // Global sample budget only when limited; full-project samples every module.
                    if !unlimited && files_read >= max_files {
                        break;
                    }
                    let path = Path::new(file);
                    let resolved = if path.is_absolute() {
                        path.to_path_buf()
                    } else {
                        Path::new(self.context.repository_path()).join(path)
                    };
                    if let Ok(source) = fs::read_to_string(&resolved) {
                        files_read += 1;
                        // Truncate on a char boundary (UTF-8 sources may include multi-byte glyphs).
                        let snippet = if source.len() > 64_000 {
                            let mut end = 64_000;
                            while end > 0 && !source.is_char_boundary(end) {
                                end -= 1;
                            }
                            &source[..end]
                        } else {
                            &source
                        };
                        let loc = metric_loc(snippet);
                        let weight = loc.max(1) as f64;
                        mi_weighted += maintainability_index_from_source(snippet) * weight;
                        weight_sum += weight;
                        cc_sum += f64::from(cyclomatic_complexity(snippet));
                        cog_sum += f64::from(cognitive_complexity(snippet));
                        sampled_loc = sampled_loc.saturating_add(loc);
                        mi_count += 1;
                    }
                }
            }

            let (maintainability_index, avg_cyclomatic, avg_cognitive) = if mi_count > 0 {
                (
                    Some(mi_weighted / weight_sum),
                    Some(cc_sum / mi_count as f64),
                    Some(cog_sum / mi_count as f64),
                )
            } else {
                (None, None, None)
            };

            modules.push(ModuleArchitectureMetrics {
                module: module.clone(),
                ca: coupling.ca,
                ce: coupling.ce,
                instability: coupling.instability,
                abstractness: coupling.abstractness,
                distance: coupling.distance,
                zone,
                type_count,
                abstract_type_count,
                cohesion_score,
                lcom,
                cohesion_basis,
                maintainability_index,
                avg_cyclomatic,
                avg_cognitive,
                sampled_loc: if sampled_loc > 0 {
                    Some(sampled_loc)
                } else {
                    None
                },
            });
        }

        if files_read >= max_files {
            warnings.push(format!(
                "Maintainability Index sampled from at most {max_files} files; results are partial."
            ));
        }
        if unlimited {
            warnings.push(format!(
                "Full-project budget (top_n=0 or budget_tokens=0): all {} modules retained; MI sampled from {files_read} files.",
                modules.len()
            ));
        }
        if modules.iter().all(|m| m.maintainability_index.is_none()) {
            warnings.push(
                "No source files readable for Maintainability Index; MI fields are null.".into(),
            );
        }
        if modules.iter().any(|m| m.cohesion_basis.as_deref() == Some("call_graph")) {
            warnings.push(
                "Cohesion uses intra-module call overlap when field-access edges are unavailable."
                    .into(),
            );
        }

        let hotspots = build_hotspots(&modules, hotspot_n);
        let hotspot_set: HashSet<&str> = hotspots
            .high_distance
            .iter()
            .chain(hotspots.zone_of_pain.iter())
            .chain(hotspots.zone_of_uselessness.iter())
            .chain(hotspots.rigid_dependency_risk.iter())
            .chain(hotspots.low_maintainability.iter())
            .map(String::as_str)
            .collect();

        // Prefer hotspot modules when truncating for budget; full-project keeps all.
        modules.sort_by(|a, b| {
            let a_hot = hotspot_set.contains(a.module.as_str());
            let b_hot = hotspot_set.contains(b.module.as_str());
            b_hot.cmp(&a_hot).then_with(|| {
                b.distance
                    .partial_cmp(&a.distance)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        });

        if !unlimited && modules.len() > max_modules {
            modules.truncate(max_modules);
            warnings.push(format!(
                "Module rows capped at {max_modules} by budget_tokens/top_n (hotspots retained first). Use --top-n 0 --budget-tokens 0 for whole-project."
            ));
        }

        let cycle_cap = if unlimited { 500 } else { 50 };
        let circular_dependencies: Vec<Vec<String>> = self
            .coupling
            .find_circular_dependencies()
            .into_iter()
            .filter(|cycle| {
                cycle
                    .iter()
                    .any(|m| path_allowed(m, include_path_prefixes))
            })
            .take(cycle_cap)
            .collect();

        let unstable_modules: Vec<String> = self
            .coupling
            .find_unstable_modules()
            .into_iter()
            .map(|(m, _)| m)
            .filter(|m| path_allowed(m, include_path_prefixes))
            .collect();

        let summary = build_summary(&modules, circular_dependencies.len(), unstable_modules.len());

        ArchitectureQualityReport {
            summary,
            modules,
            hotspots,
            system_coupling_score: self.coupling.system_coupling_score(),
            duplication_pct: None,
            circular_dependencies,
            unstable_modules,
            warnings,
            suggested_next_tools: vec![
                "calculate_cyclomatic_complexity".into(),
                "find_dead_code".into(),
                "get_patch_context".into(),
            ],
        }
    }

    fn coupling_modules(&self) -> Vec<String> {
        let mut set: HashSet<String> = HashSet::new();
        for (m, deps) in &self.context.symbols().module_dependencies {
            set.insert(m.clone());
            set.extend(deps.iter().cloned());
        }
        for (m, deps) in &self.context.symbols().module_dependents {
            set.insert(m.clone());
            set.extend(deps.iter().cloned());
        }
        for t in &self.context.symbols().type_definitions {
            set.insert(extract_module_from_path(&t.file_path));
        }
        // Seed modules from function/method definition paths when deps/types are sparse.
        for locs in self.context.symbols().definitions.values() {
            for loc in locs {
                set.insert(extract_module_from_path(&loc.file_path));
            }
        }
        set.into_iter().collect()
    }
}

/// Index is sparse when we have symbols but no cross-module dependency edges.
fn is_sparse_architecture_index(symbols: &crate::context::ProjectSymbolIndex) -> bool {
    let has_symbols = !symbols.all_functions.is_empty()
        || !symbols.type_definitions.is_empty()
        || !symbols.definitions.is_empty();
    has_symbols && symbols.module_dependencies.is_empty()
}

fn architecture_data_warning(context: &ProjectAnalysisContext, modules_empty: bool) -> String {
    let symbols = context.symbols();
    let branch = context.branch().unwrap_or("(none)");
    let functions = symbols.all_functions.len().max(symbols.definitions.len());
    let types = symbols.type_definitions.len().max(symbols.all_types.len());
    let module_deps: usize = symbols.module_dependencies.values().map(HashSet::len).sum();
    let status = if modules_empty {
        "No architecture modules discovered"
    } else {
        "Architecture index is sparse (no module dependency edges)"
    };
    format!(
        "{status} for repo={} branch={} functions={} types={} module_deps={}. \
         Ensure the FalkorDB index is populated and paths match repository_path.",
        context.repository_path(),
        branch,
        functions,
        types,
        module_deps
    )
}

fn path_allowed(module: &str, prefixes: &[String]) -> bool {
    if prefixes.is_empty() {
        return true;
    }
    prefixes
        .iter()
        .any(|p| module.starts_with(p.as_str()) || module.contains(p.as_str()))
}

fn methods_and_fields_for_module(
    context: &ProjectAnalysisContext,
    module: &str,
) -> (Vec<String>, Vec<String>) {
    let mut methods = Vec::new();
    let mut fields = Vec::new();
    for (name, locs) in &context.symbols().definitions {
        for loc in locs {
            if extract_module_from_path(&loc.file_path) != module {
                continue;
            }
            let kind = loc.kind.to_ascii_uppercase();
            if kind.contains("FUNCTION") || kind.contains("METHOD") {
                methods.push(name.clone());
            } else if kind.contains("FIELD")
                || kind.contains("PROPERTY")
                || kind.contains("VARIABLE")
            {
                fields.push(name.clone());
            }
        }
    }
    methods.sort();
    methods.dedup();
    fields.sort();
    fields.dedup();
    (methods, fields)
}

/// Prefer real field-access LCOM; otherwise call-overlap cohesion within the module.
fn compute_module_cohesion(
    context: &ProjectAnalysisContext,
    module: &str,
    methods: &[String],
    fields: &[String],
    coupling: &CouplingAnalyzer,
) -> (Option<f64>, Option<f64>, Option<String>) {
    if methods.len() < 2 {
        return (None, None, None);
    }

    if !fields.is_empty() {
        // Only use field LCOM when the analyzer actually recorded field accesses.
        let metrics = coupling.analyze_cohesion(module, methods, fields);
        if metrics.shared_field_methods > 0 || metrics.lcom < 1.0 {
            return (
                Some(metrics.cohesion_score),
                Some(metrics.lcom),
                Some("field_access".into()),
            );
        }
    }

    // Call-graph cohesion: methods that share callees (especially intra-module) are cohesive.
    let method_callees: Vec<HashSet<String>> = methods
        .iter()
        .map(|m| {
            context
                .symbols()
                .callees
                .get(m)
                .cloned()
                .unwrap_or_default()
        })
        .collect();

    let mut shared = 0usize;
    let mut non_shared = 0usize;
    for i in 0..methods.len() {
        for j in (i + 1)..methods.len() {
            if method_callees[i].is_empty() && method_callees[j].is_empty() {
                non_shared += 1;
                continue;
            }
            if method_callees[i]
                .intersection(&method_callees[j])
                .next()
                .is_some()
            {
                shared += 1;
            } else {
                non_shared += 1;
            }
        }
    }
    let total = shared + non_shared;
    if total == 0 {
        return (None, None, None);
    }
    let lcom = non_shared as f64 / total as f64;
    (Some(1.0 - lcom), Some(lcom), Some("call_graph".into()))
}

fn build_hotspots(modules: &[ModuleArchitectureMetrics], top_n: usize) -> ArchitectureHotspots {
    let mut high_distance: Vec<(String, f64)> = modules
        .iter()
        .filter(|m| m.distance >= 0.3)
        .map(|m| (m.module.clone(), m.distance))
        .collect();
    high_distance.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut pain: Vec<(String, f64)> = modules
        .iter()
        .filter(|m| m.zone == ArchitectureZone::ZoneOfPain && m.ca > 0)
        .map(|m| (m.module.clone(), m.ca as f64 * (1.0 - m.instability) * (1.0 + m.distance)))
        .collect();
    pain.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut useless: Vec<(String, f64)> = modules
        .iter()
        .filter(|m| m.zone == ArchitectureZone::ZoneOfUselessness)
        .map(|m| (m.module.clone(), m.instability * m.abstractness))
        .collect();
    useless.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Widely depended-on modules that are still unstable — dependency risk.
    let mut rigid: Vec<(String, f64)> = modules
        .iter()
        .filter(|m| m.ca >= 3 && m.instability >= 0.5)
        .map(|m| (m.module.clone(), m.ca as f64 * m.instability))
        .collect();
    rigid.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut low_mi: Vec<(String, f64)> = modules
        .iter()
        .filter_map(|m| m.maintainability_index.map(|mi| (m.module.clone(), mi)))
        .collect();
    low_mi.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    ArchitectureHotspots {
        high_distance: high_distance
            .into_iter()
            .take(top_n)
            .map(|(m, _)| m)
            .collect(),
        zone_of_pain: pain.into_iter().take(top_n).map(|(m, _)| m).collect(),
        zone_of_uselessness: useless.into_iter().take(top_n).map(|(m, _)| m).collect(),
        rigid_dependency_risk: rigid.into_iter().take(top_n).map(|(m, _)| m).collect(),
        low_maintainability: low_mi.into_iter().take(top_n).map(|(m, _)| m).collect(),
    }
}

fn build_summary(
    modules: &[ModuleArchitectureMetrics],
    cycle_count: usize,
    unstable_module_count: usize,
) -> ArchitectureSummary {
    let n = modules.len();
    if n == 0 {
        return ArchitectureSummary {
            module_count: 0,
            mean_distance: 0.0,
            mean_instability: 0.0,
            mean_abstractness: 0.0,
            mean_maintainability_index: None,
            zone_of_pain_count: 0,
            zone_of_uselessness_count: 0,
            main_sequence_count: 0,
            cycle_count,
            unstable_module_count,
        };
    }
    let mean_distance = modules.iter().map(|m| m.distance).sum::<f64>() / n as f64;
    let mean_instability = modules.iter().map(|m| m.instability).sum::<f64>() / n as f64;
    let mean_abstractness = modules.iter().map(|m| m.abstractness).sum::<f64>() / n as f64;
    let mi_vals: Vec<f64> = modules
        .iter()
        .filter_map(|m| m.maintainability_index)
        .collect();
    let mean_mi = if mi_vals.is_empty() {
        None
    } else {
        Some(mi_vals.iter().sum::<f64>() / mi_vals.len() as f64)
    };
    let zone_of_pain_count = modules
        .iter()
        .filter(|m| m.zone == ArchitectureZone::ZoneOfPain)
        .count();
    let zone_of_uselessness_count = modules
        .iter()
        .filter(|m| m.zone == ArchitectureZone::ZoneOfUselessness)
        .count();
    let main_sequence_count = modules
        .iter()
        .filter(|m| m.zone == ArchitectureZone::MainSequence)
        .count();

    ArchitectureSummary {
        module_count: n,
        mean_distance,
        mean_instability,
        mean_abstractness,
        mean_maintainability_index: mean_mi,
        zone_of_pain_count,
        zone_of_uselessness_count,
        main_sequence_count,
        cycle_count,
        unstable_module_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{ProjectSymbolIndex, SymbolLocation, TypeDefInfo};
    use std::collections::{HashMap, HashSet};

    #[test]
    fn architecture_report_uses_real_abstractness() {
        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert(
            "src/leaf".to_string(),
            HashSet::from([String::from("src/core")]),
        );

        let type_definitions = vec![
            TypeDefInfo {
                name: "CoreTrait".into(),
                file_path: "src/core/lib.rs".into(),
                line_number: 1,
                kind: "TRAIT".into(),
            },
            TypeDefInfo {
                name: "LeafStruct".into(),
                file_path: "src/leaf/mod.rs".into(),
                line_number: 1,
                kind: "STRUCT".into(),
            },
        ];

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            type_definitions,
            definitions: HashMap::from([(
                "leaf_fn".into(),
                vec![SymbolLocation {
                    file_path: "src/leaf/mod.rs".into(),
                    line_number: 10,
                    kind: "FUNCTION".into(),
                }],
            )]),
            ..Default::default()
        });

        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        let core = report
            .modules
            .iter()
            .find(|m| m.module == "src/core")
            .expect("core module");
        assert!((core.abstractness - 1.0).abs() < f64::EPSILON);
        assert_eq!(core.zone, ArchitectureZone::MainSequence); // A=1,I=0
        let leaf = report
            .modules
            .iter()
            .find(|m| m.module == "src/leaf")
            .expect("leaf module");
        assert!((leaf.abstractness - 0.0).abs() < f64::EPSILON);
        assert!(report.summary.module_count >= 2);
    }

    #[test]
    fn zone_of_pain_detected_for_stable_concrete() {
        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert("a".into(), HashSet::from(["pain".into()]));
        module_dependencies.insert("b".into(), HashSet::from(["pain".into()]));
        module_dependencies.insert("c".into(), HashSet::from(["pain".into()]));

        let type_definitions = vec![TypeDefInfo {
            name: "PainStruct".into(),
            file_path: "pain/mod.rs".into(),
            line_number: 1,
            kind: "STRUCT".into(),
        }];

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            type_definitions,
            ..Default::default()
        });

        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        let pain = report
            .modules
            .iter()
            .find(|m| m.module == "pain")
            .expect("pain");
        assert_eq!(pain.zone, ArchitectureZone::ZoneOfPain);
        assert!(report.hotspots.zone_of_pain.contains(&"pain".to_string()));
        assert!(report.summary.zone_of_pain_count >= 1);
    }

    #[test]
    fn zone_classify_helpers() {
        assert_eq!(
            ArchitectureZone::classify(0.0, 0.0),
            ArchitectureZone::ZoneOfPain
        );
        assert_eq!(
            ArchitectureZone::classify(1.0, 1.0),
            ArchitectureZone::ZoneOfUselessness
        );
        assert_eq!(
            ArchitectureZone::classify(1.0, 0.0),
            ArchitectureZone::MainSequence
        );
        assert_eq!(
            ArchitectureZone::classify(0.0, 1.0),
            ArchitectureZone::MainSequence
        );
    }

    #[test]
    fn call_graph_cohesion_scores_shared_callees() {
        let mut callees: HashMap<String, HashSet<String>> = HashMap::new();
        callees.insert("m1".into(), HashSet::from(["helper".into()]));
        callees.insert("m2".into(), HashSet::from(["helper".into()]));
        callees.insert("m3".into(), HashSet::from(["other".into()]));

        let mut definitions: HashMap<String, Vec<SymbolLocation>> = HashMap::new();
        for name in ["m1", "m2", "m3", "helper", "other"] {
            definitions.insert(
                name.into(),
                vec![SymbolLocation {
                    file_path: "mod/x.rs".into(),
                    line_number: 1,
                    kind: "FUNCTION".into(),
                }],
            );
        }

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            callees,
            definitions,
            ..Default::default()
        });
        let coupling = CouplingAnalyzer::from_context(&context);
        let methods = vec!["m1".into(), "m2".into(), "m3".into()];
        let (score, lcom, basis) =
            compute_module_cohesion(&context, "mod", &methods, &[], &coupling);
        assert_eq!(basis.as_deref(), Some("call_graph"));
        assert!(score.unwrap() > 0.0);
        assert!(lcom.unwrap() < 1.0);
    }

    #[test]
    fn circular_deps_respect_path_filter() {
        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert("keep/a".into(), HashSet::from(["keep/b".into()]));
        module_dependencies.insert("keep/b".into(), HashSet::from(["keep/a".into()]));
        module_dependencies.insert("other/x".into(), HashSet::from(["other/y".into()]));
        module_dependencies.insert("other/y".into(), HashSet::from(["other/x".into()]));

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            ..Default::default()
        });
        let report =
            ArchitectureAnalyzer::from_context(context).analyze(&[String::from("keep")], 20, 4000);
        assert!(!report.circular_dependencies.is_empty());
        for cycle in &report.circular_dependencies {
            assert!(cycle.iter().any(|m| m.starts_with("keep")));
        }
    }

    #[test]
    fn pascal_case_type_kinds_produce_abstractness() {
        // Graph stores kind via format!("{:?}", EntityKind) → PascalCase.
        let type_definitions = vec![
            TypeDefInfo {
                name: "CoreTrait".into(),
                file_path: "src/core/lib.rs".into(),
                line_number: 1,
                kind: "Trait".into(),
            },
            TypeDefInfo {
                name: "LeafStruct".into(),
                file_path: "src/leaf/mod.rs".into(),
                line_number: 1,
                kind: "Struct".into(),
            },
            TypeDefInfo {
                name: "ApiInterface".into(),
                file_path: "src/core/api.rs".into(),
                line_number: 1,
                kind: "Interface".into(),
            },
        ];
        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert(
            "src/leaf".into(),
            HashSet::from([String::from("src/core")]),
        );

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            type_definitions,
            ..Default::default()
        });
        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        let core = report
            .modules
            .iter()
            .find(|m| m.module == "src/core")
            .expect("core");
        assert_eq!(core.type_count, 2);
        assert_eq!(core.abstract_type_count, 2);
        assert!((core.abstractness - 1.0).abs() < f64::EPSILON);
        let leaf = report
            .modules
            .iter()
            .find(|m| m.module == "src/leaf")
            .expect("leaf");
        assert_eq!(leaf.abstract_type_count, 0);
        assert!((leaf.abstractness - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn call_derived_module_deps_produce_ca_ce() {
        // Simulate deps derived from cross-module CALLS (primary source in live graphs).
        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert(
            "crates/a/src".into(),
            HashSet::from([String::from("crates/b/src")]),
        );
        let mut module_dependents: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependents.insert(
            "crates/b/src".into(),
            HashSet::from([String::from("crates/a/src")]),
        );

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            module_dependents,
            definitions: HashMap::from([
                (
                    "fa".into(),
                    vec![SymbolLocation {
                        file_path: "crates/a/src/lib.rs".into(),
                        line_number: 1,
                        kind: "Function".into(),
                    }],
                ),
                (
                    "fb".into(),
                    vec![SymbolLocation {
                        file_path: "crates/b/src/lib.rs".into(),
                        line_number: 1,
                        kind: "Function".into(),
                    }],
                ),
            ]),
            all_functions: HashSet::from(["fa".into(), "fb".into()]),
            ..Default::default()
        });

        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        let a = report
            .modules
            .iter()
            .find(|m| m.module == "crates/a/src")
            .expect("module a");
        let b = report
            .modules
            .iter()
            .find(|m| m.module == "crates/b/src")
            .expect("module b");
        assert!(a.ce > 0, "expected efferent coupling from call-derived deps");
        assert!(b.ca > 0, "expected afferent coupling from call-derived deps");
    }

    #[test]
    fn coupling_modules_seeded_from_function_paths() {
        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            definitions: HashMap::from([(
                "only_fn".into(),
                vec![SymbolLocation {
                    file_path: "solo/mod.rs".into(),
                    line_number: 1,
                    kind: "Function".into(),
                }],
            )]),
            all_functions: HashSet::from(["only_fn".into()]),
            ..Default::default()
        });
        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        assert!(
            report.modules.iter().any(|m| m.module == "solo"),
            "expected module from function path, got {:?}",
            report.modules.iter().map(|m| &m.module).collect::<Vec<_>>()
        );
        // Sparse: functions present but no module deps → diagnostic warning.
        assert!(
            report.warnings.iter().any(|w| w.contains("sparse")
                || w.contains("No architecture modules")
                || w.contains("functions=")),
            "expected diagnostic with counts, got {:?}",
            report.warnings
        );
    }

    #[test]
    fn empty_index_warning_includes_repo_branch_counts() {
        let context = ProjectAnalysisContext::from_symbols_for_tests_with_repo(
            ProjectSymbolIndex::default(),
            "/tmp/my-repo",
            Some("main".into()),
        );
        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        assert!(report.modules.is_empty());
        let w = report.warnings.join(" ");
        assert!(w.contains("/tmp/my-repo"), "repo in warning: {w}");
        assert!(w.contains("main"), "branch in warning: {w}");
        assert!(w.contains("functions=0"), "counts in warning: {w}");
        assert!(w.contains("types=0"), "counts in warning: {w}");
        assert!(w.contains("module_deps=0"), "counts in warning: {w}");
    }

    #[test]
    fn field_access_from_context_drives_lcom() {
        let mut field_accesses: HashMap<String, HashSet<String>> = HashMap::new();
        field_accesses.insert("get_name".into(), HashSet::from(["name".into()]));
        field_accesses.insert("set_name".into(), HashSet::from(["name".into()]));
        field_accesses.insert("get_age".into(), HashSet::from(["age".into()]));

        let mut definitions: HashMap<String, Vec<SymbolLocation>> = HashMap::new();
        for name in ["get_name", "set_name", "get_age", "name", "age"] {
            let kind = if name == "name" || name == "age" {
                "Field"
            } else {
                "Method"
            };
            definitions.insert(
                name.into(),
                vec![SymbolLocation {
                    file_path: "person/mod.rs".into(),
                    line_number: 1,
                    kind: kind.into(),
                }],
            );
        }

        let context = ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            field_accesses,
            definitions,
            all_functions: HashSet::from([
                "get_name".into(),
                "set_name".into(),
                "get_age".into(),
            ]),
            ..Default::default()
        });
        let report = ArchitectureAnalyzer::from_context(context).analyze(&[], 20, 4000);
        let person = report
            .modules
            .iter()
            .find(|m| m.module == "person")
            .expect("person module");
        assert_eq!(person.cohesion_basis.as_deref(), Some("field_access"));
        assert!(person.lcom.is_some());
        assert!(person.cohesion_score.is_some());
    }
}
