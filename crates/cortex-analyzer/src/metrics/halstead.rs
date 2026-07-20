//! Halstead software science metrics (language-agnostic tokenizer).

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Halstead metrics for a source fragment.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HalsteadMetrics {
    /// Distinct operators (η1)
    pub n1: usize,
    /// Distinct operands (η2)
    pub n2: usize,
    /// Total operators (N1)
    pub capital_n1: usize,
    /// Total operands (N2)
    pub capital_n2: usize,
    /// Vocabulary η = η1 + η2
    pub vocabulary: usize,
    /// Length N = N1 + N2
    pub length: usize,
    /// Volume V = N * log2(η) (0 when η < 2)
    pub volume: f64,
}

/// Compute Halstead metrics from source text.
pub fn compute_halstead(source: &str) -> HalsteadMetrics {
    let (operators, operands) = tokenize(source);
    let n1 = operators.iter().cloned().collect::<HashSet<_>>().len();
    let n2 = operands.iter().cloned().collect::<HashSet<_>>().len();
    let capital_n1 = operators.len();
    let capital_n2 = operands.len();
    let vocabulary = n1 + n2;
    let length = capital_n1 + capital_n2;
    let volume = if vocabulary >= 2 && length > 0 {
        length as f64 * (vocabulary as f64).log2()
    } else {
        0.0
    };
    HalsteadMetrics {
        n1,
        n2,
        capital_n1,
        capital_n2,
        vocabulary,
        length,
        volume,
    }
}

fn tokenize(source: &str) -> (Vec<String>, Vec<String>) {
    let mut operators = Vec::new();
    let mut operands = Vec::new();
    // Walk by char boundaries so UTF-8 source (box drawing, comments, etc.) never panics.
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let mut idx = 0usize;

    while idx < chars.len() {
        let (byte_i, c) = chars[idx];

        // Skip whitespace
        if c.is_whitespace() {
            idx += 1;
            continue;
        }

        // Skip line comments
        if c == '/' && chars.get(idx + 1).is_some_and(|(_, n)| *n == '/') {
            idx += 2;
            while idx < chars.len() && chars[idx].1 != '\n' {
                idx += 1;
            }
            continue;
        }
        // Skip block comments
        if c == '/' && chars.get(idx + 1).is_some_and(|(_, n)| *n == '*') {
            idx += 2;
            while idx + 1 < chars.len()
                && !(chars[idx].1 == '*' && chars[idx + 1].1 == '/')
            {
                idx += 1;
            }
            idx = idx.saturating_add(2).min(chars.len());
            continue;
        }

        // String / char literals → single operand
        if c == '"' || c == '\'' {
            let quote = c;
            let start = byte_i;
            idx += 1;
            while idx < chars.len() {
                let ch = chars[idx].1;
                if ch == '\\' {
                    idx = idx.saturating_add(2).min(chars.len());
                    continue;
                }
                if ch == quote {
                    idx += 1;
                    break;
                }
                idx += 1;
            }
            let end = chars
                .get(idx)
                .map(|(b, _)| *b)
                .unwrap_or(source.len());
            operands.push(source[start..end].to_string());
            continue;
        }

        // Multi-char operators (ASCII only; safe on char boundary)
        if let Some((op, len)) = match_multi_op(&source[byte_i..]) {
            operators.push(op.to_string());
            // Advance by `len` bytes worth of chars (ops are pure ASCII).
            let target = byte_i + len;
            while idx < chars.len() && chars[idx].0 < target {
                idx += 1;
            }
            continue;
        }

        // Single-char operators / punctuation
        if is_single_op(c) {
            operators.push(c.to_string());
            idx += 1;
            continue;
        }

        // Identifiers / numbers → operands
        if c.is_ascii_alphanumeric() || c == '_' {
            let start = byte_i;
            idx += 1;
            while idx < chars.len() {
                let ch = chars[idx].1;
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    idx += 1;
                } else {
                    break;
                }
            }
            let end = chars
                .get(idx)
                .map(|(b, _)| *b)
                .unwrap_or(source.len());
            let tok = &source[start..end];
            if is_keyword_operator(tok) {
                operators.push(tok.to_string());
            } else {
                operands.push(tok.to_string());
            }
            continue;
        }

        // Non-ASCII / unknown: skip whole char (never mid-codepoint).
        idx += 1;
    }

    (operators, operands)
}

fn match_multi_op(s: &str) -> Option<(&str, usize)> {
    const OPS: &[&str] = &[
        "<<=", ">>=", "===", "!==", "...", "=>", "->", "::", "==", "!=", "<=", ">=", "&&", "||",
        "<<", ">>", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "++", "--",
    ];
    for op in OPS {
        if s.starts_with(op) {
            return Some((*op, op.len()));
        }
    }
    None
}

fn is_single_op(c: char) -> bool {
    matches!(
        c,
        '+' | '-'
            | '*'
            | '/'
            | '%'
            | '='
            | '<'
            | '>'
            | '!'
            | '&'
            | '|'
            | '^'
            | '~'
            | '?'
            | ':'
            | ';'
            | ','
            | '.'
            | '('
            | ')'
            | '{'
            | '}'
            | '['
            | ']'
            | '@'
            | '#'
    )
}

fn is_keyword_operator(tok: &str) -> bool {
    matches!(
        tok,
        "if" | "else"
            | "for"
            | "while"
            | "loop"
            | "match"
            | "return"
            | "break"
            | "continue"
            | "fn"
            | "let"
            | "mut"
            | "pub"
            | "async"
            | "await"
            | "class"
            | "def"
            | "func"
            | "function"
            | "var"
            | "const"
            | "import"
            | "from"
            | "try"
            | "catch"
            | "throw"
            | "new"
            | "this"
            | "self"
            | "in"
            | "as"
            | "and"
            | "or"
            | "not"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_source_zero_volume() {
        let m = compute_halstead("");
        assert_eq!(m.volume, 0.0);
        assert_eq!(m.vocabulary, 0);
    }

    #[test]
    fn simple_assignment_has_volume() {
        let m = compute_halstead("x = y + 1;");
        assert!(m.vocabulary >= 2);
        assert!(m.volume > 0.0);
        assert!(m.length >= 4);
    }

    #[test]
    fn comments_ignored() {
        let with_comment = compute_halstead("x = 1; // hello world foo bar");
        let without = compute_halstead("x = 1;");
        assert_eq!(with_comment.volume, without.volume);
    }

    #[test]
    fn utf8_box_drawing_does_not_panic() {
        // Live monorepo sources contain multi-byte glyphs (tables, docs, comments).
        let src = "fn main() {\n    let s = \"═══\";\n    // ───\n    x = 1;\n}\n";
        let m = compute_halstead(src);
        assert!(m.length > 0);
        assert!(m.volume.is_finite());
    }
}
