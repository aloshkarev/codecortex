//! RED tests for language-agnostic telemetry call-argument extraction.
//!
//! Callers (indexer) supply callee names and argument index; this crate
//! walks the tree-sitter AST and classifies the name argument as a string
//! literal or a dynamic site (`format!`, identifier, concat, …).

use cortex_core::Language;
use cortex_parser::telemetry::{CallName, extract_call_name_args};
use std::path::Path;

fn rust_extract(
    source: &str,
    callees: &[&str],
    name_arg_index: usize,
) -> Vec<(CallName, u32, String)> {
    extract_call_name_args(
        source,
        Path::new("src/lib.rs"),
        Language::Rust,
        callees,
        name_arg_index,
    )
    .into_iter()
    .map(|site| {
        (
            site.name,
            site.line,
            site.enclosing_function.unwrap_or_default(),
        )
    })
    .collect()
}

#[test]
fn extracts_literal_span_name_from_matching_callee() {
    let source = r#"
        fn attach() {
            start_span("wmg.gtpc.create_session", &[]);
        }
    "#;
    let sites = rust_extract(source, &["start_span"], 0);
    let literals: Vec<_> = sites
        .iter()
        .filter_map(|(n, _, fn_name)| match n {
            CallName::Literal(s) => Some((s.as_str(), fn_name.as_str())),
            CallName::Dynamic { .. } => None,
        })
        .collect();
    assert_eq!(literals, vec![("wmg.gtpc.create_session", "attach")]);
}

#[test]
fn extracts_scoped_callee_and_qualified_path() {
    let source = r#"
        fn worker() {
            wmg_telemetry::start_span_with_parent("wmg.sta.der", &[], None);
        }
    "#;
    let sites = rust_extract(
        source,
        &[
            "wmg_telemetry::start_span_with_parent",
            "start_span_with_parent",
        ],
        0,
    );
    match &sites[0].0 {
        CallName::Literal(s) => assert_eq!(s, "wmg.sta.der"),
        other => panic!("expected literal, got {other:?}"),
    }
    assert_eq!(sites[0].2, "worker");
}

#[test]
fn does_not_extract_when_callee_does_not_match() {
    let source = r#"
        fn attach() {
            start_span("wmg.attach", &[]);
            other_fn("wmg.attach", &[]);
        }
    "#;
    let sites = rust_extract(source, &["start_span"], 0);
    assert_eq!(sites.len(), 1);
    match &sites[0].0 {
        CallName::Literal(s) => assert_eq!(s, "wmg.attach"),
        other => panic!("expected literal, got {other:?}"),
    }
}

#[test]
fn marks_format_macro_as_dynamic() {
    let source = r#"
        fn attach(kind: &str) {
            start_span(&format!("wmg.{}", kind), &[]);
        }
    "#;
    let sites = rust_extract(source, &["start_span"], 0);
    assert_eq!(sites.len(), 1);
    match &sites[0].0 {
        CallName::Dynamic { reason } => {
            assert!(
                reason.contains("format"),
                "reason should mention format macro, got {reason}"
            );
        }
        other => panic!("expected dynamic site, got {other:?}"),
    }
    assert_eq!(sites[0].2, "attach");
}

#[test]
fn extracts_literal_from_impl_method() {
    let source = r#"
        impl Service {
            fn handle(&self) {
                start_span("tel.ipc.install_rule", &[]);
            }
        }
    "#;
    let sites = rust_extract(source, &["start_span"], 0);
    let literals: Vec<_> = sites
        .iter()
        .filter_map(|(n, _, fn_name)| match n {
            CallName::Literal(s) => Some((s.as_str(), fn_name.as_str())),
            CallName::Dynamic { .. } => None,
        })
        .collect();
    assert_eq!(literals, vec![("tel.ipc.install_rule", "handle")]);
}

#[test]
fn marks_identifier_argument_as_dynamic() {
    let source = r#"
        const SPAN: &str = "wmg.osu.admin";
        fn admin(name: &str) {
            start_span(name, &[]);
            start_span(SPAN, &[]);
        }
    "#;
    let sites = rust_extract(source, &["start_span"], 0);
    assert_eq!(sites.len(), 2);
    for (name, _, _) in &sites {
        match name {
            CallName::Dynamic { reason } => {
                assert!(
                    reason.contains("non_literal") || reason.contains("identifier"),
                    "unexpected reason {reason}"
                );
            }
            other => panic!("const/ident args must be dynamic, got {other:?}"),
        }
    }
}

#[test]
fn extracts_metric_name_at_configured_arg_index() {
    let source = r#"
        fn record() {
            add_counter("wmg_attach_total", 1);
        }
    "#;
    let sites = rust_extract(source, &["add_counter"], 0);
    match &sites[0].0 {
        CallName::Literal(s) => assert_eq!(s, "wmg_attach_total"),
        other => panic!("expected literal metric name, got {other:?}"),
    }
}
