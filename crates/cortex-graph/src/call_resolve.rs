//! Import-aware call-target disambiguation.
//!
//! Name-only unique matching invents cross-crate CALLS when two crates share a
//! function name. This module prefers the crate/module bound by `use` at the
//! call site, and refuses a cross-crate unique-name match when origin cannot
//! be established.

/// One in-repo function/method/macro that shares the callee name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalleeCandidate {
    pub id: String,
    pub path: String,
    pub parent_type: String,
}

/// Call-site facts loaded from a CALLS→CallTarget edge.
#[derive(Debug, Clone, Copy)]
pub struct CallSite<'a> {
    pub caller_path: &'a str,
    pub callee_name: &'a str,
    pub callee_qualifier: &'a str,
    pub callee_import: &'a str,
    pub callee_kind: &'a str,
}

/// Outcome of unique-fan-out resolution (never more than one target).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveDecision {
    Resolved(String),
    Ambiguous,
    Unresolved,
}

pub fn path_match(a: &str, b: &str) -> bool {
    a == b || a.ends_with(b) || b.ends_with(a)
}

fn normalize_crate_token(name: &str) -> String {
    name.replace('_', "-")
}

/// Crate directory token (`crates/<name>/` or `.../crates/<name>/`).
pub fn crate_token_from_path(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    for (i, part) in parts.iter().enumerate() {
        if *part == "crates"
            && let Some(name) = parts.get(i + 1)
            && !name.is_empty()
        {
            return Some(normalize_crate_token(name));
        }
    }
    None
}

pub fn same_crate(a: &str, b: &str) -> bool {
    match (crate_token_from_path(a), crate_token_from_path(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

pub fn path_belongs_to_crate(path: &str, crate_name: &str) -> bool {
    if crate_name.is_empty() {
        return false;
    }
    let want = normalize_crate_token(crate_name);
    let alt = crate_name.replace('-', "_");
    path.split(['/', '\\']).any(|part| {
        part == crate_name
            || part == want.as_str()
            || part == alt.as_str()
            || normalize_crate_token(part) == want
    })
}

fn is_std_prefix(first: &str) -> bool {
    matches!(first, "std" | "core" | "alloc")
}

fn remaining_module_segments(import: &str) -> Vec<&str> {
    let is_glob = import.contains("::*") || import.ends_with('*');
    let trimmed = import.trim().trim_end_matches('*').trim_end_matches(':');
    let mut segs: Vec<&str> = trimmed.split("::").filter(|s| !s.is_empty()).collect();
    if segs.is_empty() {
        return Vec::new();
    }
    segs.remove(0);
    if !is_glob && !segs.is_empty() {
        segs.pop();
    }
    segs.into_iter()
        .filter(|s| !matches!(*s, "crate" | "self" | "super" | "*"))
        .collect()
}

fn path_has_module_segments(path: &str, segments: &[&str]) -> bool {
    if segments.is_empty() {
        return true;
    }
    let lower = path.replace('\\', "/");
    segments.iter().all(|seg| {
        let hyphen = seg.replace('_', "-");
        let under = seg.replace('-', "_");
        [&hyphen, &under, &(*seg).to_string()]
            .into_iter()
            .any(|tok| {
                lower.contains(&format!("/{tok}/"))
                    || lower.contains(&format!("/{tok}.rs"))
                    || lower.ends_with(&format!("/{tok}"))
            })
    })
}

/// Whether `candidate_path` can be the origin named by `import` (`foo::bar` or `foo::*`).
pub fn path_matches_import(caller_path: &str, candidate_path: &str, import: &str) -> bool {
    let import = import.trim();
    if import.is_empty() {
        return false;
    }
    let origin = import.trim_end_matches('*').trim_end_matches(':').trim();
    let first = origin.split("::").next().unwrap_or("");
    if first.is_empty() {
        return false;
    }
    if is_std_prefix(first) {
        return false;
    }
    let modules = remaining_module_segments(import);
    if matches!(first, "crate" | "self") {
        return same_crate(caller_path, candidate_path)
            && path_has_module_segments(candidate_path, &modules);
    }
    if first == "super" {
        return same_crate(caller_path, candidate_path)
            && path_has_module_segments(candidate_path, &modules);
    }
    path_belongs_to_crate(candidate_path, first)
        && path_has_module_segments(candidate_path, &modules)
}

/// Recover a unique `crate::…::name` origin from File IMPORTS module ids.
pub fn infer_import_from_module_ids<'a>(
    callee_name: &str,
    imported: impl Iterator<Item = &'a str>,
) -> String {
    if callee_name.is_empty() {
        return String::new();
    }
    let suffix = format!("::{callee_name}");
    let mut hits: Vec<String> = Vec::new();
    for raw in imported {
        let s = raw.strip_prefix("module:").unwrap_or(raw).trim();
        if s.contains('{') || s.contains('\n') || s.contains('*') {
            continue;
        }
        if s.ends_with(&suffix) {
            hits.push(s.to_string());
        }
    }
    hits.sort();
    hits.dedup();
    if hits.len() == 1 {
        hits.pop().unwrap_or_default()
    } else {
        String::new()
    }
}

fn pick_from(
    cands: &[CalleeCandidate],
    pick_preferred: &impl Fn(&[String]) -> Option<String>,
) -> ResolveDecision {
    if cands.is_empty() {
        return ResolveDecision::Unresolved;
    }
    let ids: Vec<String> = cands.iter().map(|c| c.id.clone()).collect();
    match pick_preferred(&ids) {
        Some(id) => ResolveDecision::Resolved(id),
        None if ids.len() > 1 => ResolveDecision::Ambiguous,
        None => ResolveDecision::Unresolved,
    }
}

fn rust_caller(path: &str) -> bool {
    path.ends_with(".rs")
}

fn is_qualified(kind: &str) -> bool {
    kind == "qualified"
}

fn is_free(kind: &str) -> bool {
    kind.is_empty() || kind == "free"
}

/// Resolve a CallTarget using same-file, qualifier, import origin, neighborhood, then unique name.
///
/// Unique-name fallback applies to **free** functions only (same-crate Rust, repo-unique C).
/// Method/qualified calls require `parent_type` or import — a unique `new`/`analyze`
/// Function must not absorb overloads. Cross-crate unique-name matches for Rust free
/// functions are refused unless an import (or a crate-qualified path) names that crate.
pub fn decide_call_target(
    site: &CallSite<'_>,
    candidates: &[CalleeCandidate],
    in_neighborhood: impl Fn(&CalleeCandidate) -> bool,
    pick_preferred: impl Fn(&[String]) -> Option<String>,
) -> ResolveDecision {
    let _ = site.callee_name;
    // 1. same-file — qualified calls must match parent_type so a unique local
    // `new` does not steal `Other::new()`.
    let same_file: Vec<CalleeCandidate> = candidates
        .iter()
        .filter(|c| path_match(site.caller_path, &c.path))
        .filter(|c| site.callee_qualifier.is_empty() || c.parent_type == site.callee_qualifier)
        .cloned()
        .collect();
    match pick_from(&same_file, &pick_preferred) {
        ResolveDecision::Resolved(id) => return ResolveDecision::Resolved(id),
        ResolveDecision::Ambiguous if site.callee_qualifier.is_empty() => {
            // Two same-file overloads of a bare name stay CallTarget.
            return ResolveDecision::Ambiguous;
        }
        _ => {}
    }

    // 2. type qualifier (UFCS / parent_type)
    if !site.callee_qualifier.is_empty() {
        let by_parent: Vec<CalleeCandidate> = candidates
            .iter()
            .filter(|c| c.parent_type == site.callee_qualifier)
            .cloned()
            .collect();
        if let ResolveDecision::Resolved(id) = pick_from(&by_parent, &pick_preferred) {
            return ResolveDecision::Resolved(id);
        }
    }

    // 3. import-bound free functions — never fall through to another crate
    if is_free(site.callee_kind) && !site.callee_import.is_empty() {
        let matched: Vec<CalleeCandidate> = candidates
            .iter()
            .filter(|c| path_matches_import(site.caller_path, &c.path, site.callee_import))
            .cloned()
            .collect();
        if let ResolveDecision::Resolved(id) = pick_from(&matched, &pick_preferred) {
            return ResolveDecision::Resolved(id);
        }
        let local: Vec<CalleeCandidate> = matched
            .iter()
            .filter(|c| in_neighborhood(c))
            .cloned()
            .collect();
        return pick_from(&local, &pick_preferred);
    }

    // 4. crate/module-qualified free call (`other_crate::foo()`)
    if is_qualified(site.callee_kind) && !site.callee_qualifier.is_empty() {
        if is_std_prefix(site.callee_qualifier) {
            return ResolveDecision::Unresolved;
        }
        let matched: Vec<CalleeCandidate> = candidates
            .iter()
            .filter(|c| {
                path_belongs_to_crate(&c.path, site.callee_qualifier)
                    || path_has_module_segments(&c.path, &[site.callee_qualifier])
            })
            .cloned()
            .collect();
        if let ResolveDecision::Resolved(id) = pick_from(&matched, &pick_preferred) {
            return ResolveDecision::Resolved(id);
        }
        let local: Vec<CalleeCandidate> = candidates
            .iter()
            .filter(|c| in_neighborhood(c))
            .cloned()
            .collect();
        return pick_from(&local, &pick_preferred);
    }

    // 5. include / mod neighborhood
    let local: Vec<CalleeCandidate> = candidates
        .iter()
        .filter(|c| in_neighborhood(c))
        .cloned()
        .collect();
    match pick_from(&local, &pick_preferred) {
        ResolveDecision::Resolved(id) => return ResolveDecision::Resolved(id),
        ResolveDecision::Ambiguous => return ResolveDecision::Ambiguous,
        ResolveDecision::Unresolved => {}
    }

    // 6. unique-name for *free* functions (same-crate Rust, repo-unique C).
    // Methods: strict unique id only — `pick_preferred` must not collapse two
    // `impl new` overloads onto a unique Function/impl-file.
    if is_free(site.callee_kind) {
        if rust_caller(site.caller_path) {
            let same: Vec<CalleeCandidate> = candidates
                .iter()
                .filter(|c| same_crate(site.caller_path, &c.path))
                .cloned()
                .collect();
            return pick_from(&same, &pick_preferred);
        }
        return pick_from(candidates, &pick_preferred);
    }

    let ids: Vec<String> = candidates.iter().map(|c| c.id.clone()).collect();
    match unique_id(&ids) {
        Some(id) => ResolveDecision::Resolved(id),
        None if ids.len() > 1 => ResolveDecision::Ambiguous,
        None => ResolveDecision::Unresolved,
    }
}

/// Unique-id picker used by tests and as the default when ids are already unique.
pub fn unique_id(ids: &[String]) -> Option<String> {
    let mut uniq = ids.to_vec();
    uniq.sort();
    uniq.dedup();
    if uniq.len() == 1 { uniq.pop() } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(id: &str, path: &str, parent: &str) -> CalleeCandidate {
        CalleeCandidate {
            id: id.to_string(),
            path: path.to_string(),
            parent_type: parent.to_string(),
        }
    }

    fn site<'a>(
        caller: &'a str,
        name: &'a str,
        qual: &'a str,
        import: &'a str,
        kind: &'a str,
    ) -> CallSite<'a> {
        CallSite {
            caller_path: caller,
            callee_name: name,
            callee_qualifier: qual,
            callee_import: import,
            callee_kind: kind,
        }
    }

    fn never_neighborhood(_: &CalleeCandidate) -> bool {
        false
    }

    #[test]
    fn import_does_not_resolve_homonym_in_other_crate() {
        let caller = "/repo/crates/wmg-tngf-cp/src/gtp_session.rs";
        let cands = vec![
            cand(
                "lib",
                "/repo/third_party/tngf_cp/rgtpv2c/crates/rgtpv2c-session/src/procedures.rs",
                "",
            ),
            cand(
                "wrong",
                "/repo/crates/wmg-cp/src/orchestrator.rs",
                "Orchestrator",
            ),
        ];
        let d = decide_call_target(
            &site(
                caller,
                "prepare_create_session",
                "",
                "rgtpv2c_session::prepare_create_session",
                "free",
            ),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("lib".into()));
    }

    #[test]
    fn imported_name_resolves_to_origin_crate() {
        let caller = "/repo/crates/app/src/main.rs";
        let cands = vec![cand("helper", "/repo/crates/util/src/lib.rs", "")];
        let d = decide_call_target(
            &site(caller, "helper", "", "util::helper", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("helper".into()));
    }

    #[test]
    fn missing_import_origin_does_not_invent_cross_crate_edge() {
        let caller = "/repo/crates/wmg-tngf-cp/src/gtp_session.rs";
        let cands = vec![cand(
            "wrong",
            "/repo/crates/wmg-cp/src/orchestrator.rs",
            "Orchestrator",
        )];
        let d = decide_call_target(
            &site(
                caller,
                "prepare_create_session",
                "",
                "rgtpv2c_session::prepare_create_session",
                "free",
            ),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Unresolved);
    }

    #[test]
    fn unbound_rust_free_call_does_not_use_cross_crate_unique_name() {
        let caller = "/repo/crates/a/src/lib.rs";
        let cands = vec![cand("b", "/repo/crates/b/src/lib.rs", "")];
        let d = decide_call_target(
            &site(caller, "shared", "", "", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Unresolved);
    }

    #[test]
    fn unbound_rust_free_call_resolves_same_crate_unique_name() {
        let caller = "/repo/crates/a/src/app.rs";
        let cands = vec![cand("h", "/repo/crates/a/src/util.rs", "")];
        let d = decide_call_target(
            &site(caller, "helper", "", "", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("h".into()));
    }

    #[test]
    fn crate_path_import_stays_in_caller_crate() {
        let caller = "/repo/crates/app/src/app.rs";
        let cands = vec![
            cand("local", "/repo/crates/app/src/util.rs", ""),
            cand("other", "/repo/crates/other/src/util.rs", ""),
        ];
        let d = decide_call_target(
            &site(caller, "helper", "", "crate::util::helper", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("local".into()));
    }

    #[test]
    fn glob_import_filters_to_origin_crate() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![
            cand("lib", "/repo/crates/helper-crate/src/lib.rs", ""),
            cand("wrong", "/repo/crates/other/src/lib.rs", ""),
        ];
        let d = decide_call_target(
            &site(caller, "remote_helper", "", "helper_crate::*", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("lib".into()));
    }

    #[test]
    fn method_call_ignores_import_and_keeps_parent_type() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![
            cand("fn", "/repo/crates/libcrate/src/lib.rs", ""),
            cand("m", "/repo/crates/app/src/ty.rs", "T"),
        ];
        let d = decide_call_target(
            &site(
                caller,
                "prepare_create_session",
                "T",
                "libcrate::prepare_create_session",
                "method",
            ),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("m".into()));
    }

    #[test]
    fn c_unique_name_still_resolves_across_translation_units() {
        let caller = "/repo/src/a.c";
        let cands = vec![cand("h", "/repo/src/b.c", "")];
        let d = decide_call_target(
            &site(caller, "helper", "", "", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("h".into()));
    }

    #[test]
    fn same_file_wins_over_import() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![
            cand("local", "/repo/crates/app/src/lib.rs", ""),
            cand("remote", "/repo/crates/other/src/lib.rs", ""),
        ];
        let d = decide_call_target(
            &site(caller, "helper", "", "other::helper", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("local".into()));
    }

    #[test]
    fn two_impl_new_stay_ambiguous_not_unique_function() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![
            cand("a_new", "/repo/crates/app/src/a.rs", "A"),
            cand("b_new", "/repo/crates/app/src/b.rs", "B"),
            cand("fn_new", "/repo/crates/app/src/factory.rs", ""),
        ];
        let d = decide_call_target(
            &site(caller, "new", "", "", "method"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_ne!(
            d,
            ResolveDecision::Resolved("fn_new".into()),
            "overloaded new must not collapse to a unique Function"
        );
        assert!(
            matches!(d, ResolveDecision::Ambiguous | ResolveDecision::Unresolved),
            "expected CallTarget residual, got {d:?}"
        );
    }

    #[test]
    fn unique_method_name_may_resolve() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![cand("only", "/repo/crates/app/src/ty.rs", "T")];
        let d = decide_call_target(
            &site(caller, "draw", "", "", "method"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(
            d,
            ResolveDecision::Resolved("only".into()),
            "a truly unique method name may rewire, got {d:?}"
        );
    }

    #[test]
    fn qualified_new_does_not_steal_same_file_other_type() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![cand("a_new", caller, "A")];
        let d = decide_call_target(
            &site(caller, "new", "B", "", "qualified"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(
            d,
            ResolveDecision::Unresolved,
            "B::new must not resolve to same-file unique A::new, got {d:?}"
        );
    }

    #[test]
    fn same_file_unique_bare_name_still_rewires() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![cand("h", caller, "")];
        let d = decide_call_target(
            &site(caller, "helper", "", "", "free"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Resolved("h".into()));
    }

    #[test]
    fn two_same_file_analyze_overloads_stay_ambiguous() {
        let caller = "/repo/crates/app/src/lib.rs";
        let cands = vec![cand("a", caller, "A"), cand("b", caller, "B")];
        let d = decide_call_target(
            &site(caller, "analyze", "", "", "method"),
            &cands,
            never_neighborhood,
            unique_id,
        );
        assert_eq!(d, ResolveDecision::Ambiguous);
    }

    #[test]
    fn infer_import_from_unique_module_id() {
        let ids = [
            "module:rgtpv2c_session::prepare_create_session",
            "module:prepare_create_session",
            "file:crates/wmg-tngf-cp/src/gtp_txn.rs",
        ];
        assert_eq!(
            infer_import_from_module_ids("prepare_create_session", ids.into_iter()),
            "rgtpv2c_session::prepare_create_session"
        );
    }
}
