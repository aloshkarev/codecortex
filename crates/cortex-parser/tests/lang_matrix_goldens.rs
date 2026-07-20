//! Golden multi-language extract checks for C/C++, Rust, Go, Python.
//! Runs without FalkorDB — pure parser surface.

use cortex_core::{EdgeKind, EntityKind};
use cortex_parser::{Parser, ParserRegistry};
use std::path::Path;

fn parse(path: &str, source: &str) -> cortex_parser::ParseResult {
    let reg = ParserRegistry::new();
    let p = reg
        .parser_for_path_with_source(Path::new(path), Some(source))
        .expect("parser");
    p.parse(source, Path::new(path)).expect("parse")
}

#[test]
fn golden_c_struct_fields_and_includes() {
    let src = r#"
#include <stdio.h>
typedef struct Point { int x; int y; } Point;
int *make_point(void) { return 0; }
"#;
    let r = parse("point.c", src);
    assert!(r.nodes.iter().any(|n| n.name == "make_point"));
    assert!(r.nodes.iter().any(|n| n.kind == EntityKind::Field && n.name == "x"));
    assert!(r.edges.iter().any(|e| e.kind == EdgeKind::HasField));
    assert!(!r.imports.is_empty() || r.edges.iter().any(|e| e.kind == EdgeKind::Imports));
}

#[test]
fn golden_cpp_class_method_member_of() {
    let src = r#"
class Base {};
class Derived : public Base {
public:
  void run() {}
};
"#;
    let r = parse("d.cpp", src);
    assert!(r.nodes.iter().any(|n| n.name == "Derived" && n.kind == EntityKind::Class));
    assert!(r.nodes.iter().any(|n| n.name == "run" && n.kind == EntityKind::Method));
    assert!(r.edges.iter().any(|e| e.kind == EdgeKind::MemberOf));
    assert!(r.edges.iter().any(|e| e.kind == EdgeKind::Inherits));
}

#[test]
fn golden_rust_mod_and_impl_method() {
    let src = r#"
mod inner {}
struct S;
impl S {
    fn method(&self) {}
}
fn free() {}
"#;
    let r = parse("s.rs", src);
    assert!(r.nodes.iter().any(|n| n.name == "inner" && n.kind == EntityKind::Module));
    assert!(r.nodes.iter().any(|n| n.name == "method" && n.kind == EntityKind::Method));
    assert!(r.nodes.iter().any(|n| n.name == "free" && n.kind == EntityKind::Function));
    assert!(r.edges.iter().any(|e| e.kind == EdgeKind::MemberOf));
}

#[test]
fn golden_go_package_method_const() {
    let src = r#"
package demo
type T struct { N int }
func (t T) M() (int, error) { return t.N, nil }
const Max = 3
"#;
    let r = parse("t.go", src);
    assert!(r.nodes.iter().any(|n| n.name == "demo" && n.kind == EntityKind::Module));
    assert!(r.nodes.iter().any(|n| n.name == "M" && n.kind == EntityKind::Method));
    assert!(r.nodes.iter().any(|n| n.name == "Max" && n.kind == EntityKind::Constant));
}

#[test]
fn golden_python_typed_method_and_decorator() {
    let src = r#"
from . import util

class C(Generic[T]):
    @property
    def name(self) -> str:
        return "x"

def free(x: int, y: str = "a") -> None:
    pass
"#;
    let r = parse("c.py", src);
    assert!(r.nodes.iter().any(|n| n.name == "name" && n.kind == EntityKind::Method));
    assert!(r.nodes.iter().any(|n| n.kind == EntityKind::Parameter && n.name == "x"));
    assert!(r.edges.iter().any(|e| e.kind == EdgeKind::Annotates || e.kind == EdgeKind::MemberOf));
}

#[test]
fn golden_rust_use_list_and_enum_variants() {
    let src = r#"
use std::{io, fs};
enum Color { Red, Blue }
"#;
    let r = parse("u.rs", src);
    assert!(
        r.imports.iter().any(|i| i.contains("io") || i.contains("fs") || i.contains("std")),
        "use list should yield imports: {:?}",
        r.imports
    );
    assert!(
        r.nodes
            .iter()
            .any(|n| n.kind == EntityKind::EnumVariant && (n.name == "Red" || n.name == "Blue")),
        "enum variants expected"
    );
}

#[test]
fn golden_cpp_has_field() {
    let src = r#"
class Box {
public:
  int width;
  int height;
  void grow() {}
};
"#;
    let r = parse("box.cpp", src);
    assert!(r.nodes.iter().any(|n| n.kind == EntityKind::Field && n.name == "width"));
    assert!(r.edges.iter().any(|e| e.kind == EdgeKind::HasField));
    assert!(r.nodes.iter().any(|n| n.name == "grow" && n.kind == EntityKind::Method));
}
