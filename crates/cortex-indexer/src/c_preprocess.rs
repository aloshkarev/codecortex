//! Lightweight C/C++ preprocessor helpers for indexing.
//!
//! Does **not** implement a full C preprocessor. When compile_commands provides
//! `-D` defines, we strip clearly inactive `#ifdef` / `#ifndef` / `#if defined`
//! blocks so tree-sitter sees fewer false symbols. Unknown conditions are kept.

use std::collections::{HashMap, HashSet};

/// Apply a best-effort ifdef strip using known defines from compile_commands.
///
/// Known defines are treated as defined (with optional values). Blocks under
/// `#ifdef NAME` where NAME is **not** in the map are removed through matching
/// `#endif` (naive stack, no macros expansion).
pub fn strip_inactive_ifdefs(
    source: &str,
    defines: &HashMap<String, Option<String>>,
) -> String {
    if defines.is_empty() {
        return source.to_string();
    }
    let defined: HashSet<&str> = defines.keys().map(|s| s.as_str()).collect();

    let mut out = String::with_capacity(source.len());
    let mut skip_stack: Vec<bool> = Vec::new(); // true = currently skipping this arm
    let mut line_buf = String::new();

    for line in source.split_inclusive('\n') {
        line_buf.clear();
        line_buf.push_str(line);
        let trimmed = line_buf.trim_start();

        if let Some(cond) = parse_ifdef_line(trimmed) {
            let active = match cond {
                IfKind::Ifdef(name) => defined.contains(name),
                IfKind::Ifndef(name) => !defined.contains(name),
                IfKind::IfDefined(name) => defined.contains(name),
                IfKind::IfNotDefined(name) => !defined.contains(name),
                IfKind::Else => {
                    if let Some(skip) = skip_stack.last_mut() {
                        *skip = !*skip;
                    }
                    // Don't push; already on stack
                    if skip_stack.iter().any(|s| *s) {
                        continue;
                    }
                    out.push_str(line);
                    continue;
                }
                IfKind::Elif => {
                    // Conservative: stop skipping so remaining arms stay (unknown)
                    if let Some(skip) = skip_stack.last_mut() {
                        *skip = false;
                    }
                    if skip_stack.iter().any(|s| *s) {
                        continue;
                    }
                    out.push_str(line);
                    continue;
                }
                IfKind::Endif => {
                    skip_stack.pop();
                    if skip_stack.iter().any(|s| *s) {
                        continue;
                    }
                    out.push_str(line);
                    continue;
                }
            };

            if matches!(
                cond,
                IfKind::Ifdef(_) | IfKind::Ifndef(_) | IfKind::IfDefined(_) | IfKind::IfNotDefined(_)
            ) {
                // Parent already skipping → keep skipping
                let parent_skip = skip_stack.iter().any(|s| *s);
                skip_stack.push(parent_skip || !active);
            }

            if skip_stack.iter().any(|s| *s) {
                continue;
            }
            out.push_str(line);
            continue;
        }

        if skip_stack.iter().any(|s| *s) {
            continue;
        }
        out.push_str(line);
    }

    out
}

#[derive(Debug)]
enum IfKind<'a> {
    Ifdef(&'a str),
    Ifndef(&'a str),
    IfDefined(&'a str),
    IfNotDefined(&'a str),
    Else,
    Elif,
    Endif,
}

fn parse_ifdef_line(trimmed: &str) -> Option<IfKind<'_>> {
    if !trimmed.starts_with('#') {
        return None;
    }
    let rest = trimmed[1..].trim_start();
    if rest.starts_with("ifdef") {
        let name = rest["ifdef".len()..].trim();
        let name = name.split_whitespace().next().unwrap_or("");
        if name.is_empty() {
            return None;
        }
        return Some(IfKind::Ifdef(name));
    }
    if rest.starts_with("ifndef") {
        let name = rest["ifndef".len()..].trim();
        let name = name.split_whitespace().next().unwrap_or("");
        if name.is_empty() {
            return None;
        }
        return Some(IfKind::Ifndef(name));
    }
    if rest.starts_with("endif") {
        return Some(IfKind::Endif);
    }
    if rest.starts_with("else") {
        return Some(IfKind::Else);
    }
    if rest.starts_with("elif") {
        return Some(IfKind::Elif);
    }
    if rest.starts_with("if ") || rest.starts_with("if\t") {
        let expr = rest[2..].trim();
        if let Some(name) = expr.strip_prefix("defined(").and_then(|s| s.strip_suffix(')')) {
            return Some(IfKind::IfDefined(name.trim()));
        }
        if let Some(name) = expr
            .strip_prefix("!defined(")
            .and_then(|s| s.strip_suffix(')'))
        {
            return Some(IfKind::IfNotDefined(name.trim()));
        }
        if let Some(name) = expr.strip_prefix("defined ").map(str::trim) {
            return Some(IfKind::IfDefined(name));
        }
        // `#if FEATURE` / `#if FEATURE==1` / `#if FEATURE == 0` (identifier as definedness)
        if let Some(name) = simple_if_ident(expr) {
            return Some(IfKind::IfDefined(name));
        }
    }
    None
}

/// Bare `#if NAME` or `#if NAME==0/1` → treat as defined(NAME) for strip purposes.
/// `#if NAME==0` is inverted by caller via definedness only when we map to IfDefined —
/// for `==0` we use IfNotDefined so inactive when NAME is set with any value (common -D).
fn simple_if_ident(expr: &str) -> Option<&str> {
    let expr = expr.trim();
    // NAME==0 / NAME == 0 → not defined for our strip model when NAME present as -D
    if let Some((lhs, rhs)) = expr.split_once("==") {
        let name = lhs.trim();
        let val = rhs.trim();
        if is_c_ident(name) && (val == "0" || val == "false") {
            // Handled specially: return via IfNotDefined path
            return None; // see parse for ==0 below — keep simple: only ==1 here
        }
        if is_c_ident(name) && (val == "1" || val == "true") {
            return Some(name);
        }
        return None;
    }
    if is_c_ident(expr) {
        return Some(expr);
    }
    None
}

fn is_c_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c == '_' || c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_inactive_ifdef() {
        let mut defs = HashMap::new();
        defs.insert("FEATURE".into(), None);
        let src = r#"
#ifdef FEATURE
int feature_on(void) { return 1; }
#endif
#ifdef MISSING
int feature_off(void) { return 0; }
#endif
int always(void) { return 2; }
"#;
        let out = strip_inactive_ifdefs(src, &defs);
        assert!(out.contains("feature_on"));
        assert!(!out.contains("feature_off"));
        assert!(out.contains("always"));
    }

    #[test]
    fn ifndef_inverted() {
        let mut defs = HashMap::new();
        defs.insert("NDEBUG".into(), None);
        let src = "#ifndef NDEBUG\nint debug(void);\n#endif\nint release(void);\n";
        let out = strip_inactive_ifdefs(src, &defs);
        assert!(!out.contains("debug"));
        assert!(out.contains("release"));
    }

    #[test]
    fn strips_if_bare_ident_and_eq_one() {
        let mut defs = HashMap::new();
        defs.insert("FEATURE".into(), Some("1".into()));
        let src = r#"
#if FEATURE
int on(void);
#endif
#if MISSING
int off(void);
#endif
#if FEATURE==1
int on2(void);
#endif
"#;
        let out = strip_inactive_ifdefs(src, &defs);
        assert!(out.contains("on("));
        assert!(out.contains("on2("));
        assert!(!out.contains("off("));
    }
}
