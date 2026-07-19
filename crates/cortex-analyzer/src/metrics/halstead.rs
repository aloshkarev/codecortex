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
    let bytes = source.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        let c = bytes[i] as char;

        // Skip whitespace
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        // Skip line comments
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Skip block comments
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = i.saturating_add(2);
            continue;
        }

        // String / char literals → single operand
        if c == '"' || c == '\'' {
            let quote = c;
            let start = i;
            i += 1;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch == '\\' {
                    i = i.saturating_add(2);
                    continue;
                }
                if ch == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            operands.push(source[start..i.min(source.len())].to_string());
            continue;
        }

        // Multi-char operators
        if let Some((op, len)) = match_multi_op(&source[i..]) {
            operators.push(op.to_string());
            i += len;
            continue;
        }

        // Single-char operators / punctuation
        if is_single_op(c) {
            operators.push(c.to_string());
            i += 1;
            continue;
        }

        // Identifiers / numbers → operands
        if c.is_ascii_alphanumeric() || c == '_' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    i += 1;
                } else {
                    break;
                }
            }
            let tok = &source[start..i];
            if is_keyword_operator(tok) {
                operators.push(tok.to_string());
            } else {
                operands.push(tok.to_string());
            }
            continue;
        }

        i += 1;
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
}
