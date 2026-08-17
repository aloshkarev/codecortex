//! Structural gate for destructive live tests. Kept out of `live_test.rs` so
//! `include_str!("live_test.rs")` cannot satisfy the watchdog with its own
//! needle literals.

/// Names of `#[tokio::test]` functions that wipe the graph (`fresh_client()` or
/// `live_session(true)`) but have no `#[ignore]` in the attributes immediately
/// above the function.
pub fn tests_calling_fresh_client_without_ignore(src: &str) -> Vec<String> {
    let lines: Vec<&str> = src.lines().collect();
    let mut missing = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(name) = parse_fn_name(line) else {
            continue;
        };
        let attrs = preceding_attributes(&lines, i);
        if !attrs
            .iter()
            .any(|attr| attr.trim_start().starts_with("#[tokio::test]"))
        {
            continue;
        }
        let body = function_body_until_next_test(&lines, i);
        let calls_wipe = body.iter().any(|body_line| {
            body_line.contains("fresh_client()") || body_line.contains("live_session(true)")
        });
        let ignored = attrs.iter().any(|attr| is_ignore_attr(attr));
        if calls_wipe && !ignored {
            missing.push(name);
        }
    }
    missing
}

fn parse_fn_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let rest = trimmed
        .strip_prefix("async fn ")
        .or_else(|| trimmed.strip_prefix("fn "))?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

fn is_ignore_attr(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("#[ignore") || trimmed.starts_with("#[ ignore")
}

fn preceding_attributes<'a>(lines: &'a [&'a str], fn_line: usize) -> Vec<&'a str> {
    let mut attrs = Vec::new();
    let mut j = fn_line;
    while j > 0 {
        j -= 1;
        let trimmed = lines[j].trim();
        if trimmed.is_empty()
            || trimmed.starts_with("//")
            || trimmed.starts_with("///")
            || trimmed.starts_with("#[")
        {
            attrs.push(lines[j]);
            continue;
        }
        break;
    }
    attrs.reverse();
    attrs
}

fn function_body_until_next_test<'a>(lines: &'a [&'a str], fn_line: usize) -> Vec<&'a str> {
    let mut body = Vec::new();
    for line in lines.iter().skip(fn_line + 1) {
        let trimmed = line.trim();
        if trimmed.starts_with("#[tokio::test]") || trimmed.starts_with("#[test]") {
            break;
        }
        body.push(*line);
    }
    body
}

#[test]
fn wiping_live_tests_guard_detects_missing_ignore() {
    let src = "\
#[tokio::test]\n\
async fn wiped() {\n\
    let session = fresh_client().await;\n\
}\n";
    assert_eq!(
        tests_calling_fresh_client_without_ignore(src),
        vec!["wiped".to_string()]
    );
}

#[test]
fn wiping_live_tests_guard_accepts_ignore_before_fn() {
    let src = "\
#[tokio::test]\n\
#[ignore = \"x\"]\n\
async fn wiped() {\n\
    let session = fresh_client().await;\n\
}\n";
    assert!(tests_calling_fresh_client_without_ignore(src).is_empty());
}

#[test]
fn wiping_live_tests_guard_ignores_non_wipe_tests() {
    let src = "\
#[tokio::test]\n\
async fn ping() {\n\
    let session = connect().await;\n\
}\n";
    assert!(tests_calling_fresh_client_without_ignore(src).is_empty());
}

#[test]
fn wiping_live_tests_guard_detects_live_session_true() {
    let src = "\
#[tokio::test]\n\
async fn wiped() {\n\
    let session = live_session(true).await;\n\
}\n";
    assert_eq!(
        tests_calling_fresh_client_without_ignore(src),
        vec!["wiped".to_string()]
    );
}

#[test]
fn wiping_live_tests_guard_ignores_live_session_false() {
    let src = "\
#[tokio::test]\n\
async fn ping() {\n\
    let session = live_session(false).await;\n\
}\n";
    assert!(tests_calling_fresh_client_without_ignore(src).is_empty());
}

#[test]
fn live_test_rs_wiping_tests_are_ignored() {
    let src = include_str!("live_test.rs");
    let unguarded = tests_calling_fresh_client_without_ignore(src);
    assert!(
        unguarded.is_empty(),
        "every test that wipes FalkorDB must have #[ignore] on that test, missing: {unguarded:?}"
    );
    let old_safety_claim = ["without polluting", "production data"].join(" ");
    assert!(
        !src.contains(&old_safety_claim),
        "header must not claim wipe tests are harmless on a shared instance"
    );
}
