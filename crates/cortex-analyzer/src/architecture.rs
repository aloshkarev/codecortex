//! Architecture quality scorecard: Martin metrics + MI + hotspots.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::context::ProjectAnalysisContext;
use crate::coupling::{CouplingAnalyzer, extract_module_from_path};
use crate::metrics::{
    cognitive_complexity, cyclomatic_complexity, maintainability_index_from_source,
};

/// Per-module architecture metrics row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleArchitectureMetrics {
    pub module: String,
    pub ca: usize,
    pub ce: usize,
    pub instability: f64,
    pub abstractness: f64,
    pub distance: f64,
    pub cohesion_score: Option<f64>,
    pub lcom: Option<f64>,
    pub maintainability_index: Option<f64>,
    pub avg_cyclomatic: Option<f64>,
    pub avg_cognitive: Option<f64>,
}

/// Ranked hotspot lists for agent prioritization.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArchitectureHotspots {
    /// Modules farthest from the main sequence (high D).
    pub high_distance: Vec<String>,
    /// High afferent coupling with high instability (rigid dependency risk).
    pub rigid_dependency_risk: Vec<String>,
    /// Lowest maintainability index modules.
    pub low_maintainability: Vec<String>,
}

/// Bounded architecture / quantitative quality report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureQualityReport {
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
    pub fn analyze(
        &self,
        include_path_prefixes: &[String],
        top_n: usize,
        budget_tokens: usize,
    ) -> ArchitectureQualityReport {
        let mut warnings = vec![
            "Cohesion field-access is approximated from callee module targets when building from graph context.".to_string(),
        ];

        let max_modules = top_n
            .max(1)
            .min((budget_tokens / 50).max(1))
            .min(500);

        let all_modules: HashSet<String> = self
            .coupling_modules()
            .into_iter()
            .filter(|m| path_allowed(m, include_path_prefixes))
            .collect();

        // Group function definitions by module for MI sampling.
        let mut files_by_module: HashMap<String, HashSet<String>> = HashMap::new();
        for locs in self.context.symbols().definitions.values() {
            for loc in locs {
                let module = extract_module_from_path(&loc.file_path);
                if !path_allowed(&module, include_path_prefixes) {
                    continue;
                }
                files_by_module
                    .entry(module)
                    .or_default()
                    .insert(loc.file_path.clone());
            }
        }

        let mut modules: Vec<ModuleArchitectureMetrics> = Vec::new();
        let mut files_read = 0usize;
        const MAX_FILES: usize = 50;

        for module in &all_modules {
            let coupling = self.coupling.analyze_coupling(module);

            // Cohesion: collect methods/fields heuristically from definitions in module.
            let (methods, fields) = methods_and_fields_for_module(&self.context, module);
            let cohesion = if methods.is_empty() {
                None
            } else {
                Some(self.coupling.analyze_cohesion(module, &methods, &fields))
            };

            let mut mi_sum = 0.0;
            let mut cc_sum = 0.0;
            let mut cog_sum = 0.0;
            let mut mi_count = 0usize;

            if let Some(files) = files_by_module.get(module) {
                for file in files.iter().take(5) {
                    if files_read >= MAX_FILES {
                        break;
                    }
                    let path = Path::new(file);
                    // Resolve relative to repository when needed.
                    let resolved = if path.is_absolute() {
                        path.to_path_buf()
                    } else {
                        Path::new(self.context.repository_path()).join(path)
                    };
                    if let Ok(source) = fs::read_to_string(&resolved) {
                        files_read += 1;
                        // Cap source size for safety.
                        let snippet = if source.len() > 64_000 {
                            &source[..64_000]
                        } else {
                            &source
                        };
                        mi_sum += maintainability_index_from_source(snippet);
                        cc_sum += f64::from(cyclomatic_complexity(snippet));
                        cog_sum += f64::from(cognitive_complexity(snippet));
                        mi_count += 1;
                    }
                }
            }

            let (maintainability_index, avg_cyclomatic, avg_cognitive) = if mi_count > 0 {
                (
                    Some(mi_sum / mi_count as f64),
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
                cohesion_score: cohesion.as_ref().map(|c| c.cohesion_score),
                lcom: cohesion.as_ref().map(|c| c.lcom),
                maintainability_index,
                avg_cyclomatic,
                avg_cognitive,
            });
        }

        if files_read >= MAX_FILES {
            warnings.push(format!(
                "Maintainability Index sampled from at most {MAX_FILES} files; results are partial."
            ));
        }
        if modules.iter().all(|m| m.maintainability_index.is_none()) {
            warnings.push(
                "No source files readable for Maintainability Index; MI fields are null.".into(),
            );
        }

        // Sort by distance descending for hotspot selection, then truncate.
        modules.sort_by(|a, b| {
            b.distance
                .partial_cmp(&a.distance)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let hotspots = build_hotspots(&modules, top_n.max(1));

        if modules.len() > max_modules {
            modules.truncate(max_modules);
            warnings.push(format!(
                "Module rows capped at {max_modules} by budget_tokens/top_n."
            ));
        }

        let circular_dependencies = self.coupling.find_circular_dependencies();
        let unstable_modules: Vec<String> = self
            .coupling
            .find_unstable_modules()
            .into_iter()
            .map(|(m, _)| m)
            .filter(|m| path_allowed(m, include_path_prefixes))
            .collect();

        ArchitectureQualityReport {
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
        // Recompute module set via analyzing empty+deps by probing find_unstable + circular roots.
        // CouplingAnalyzer doesn't expose keys; rebuild from context.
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
        set.into_iter().collect()
    }
}

fn path_allowed(module: &str, prefixes: &[String]) -> bool {
    if prefixes.is_empty() {
        return true;
    }
    prefixes.iter().any(|p| module.starts_with(p.as_str()) || module.contains(p.as_str()))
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
            } else if kind.contains("FIELD") || kind.contains("PROPERTY") || kind.contains("VARIABLE")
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

fn build_hotspots(modules: &[ModuleArchitectureMetrics], top_n: usize) -> ArchitectureHotspots {
    let mut high_distance: Vec<(String, f64)> = modules
        .iter()
        .map(|m| (m.module.clone(), m.distance))
        .collect();
    high_distance.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut rigid: Vec<(String, f64)> = modules
        .iter()
        .filter(|m| m.ca >= 5 && m.instability >= 0.5)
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
        rigid_dependency_risk: rigid.into_iter().take(top_n).map(|(m, _)| m).collect(),
        low_maintainability: low_mi.into_iter().take(top_n).map(|(m, _)| m).collect(),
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
        let leaf = report
            .modules
            .iter()
            .find(|m| m.module == "src/leaf")
            .expect("leaf module");
        assert!((leaf.abstractness - 0.0).abs() < f64::EPSILON);
        assert!(!report.warnings.is_empty());
    }
}
