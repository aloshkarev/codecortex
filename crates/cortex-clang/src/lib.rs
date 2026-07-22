//! libclang-backed C/C++ frontend for CodeCortex.
//!
//! When the `clang-cpp` feature is enabled and system libclang is available,
//! [`parse_cpp_file`] produces a [`cortex_parser::ParseResult`] with accurate
//! MemberOf, Inherits, Overrides, and ControlFlow edges (C++17 track).
//!
//! Without libclang / feature, [`probe_libclang`] returns false and callers
//! should fall back to tree-sitter.

#![cfg_attr(not(feature = "clang-cpp"), allow(dead_code, unused_imports))]

mod ids;

use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind, Language, Result};
use cortex_parser::ParseResult;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use ids::{entity_id, file_id};

/// Whether libclang can be loaded for the clang-cpp feature.
///
/// libclang allows only one `Clang` instance process-wide; probe takes the same
/// lock as parse so concurrent tests/indexes do not race.
pub fn probe_libclang() -> bool {
    #[cfg(feature = "clang-cpp")]
    {
        let _guard = emit::clang_lock();
        clang::Clang::new().is_ok()
    }
    #[cfg(not(feature = "clang-cpp"))]
    {
        false
    }
}

/// Options for a single translation-unit parse.
#[derive(Debug, Clone)]
pub struct ClangParseOptions {
    /// Working directory for relative includes (from compile_commands).
    pub directory: PathBuf,
    /// Compiler args without the compiler binary (`-I`, `-D`, `-std=c++17`, …).
    pub args: Vec<String>,
    /// Force C++ language mode (default true for `.cpp`/`.cc`/`.hpp`).
    pub is_cpp: bool,
}

impl Default for ClangParseOptions {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("."),
            args: vec!["-std=c++17".into()],
            is_cpp: true,
        }
    }
}

/// Parse a C/C++ source file with libclang into a CodeCortex [`ParseResult`].
///
/// Returns an error if the `clang-cpp` feature is off or libclang cannot load.
/// Callers should fall back to tree-sitter on error when using hybrid indexing.
pub fn parse_cpp_file(path: &Path, opts: &ClangParseOptions) -> Result<ParseResult> {
    #[cfg(feature = "clang-cpp")]
    {
        emit::parse_with_clang(path, opts)
    }
    #[cfg(not(feature = "clang-cpp"))]
    {
        let _ = (path, opts);
        Err(cortex_core::CortexError::UnsupportedLanguage(
            "cortex-clang built without clang-cpp feature".into(),
        ))
    }
}

/// Strip a compile_commands command line into clang parse args.
///
/// Drops the compiler binary, `-c`, `-o <out>`, and dependency-file flags that
/// confuse parse-only TUs. Ensures `-std=c++17` when no `-std=` is present and `is_cpp`.
pub fn clang_args_from_compile_argv(argv: &[String], is_cpp: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut iter = argv.iter().peekable();
    // Skip compiler binary (first arg)
    if iter.peek().is_some() {
        let _ = iter.next();
    }
    let mut has_std = false;
    while let Some(arg) = iter.next() {
        if arg == "-c" {
            continue;
        }
        if arg == "-o" || arg == "-MF" || arg == "-MT" || arg == "-MQ" {
            let _ = iter.next();
            continue;
        }
        if arg.starts_with("-o") && arg.len() > 2 {
            continue;
        }
        if arg.starts_with("-M") {
            // -MD, -MMD, -MP, -dependency-file, etc.
            continue;
        }
        if arg.starts_with("-std=") {
            has_std = true;
        }
        out.push(arg.clone());
    }
    if is_cpp && !has_std {
        out.push("-std=c++17".into());
    }
    if !out.iter().any(|a| a == "-x" || a.starts_with("-x")) {
        // Prefer language from caller; .h is ambiguous without -x.
        out.insert(0, if is_cpp { "c++" } else { "c" }.into());
        out.insert(0, "-x".into());
    }
    out
}

#[cfg(feature = "clang-cpp")]
mod emit {
    use super::*;
    use clang::{Clang, Entity, EntityKind as CxKind, Index, TypeKind};
    use std::sync::{Mutex, MutexGuard};

    /// libclang permits a single `Clang` value at a time in-process.
    static CLANG_MUTEX: Mutex<()> = Mutex::new(());

    pub(super) fn clang_lock() -> MutexGuard<'static, ()> {
        CLANG_MUTEX
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn parse_with_clang(path: &Path, opts: &ClangParseOptions) -> Result<ParseResult> {
        let _guard = clang_lock();
        let clang = Clang::new().map_err(|e| {
            cortex_core::CortexError::Runtime(format!("libclang load failed: {e:?}"))
        })?;
        let index = Index::new(&clang, false, false);
        let mut args = opts.args.clone();
        // Relative includes resolve from compile directory
        if opts.directory.exists() {
            args.insert(0, opts.directory.display().to_string());
            args.insert(0, "-working-directory".into());
        }
        let tu = index
            .parser(path)
            .arguments(&args)
            .detailed_preprocessing_record(true)
            .parse()
            .map_err(|e| {
                cortex_core::CortexError::Parse {
                    path: path.display().to_string(),
                    message: format!("{e:?}"),
                }
            })?;

        let mut result = ParseResult::default();
        let mut ctx = EmitCtx {
            path: path.to_path_buf(),
            file_id: file_id(path),
            lang: if opts.is_cpp {
                Language::Cpp
            } else {
                Language::C
            },
            // class/struct name -> entity id
            types: HashMap::new(),
            // method key (parent, name, line) -> id for override linking
            methods: HashMap::new(),
            // USR -> entity id
            by_usr: HashMap::new(),
            local_fns: HashMap::new(),
            local_fn_ambiguous: std::collections::HashSet::new(),
            diag_count: 0,
        };

        // File node
        result.nodes.push(CodeNode {
            id: ctx.file_id.clone(),
            kind: EntityKind::File,
            name: path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string(),
            path: Some(path.display().to_string()),
            line_number: Some(1),
            lang: Some(ctx.lang),
            source: None,
            docstring: None,
            properties: HashMap::from([
                ("parse_backend".into(), "clang".into()),
                (
                    "clang_diag_count".into(),
                    tu.get_diagnostics().len().to_string(),
                ),
            ]),
        });
        ctx.diag_count = tu.get_diagnostics().len();

        if let Some(root) = tu.get_entity().get_children().into_iter().next() {
            // walk all top-level; actually get_entity is the TU, children are top-level decls
            let _ = root;
        }
        for child in tu.get_entity().get_children() {
            visit_entity(&mut ctx, &mut result, &child, None);
        }

        // Second pass: overrides (needs methods map populated)
        for child in tu.get_entity().get_children() {
            visit_overrides(&mut ctx, &mut result, &child);
        }

        // CFG for function/method definitions with bodies
        for child in tu.get_entity().get_children() {
            visit_cfg(&mut ctx, &mut result, &child);
        }

        result.has_error = ctx.diag_count > 0;
        result.error_node_count = ctx.diag_count as u32;
        Ok(result)
    }

    struct EmitCtx {
        path: PathBuf,
        file_id: String,
        lang: Language,
        types: HashMap<String, String>,
        methods: HashMap<String, String>,
        by_usr: HashMap<String, String>,
        /// Function/Method bare name → id when unique in this TU (same-file CALL resolve).
        local_fns: HashMap<String, String>,
        /// Names that appear more than once (overloads / proto+def) → not unique.
        local_fn_ambiguous: std::collections::HashSet<String>,
        diag_count: usize,
    }

    fn register_local_fn(ctx: &mut EmitCtx, name: &str, id: &str, is_definition: bool) {
        if ctx.local_fn_ambiguous.contains(name) {
            return;
        }
        match ctx.local_fns.get(name) {
            None => {
                ctx.local_fns.insert(name.to_string(), id.to_string());
            }
            Some(existing) if existing == id => {}
            Some(_) if is_definition => {
                // Prefer definition id over earlier prototype for same-file CALLS.
                ctx.local_fns.insert(name.to_string(), id.to_string());
            }
            Some(_) => {
                // Keep existing (likely def); leave non-unique only for true overloads
                // with multiple definitions — rare in C free functions.
            }
        }
    }

    fn location_in_file(entity: &Entity<'_>, path: &Path) -> Option<u32> {
        let loc = entity.get_location()?;
        let (file, line, _) = loc.get_presumed_location();
        let file_path = PathBuf::from(&file);
        if file_path == *path
            || file_path.file_name() == path.file_name()
            || path.ends_with(&file_path)
            || file_path.ends_with(path)
        {
            return Some(line);
        }
        let fl = loc.get_file_location();
        if let Some(f) = fl.file {
            let fp = f.get_path();
            if fp == path || fp.file_name() == path.file_name() {
                return Some(fl.line);
            }
        }
        // Attribute even if path differs (headers pulled into TU)
        Some(line)
    }

    fn entity_path_display(entity: &Entity<'_>, fallback: &Path) -> String {
        entity
            .get_location()
            .map(|loc| {
                let (file, _, _) = loc.get_presumed_location();
                if file.is_empty() {
                    fallback.display().to_string()
                } else {
                    file
                }
            })
            .unwrap_or_else(|| fallback.display().to_string())
    }

    fn visit_entity(
        ctx: &mut EmitCtx,
        result: &mut ParseResult,
        entity: &Entity<'_>,
        parent_type: Option<&str>,
    ) {
        let kind = entity.get_kind();
        match kind {
            CxKind::Namespace => {
                if let Some(name) = entity.get_name() {
                    if !name.is_empty() {
                        let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                        let path_s = entity_path_display(entity, &ctx.path);
                        let id = entity_id(&EntityKind::Module, Path::new(&path_s), &name, line);
                        push_node(
                            result,
                            &ctx.file_id,
                            CodeNode {
                                id,
                                kind: EntityKind::Module,
                                name,
                                path: Some(path_s),
                                line_number: Some(line),
                                lang: Some(ctx.lang),
                                source: None,
                                docstring: None,
                                properties: HashMap::from([(
                                    "parse_backend".into(),
                                    "clang".into(),
                                )]),
                            },
                        );
                    }
                }
                for c in entity.get_children() {
                    visit_entity(ctx, result, &c, parent_type);
                }
            }
            CxKind::ClassDecl | CxKind::StructDecl => {
                let Some(name) = entity.get_name() else {
                    for c in entity.get_children() {
                        visit_entity(ctx, result, &c, parent_type);
                    }
                    return;
                };
                if name.is_empty() {
                    for c in entity.get_children() {
                        visit_entity(ctx, result, &c, parent_type);
                    }
                    return;
                }
                let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                let path_s = entity_path_display(entity, &ctx.path);
                let ek = if kind == CxKind::StructDecl {
                    EntityKind::Struct
                } else {
                    EntityKind::Class
                };
                let id = entity_id(&ek, Path::new(&path_s), &name, line);
                if let Some(usr) = entity.get_usr() {
                    ctx.by_usr.insert(usr.0.clone(), id.clone());
                }
                ctx.types.insert(name.clone(), id.clone());
                let mut props = HashMap::from([("parse_backend".into(), "clang".into())]);
                if let Some(usr) = entity.get_usr() {
                    props.insert("clang_usr".into(), usr.0.clone());
                }
                push_node(
                    result,
                    &ctx.file_id,
                    CodeNode {
                        id: id.clone(),
                        kind: ek,
                        name: name.clone(),
                        path: Some(path_s),
                        line_number: Some(line),
                        lang: Some(ctx.lang),
                        source: None,
                        docstring: None,
                        properties: props,
                    },
                );
                // Bases
                for base in entity.get_children() {
                    if base.get_kind() == CxKind::BaseSpecifier {
                        if let Some(tr) = base.get_type() {
                            if let Some(decl) = tr.get_declaration() {
                                if let Some(bname) = decl.get_name() {
                                    let to = ctx
                                        .types
                                        .get(&bname)
                                        .cloned()
                                        .unwrap_or_else(|| format!("call_target:{bname}"));
                                    push_edge(
                                        result,
                                        CodeEdge {
                                            from: id.clone(),
                                            to,
                                            kind: EdgeKind::Inherits,
                                            properties: HashMap::from([(
                                                "symbol_name".into(),
                                                bname,
                                            )]),
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
                for c in entity.get_children() {
                    visit_entity(ctx, result, &c, Some(&name));
                }
            }
            CxKind::Method
            | CxKind::Constructor
            | CxKind::Destructor
            | CxKind::ConversionFunction
            | CxKind::FunctionDecl => {
                // Skip included decls (headers dual-indexed separately). Out-of-line
                // bodies and free defs in the main TU remain is_in_main_file.
                if !entity.is_in_main_file() {
                    return;
                }
                emit_function_like(ctx, result, entity, parent_type);
            }
            CxKind::FieldDecl => {
                if let (Some(name), Some(parent)) = (entity.get_name(), parent_type) {
                    let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                    let path_s = entity_path_display(entity, &ctx.path);
                    let id = entity_id(&EntityKind::Field, Path::new(&path_s), &name, line);
                    push_node(
                        result,
                        &ctx.file_id,
                        CodeNode {
                            id: id.clone(),
                            kind: EntityKind::Field,
                            name: name.clone(),
                            path: Some(path_s),
                            line_number: Some(line),
                            lang: Some(ctx.lang),
                            source: None,
                            docstring: None,
                            properties: HashMap::from([("parse_backend".into(), "clang".into())]),
                        },
                    );
                    if let Some(tid) = ctx.types.get(parent) {
                        push_edge(
                            result,
                            CodeEdge {
                                from: tid.clone(),
                                to: id,
                                kind: EdgeKind::HasField,
                                properties: HashMap::new(),
                            },
                        );
                    }
                }
            }
            CxKind::EnumDecl => {
                if let Some(name) = entity.get_name() {
                    let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                    let path_s = entity_path_display(entity, &ctx.path);
                    let id = entity_id(&EntityKind::Enum, Path::new(&path_s), &name, line);
                    push_node(
                        result,
                        &ctx.file_id,
                        CodeNode {
                            id,
                            kind: EntityKind::Enum,
                            name,
                            path: Some(path_s),
                            line_number: Some(line),
                            lang: Some(ctx.lang),
                            source: None,
                            docstring: None,
                            properties: HashMap::from([("parse_backend".into(), "clang".into())]),
                        },
                    );
                }
                for c in entity.get_children() {
                    visit_entity(ctx, result, &c, parent_type);
                }
            }
            CxKind::MacroDefinition => {
                if let Some(name) = entity.get_name() {
                    // Skip compiler builtins / system macros
                    if name.starts_with("__") || name.starts_with("_GNU") {
                        return;
                    }
                    // Prefer macros from the main file only
                    if !entity.is_in_main_file() {
                        return;
                    }
                    let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                    let path_s = entity_path_display(entity, &ctx.path);
                    let id = entity_id(&EntityKind::Macro, Path::new(&path_s), &name, line);
                    push_node(
                        result,
                        &ctx.file_id,
                        CodeNode {
                            id,
                            kind: EntityKind::Macro,
                            name,
                            path: Some(path_s),
                            line_number: Some(line),
                            lang: Some(ctx.lang),
                            source: None,
                            docstring: None,
                            properties: HashMap::from([("parse_backend".into(), "clang".into())]),
                        },
                    );
                }
            }
            CxKind::InclusionDirective => {
                if let Some(name) = entity.get_name() {
                    let include = name.trim_matches(|c| c == '"' || c == '<' || c == '>').to_string();
                    result.imports.push(include.clone());
                    push_edge(
                        result,
                        CodeEdge {
                            from: ctx.file_id.clone(),
                            to: format!("module:{include}"),
                            kind: EdgeKind::Imports,
                            properties: HashMap::from([("module".into(), include)]),
                        },
                    );
                }
            }
            _ => {
                for c in entity.get_children() {
                    visit_entity(ctx, result, &c, parent_type);
                }
            }
        }
    }

    fn emit_function_like(
        ctx: &mut EmitCtx,
        result: &mut ParseResult,
        entity: &Entity<'_>,
        parent_type: Option<&str>,
    ) {
        let kind = entity.get_kind();
        let name = match kind {
            CxKind::Constructor => parent_type
                .map(|p| p.to_string())
                .or_else(|| entity.get_name())
                .unwrap_or_else(|| "ctor".into()),
            CxKind::Destructor => {
                let base = parent_type
                    .map(|s| s.to_string())
                    .or_else(|| entity.get_name())
                    .unwrap_or_else(|| "dtor".into());
                if base.starts_with('~') {
                    base
                } else {
                    format!("~{base}")
                }
            }
            _ => entity
                .get_name()
                .unwrap_or_else(|| "anonymous".into()),
        };
        if name.is_empty() {
            return;
        }
        let line = location_in_file(entity, &ctx.path).unwrap_or(1);
        let path_s = entity_path_display(entity, &ctx.path);
        let is_method = matches!(
            kind,
            CxKind::Method | CxKind::Constructor | CxKind::Destructor | CxKind::ConversionFunction
        ) || parent_type.is_some();
        let ek = if is_method {
            EntityKind::Method
        } else {
            EntityKind::Function
        };
        let id = entity_id(&ek, Path::new(&path_s), &name, line);
        if let Some(usr) = entity.get_usr() {
            ctx.by_usr.insert(usr.0.clone(), id.clone());
        }
        let parent = parent_type
            .map(|s| s.to_string())
            .or_else(|| {
                entity
                    .get_semantic_parent()
                    .and_then(|p| {
                        if matches!(p.get_kind(), CxKind::ClassDecl | CxKind::StructDecl) {
                            p.get_name()
                        } else {
                            None
                        }
                    })
            });
        if is_method {
            if let Some(ref p) = parent {
                ctx.methods
                    .insert(format!("{p}::{name}:{line}"), id.clone());
                ctx.methods
                    .insert(format!("{p}::{name}"), id.clone());
            }
        }
        let mut props = HashMap::new();
        props.insert("parse_backend".into(), "clang".into());
        if let Some(usr) = entity.get_usr() {
            props.insert("clang_usr".into(), usr.0.clone());
        }
        if let Some(ref p) = parent {
            props.insert("parent_type".into(), p.clone());
            let qn = format!("{p}::{name}");
            props.insert("qualified_name".into(), qn);
        }
        let has_body = entity.is_definition()
            && entity
                .get_children()
                .iter()
                .any(|c| c.get_kind() == CxKind::CompoundStmt);
        // is_definition for functions with a body or out-of-line definition cursor
        if entity.is_definition() && (has_body || is_method) {
            // libclang: is_definition true for both in-class and out-of-line defs
            if has_body || !entity.is_in_main_file() || kind != CxKind::Method {
                props.insert("is_definition".into(), "true".into());
            }
        }
        if !entity.is_definition() || (!has_body && is_method) {
            // Declaration without body → prototype (in-class decl)
            if !has_body {
                props.insert("is_prototype".into(), "true".into());
            }
        }
        if entity.is_virtual_method() {
            props.insert("is_virtual".into(), "true".into());
        }
        if entity.is_pure_virtual_method() {
            props.insert("is_pure_virtual".into(), "true".into());
        }
        // Internal linkage / static storage (C and C++ free functions, static methods).
        // Prefer Linkage::Internal (always available); storage class needs clang_3_6 feature.
        let is_static_storage = entity
            .get_linkage()
            .map(|l| matches!(l, clang::Linkage::Internal))
            .unwrap_or(false)
            || (is_method && entity.is_static_method());
        if is_static_storage {
            props.insert("is_static".into(), "true".into());
            props.insert("linkage".into(), "internal".into());
        }
        // Display type as signature
        if let Some(ty) = entity.get_type() {
            let sig = ty.get_display_name();
            if !sig.is_empty() {
                props.insert(
                    "signature".into(),
                    if sig.len() > 512 {
                        format!("{}…", &sig[..500])
                    } else {
                        sig
                    },
                );
            }
        }

        let is_def_prop = props.get("is_definition").map(String::as_str) == Some("true");
        push_node(
            result,
            &ctx.file_id,
            CodeNode {
                id: id.clone(),
                kind: ek,
                name: name.clone(),
                path: Some(path_s),
                line_number: Some(line),
                lang: Some(ctx.lang),
                source: None,
                docstring: None,
                properties: props,
            },
        );
        register_local_fn(ctx, &name, &id, is_def_prop || has_body);

        if let Some(ref p) = parent {
            if let Some(tid) = ctx.types.get(p) {
                push_edge(
                    result,
                    CodeEdge {
                        from: id.clone(),
                        to: tid.clone(),
                        kind: EdgeKind::MemberOf,
                        properties: HashMap::new(),
                    },
                );
            }
        }

        // Parameters
        for (i, child) in entity.get_children().into_iter().enumerate() {
            if child.get_kind() == CxKind::ParmDecl {
                let pname = child
                    .get_name()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("arg{i}"));
                let pline = location_in_file(&child, &ctx.path).unwrap_or(line);
                let ppath = entity_path_display(&child, &ctx.path);
                let pid = format!("{id}:param:{pname}:{pline}");
                push_node(
                    result,
                    &ctx.file_id,
                    CodeNode {
                        id: pid.clone(),
                        kind: EntityKind::Parameter,
                        name: pname,
                        path: Some(ppath),
                        line_number: Some(pline),
                        lang: Some(ctx.lang),
                        source: None,
                        docstring: None,
                        properties: HashMap::new(),
                    },
                );
                push_edge(
                    result,
                    CodeEdge {
                        from: id.clone(),
                        to: pid,
                        kind: EdgeKind::HasParameter,
                        properties: HashMap::new(),
                    },
                );
            }
        }

        // CALLS from function/method body (CallExpr walk).
        if has_body {
            for c in entity.get_children() {
                if c.get_kind() == CxKind::CompoundStmt {
                    visit_calls(ctx, result, &id, &c);
                }
            }
        }

        // Nested (unlikely for methods)
        for c in entity.get_children() {
            if matches!(
                c.get_kind(),
                CxKind::ClassDecl | CxKind::StructDecl | CxKind::Namespace
            ) {
                visit_entity(ctx, result, &c, parent_type);
            }
        }
    }

    /// Walk statement/expression tree for CallExpr; emit CALLS edges.
    fn visit_calls(
        ctx: &mut EmitCtx,
        result: &mut ParseResult,
        caller_id: &str,
        entity: &Entity<'_>,
    ) {
        if entity.get_kind() == CxKind::CallExpr {
            if let Some((callee_name, qualifier, to_id)) = resolve_call_callee(ctx, entity) {
                let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                let mut props = HashMap::new();
                props.insert("callee_name".into(), callee_name.clone());
                props.insert("line_number".into(), line.to_string());
                if let Some(q) = qualifier {
                    props.insert("callee_qualifier".into(), q);
                    props.insert("callee_kind".into(), "qualified".into());
                } else {
                    props.insert("callee_kind".into(), "free".into());
                }
                result.calls.push(callee_name);
                push_edge(
                    result,
                    CodeEdge {
                        from: caller_id.to_string(),
                        to: to_id,
                        kind: EdgeKind::Calls,
                        properties: props,
                    },
                );
            }
        }
        for c in entity.get_children() {
            visit_calls(ctx, result, caller_id, &c);
        }
    }

    /// Resolve CallExpr to (name, optional qualifier, target id or call_target:).
    fn resolve_call_callee(
        ctx: &EmitCtx,
        call: &Entity<'_>,
    ) -> Option<(String, Option<String>, String)> {
        // Prefer referenced definition (sema).
        if let Some(refd) = call.get_reference() {
            if let Some(name) = refd.get_name() {
                if !name.is_empty() && name != "operator" {
                    let qualifier = refd.get_semantic_parent().and_then(|p| {
                        if matches!(p.get_kind(), CxKind::ClassDecl | CxKind::StructDecl) {
                            p.get_name()
                        } else {
                            None
                        }
                    });
                    let to = if let Some(usr) = refd.get_usr() {
                        ctx.by_usr.get(&usr.0).cloned()
                    } else {
                        None
                    }
                    .or_else(|| {
                        // Prefer unique local same-file function
                        ctx.local_fns.get(&name).cloned()
                    })
                    .unwrap_or_else(|| {
                        if let Some(ref q) = qualifier {
                            format!("call_target:{q}::{name}")
                        } else {
                            format!("call_target:{name}")
                        }
                    });
                    return Some((name, qualifier, to));
                }
            }
        }
        // Fallback: first child DeclRefExpr / MemberRefExpr display name
        for child in call.get_children() {
            match child.get_kind() {
                CxKind::DeclRefExpr => {
                    if let Some(name) = child.get_name() {
                        if name.is_empty() {
                            continue;
                        }
                        let to = ctx
                            .local_fns
                            .get(&name)
                            .cloned()
                            .unwrap_or_else(|| format!("call_target:{name}"));
                        return Some((name, None, to));
                    }
                    if let Some(refd) = child.get_reference() {
                        if let Some(name) = refd.get_name() {
                            let to = ctx
                                .local_fns
                                .get(&name)
                                .cloned()
                                .unwrap_or_else(|| format!("call_target:{name}"));
                            return Some((name, None, to));
                        }
                    }
                }
                CxKind::MemberRefExpr => {
                    if let Some(name) = child.get_name() {
                        if name.is_empty() {
                            continue;
                        }
                        let to = format!("call_target:{name}");
                        return Some((name, None, to));
                    }
                }
                CxKind::UnexposedExpr | CxKind::ParenExpr | CxKind::UnaryOperator => {
                    // (*cb)() / ((fn_t)p)(…) — dig for DeclRef / MemberRef
                    for gc in child.get_children() {
                        if let Some(name) = gc.get_name().filter(|s| !s.is_empty()) {
                            let to = ctx
                                .local_fns
                                .get(&name)
                                .cloned()
                                .unwrap_or_else(|| format!("call_target:{name}"));
                            return Some((name, None, to));
                        }
                        if let Some(refd) = gc.get_reference() {
                            if let Some(name) = refd.get_name() {
                                let to = ctx
                                    .local_fns
                                    .get(&name)
                                    .cloned()
                                    .or_else(|| {
                                        refd.get_usr()
                                            .and_then(|u| ctx.by_usr.get(&u.0).cloned())
                                    })
                                    .unwrap_or_else(|| format!("call_target:{name}"));
                                return Some((name, None, to));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn visit_overrides(ctx: &mut EmitCtx, result: &mut ParseResult, entity: &Entity<'_>) {
        match entity.get_kind() {
            CxKind::ClassDecl | CxKind::StructDecl | CxKind::Namespace | CxKind::LinkageSpec => {
                for c in entity.get_children() {
                    visit_overrides(ctx, result, &c);
                }
            }
            CxKind::Method | CxKind::ConversionFunction => {
                let Some(name) = entity.get_name() else {
                    return;
                };
                let line = location_in_file(entity, &ctx.path).unwrap_or(1);
                let path_s = entity_path_display(entity, &ctx.path);
                let from_id = entity_id(&EntityKind::Method, Path::new(&path_s), &name, line);
                // Prefer USR map
                let from_id = entity
                    .get_usr()
                    .and_then(|u| ctx.by_usr.get(u.0.as_str()).cloned())
                    .unwrap_or(from_id);

                if let Some(overridden) = entity.get_overridden_methods() {
                    for base in overridden {
                        let Some(bname) = base.get_name() else {
                            continue;
                        };
                        let bline = location_in_file(&base, &ctx.path).unwrap_or(1);
                        let bpath = entity_path_display(&base, &ctx.path);
                        let to_id = base
                            .get_usr()
                            .and_then(|u| ctx.by_usr.get(u.0.as_str()).cloned())
                            .unwrap_or_else(|| {
                                entity_id(&EntityKind::Method, Path::new(&bpath), &bname, bline)
                            });
                        // Ensure base method node exists (may be from another file in TU)
                        if !result.nodes.iter().any(|n| n.id == to_id) {
                            let mut props = HashMap::from([
                                ("parse_backend".into(), "clang".into()),
                                ("is_virtual".into(), "true".into()),
                            ]);
                            if let Some(parent) = base.get_semantic_parent().and_then(|p| p.get_name())
                            {
                                props.insert("parent_type".into(), parent);
                            }
                            if let Some(usr) = base.get_usr() {
                                props.insert("clang_usr".into(), usr.0.clone());
                            }
                            result.nodes.push(CodeNode {
                                id: to_id.clone(),
                                kind: EntityKind::Method,
                                name: bname.clone(),
                                path: Some(bpath),
                                line_number: Some(bline),
                                lang: Some(ctx.lang),
                                source: None,
                                docstring: None,
                                properties: props,
                            });
                        }
                        push_edge(
                            result,
                            CodeEdge {
                                from: from_id.clone(),
                                to: to_id,
                                kind: EdgeKind::Overrides,
                                properties: HashMap::from([("symbol_name".into(), bname)]),
                            },
                        );
                    }
                }
            }
            _ => {
                for c in entity.get_children() {
                    visit_overrides(ctx, result, &c);
                }
            }
        }
    }

    fn visit_cfg(ctx: &mut EmitCtx, result: &mut ParseResult, entity: &Entity<'_>) {
        match entity.get_kind() {
            CxKind::ClassDecl | CxKind::StructDecl | CxKind::Namespace | CxKind::LinkageSpec => {
                for c in entity.get_children() {
                    visit_cfg(ctx, result, &c);
                }
            }
            CxKind::Method
            | CxKind::FunctionDecl
            | CxKind::Constructor
            | CxKind::Destructor
            | CxKind::ConversionFunction => {
                emit_cfg_for_fn(ctx, result, entity);
            }
            _ => {
                for c in entity.get_children() {
                    visit_cfg(ctx, result, &c);
                }
            }
        }
    }

    /// AST-level CFG: sequential blocks + branch edges for if/while/for/switch.
    fn emit_cfg_for_fn(ctx: &mut EmitCtx, result: &mut ParseResult, entity: &Entity<'_>) {
        let body = entity
            .get_children()
            .into_iter()
            .find(|c| c.get_kind() == CxKind::CompoundStmt);
        let Some(body) = body else {
            return;
        };
        let name = entity.get_name().unwrap_or_else(|| "fn".into());
        let line = location_in_file(entity, &ctx.path).unwrap_or(1);
        let path_s = entity_path_display(entity, &ctx.path);
        let is_method = matches!(
            entity.get_kind(),
            CxKind::Method | CxKind::Constructor | CxKind::Destructor | CxKind::ConversionFunction
        );
        let ek = if is_method {
            EntityKind::Method
        } else {
            EntityKind::Function
        };
        let fn_id = entity
            .get_usr()
            .and_then(|u| ctx.by_usr.get(u.0.as_str()).cloned())
            .unwrap_or_else(|| entity_id(&ek, Path::new(&path_s), &name, line));

        let stmts: Vec<Entity<'_>> = body.get_children();
        // Always emit at least an entry basic block (even empty bodies).
        let mut bb_ids: Vec<String> = Vec::new();
        let mut edges_n = 0usize;
        let mut nodes_n = 0usize;

        if stmts.is_empty() {
            let bb_id = format!("BasicBlock:{path_s}:{name}:entry");
            result.nodes.push(CodeNode {
                id: bb_id.clone(),
                kind: EntityKind::BasicBlock,
                name: "bb_entry".into(),
                path: Some(path_s.clone()),
                line_number: Some(line),
                lang: Some(ctx.lang),
                source: None,
                docstring: None,
                properties: HashMap::from([
                    ("fn_id".into(), fn_id.clone()),
                    ("parse_backend".into(), "clang".into()),
                ]),
            });
            push_edge(
                result,
                CodeEdge {
                    from: fn_id.clone(),
                    to: bb_id,
                    kind: EdgeKind::Contains,
                    properties: HashMap::new(),
                },
            );
            if let Some(node) = result.nodes.iter_mut().find(|n| n.id == fn_id) {
                node.properties
                    .insert("cyclomatic_complexity".into(), "1".into());
            }
            return;
        }

        for (i, stmt) in stmts.iter().enumerate() {
            let bline = location_in_file(stmt, &ctx.path).unwrap_or(line);
            let bb_id = format!("BasicBlock:{path_s}:{name}:{i}");
            result.nodes.push(CodeNode {
                id: bb_id.clone(),
                kind: EntityKind::BasicBlock,
                name: format!("bb{i}"),
                path: Some(path_s.clone()),
                line_number: Some(bline),
                lang: Some(ctx.lang),
                source: None,
                docstring: None,
                properties: HashMap::from([
                    ("fn_id".into(), fn_id.clone()),
                    ("parse_backend".into(), "clang".into()),
                    ("stmt_kind".into(), format!("{:?}", stmt.get_kind())),
                ]),
            });
            nodes_n += 1;
            // Containment: function contains BB
            push_edge(
                result,
                CodeEdge {
                    from: fn_id.clone(),
                    to: bb_id.clone(),
                    kind: EdgeKind::Contains,
                    properties: HashMap::new(),
                },
            );
            if let Some(prev) = bb_ids.last() {
                push_edge(
                    result,
                    CodeEdge {
                        from: prev.clone(),
                        to: bb_id.clone(),
                        kind: EdgeKind::ControlFlow,
                        properties: HashMap::from([("kind".into(), "seq".into())]),
                    },
                );
                edges_n += 1;
            }
            // Branching: if/while/for → self-loop style true/false edges to next
            let sk = stmt.get_kind();
            if matches!(
                sk,
                CxKind::IfStmt | CxKind::WhileStmt | CxKind::ForStmt | CxKind::DoStmt | CxKind::SwitchStmt
            ) {
                // Edge to next as false/fallthrough already via seq; add true back-edge marker
                if i + 1 < stmts.len() {
                    let next_id = format!("BasicBlock:{path_s}:{name}:{}", i + 1);
                    push_edge(
                        result,
                        CodeEdge {
                            from: bb_id.clone(),
                            to: next_id,
                            kind: EdgeKind::ControlFlow,
                            properties: HashMap::from([("kind".into(), "true".into())]),
                        },
                    );
                    edges_n += 1;
                }
            }
            bb_ids.push(bb_id);
        }

        // Cyclomatic complexity ≈ E - N + 2 for connected CFG
        if nodes_n > 0 {
            let e = edges_n.max(nodes_n.saturating_sub(1));
            let cc = e.saturating_sub(nodes_n).saturating_add(2).max(1);
            if let Some(node) = result.nodes.iter_mut().find(|n| n.id == fn_id) {
                node.properties
                    .insert("cyclomatic_complexity".into(), cc.to_string());
            }
        }
        let _ = TypeKind::Void; // silence unused if types not used
    }

    fn push_node(result: &mut ParseResult, file_id: &str, node: CodeNode) {
        if result.nodes.iter().any(|n| n.id == node.id) {
            return;
        }
        let id = node.id.clone();
        result.nodes.push(node);
        push_edge(
            result,
            CodeEdge {
                from: file_id.to_string(),
                to: id,
                kind: EdgeKind::Contains,
                properties: HashMap::new(),
            },
        );
    }

    fn push_edge(result: &mut ParseResult, edge: CodeEdge) {
        if result
            .edges
            .iter()
            .any(|e| e.from == edge.from && e.to == edge.to && e.kind == edge.kind)
        {
            return;
        }
        result.edges.push(edge);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clang_args_drops_compile_only_flags() {
        let argv = vec![
            "c++".into(),
            "-c".into(),
            "-o".into(),
            "a.o".into(),
            "-I".into(),
            "include".into(),
            "-DFOO=1".into(),
            "src/a.cpp".into(),
        ];
        let args = clang_args_from_compile_argv(&argv, true);
        assert!(!args.iter().any(|a| a == "-c"));
        assert!(!args.iter().any(|a| a == "-o" || a == "a.o"));
        assert!(args.iter().any(|a| a == "-I" || a.starts_with("-I")));
        assert!(args.iter().any(|a| a.contains("c++17") || a.starts_with("-std=")));
    }

    #[test]
    fn probe_does_not_panic() {
        let _ = probe_libclang();
    }

    #[cfg(feature = "clang-cpp")]
    #[test]
    fn parse_virtual_override_fixture() {
        if !probe_libclang() {
            eprintln!("skip: libclang not available");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("v.cpp");
        std::fs::write(
            &src,
            r#"
struct Base {
  virtual void foo();
  virtual void bar() = 0;
};
struct Derived : Base {
  void foo() override;
  void bar() override;
};
void Base::foo() { int x = 1; (void)x; }
void Derived::foo() { if (true) { return; } }
void Derived::bar() { while (false) {} }
"#,
        )
        .unwrap();
        let opts = ClangParseOptions {
            directory: dir.path().to_path_buf(),
            args: vec!["-std=c++17".into(), "-x".into(), "c++".into()],
            is_cpp: true,
        };
        let result = parse_cpp_file(&src, &opts).expect("clang parse");
        assert!(
            result.nodes.iter().any(|n| {
                n.name == "Base"
                    && matches!(n.kind, EntityKind::Class | EntityKind::Struct)
            }),
            "Base class/struct missing: {:?}",
            result
                .nodes
                .iter()
                .map(|n| format!("{:?} {}", n.kind, n.name))
                .collect::<Vec<_>>()
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "foo" && n.kind == EntityKind::Method)
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::Inherits),
            "expected INHERITS"
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::Overrides),
            "expected OVERRIDES edges, edges={:?}",
            result
                .edges
                .iter()
                .map(|e| format!("{:?}", e.kind))
                .collect::<Vec<_>>()
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf),
            "expected MemberOf"
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::BasicBlock)
                || result.edges.iter().any(|e| e.kind == EdgeKind::ControlFlow),
            "expected CFG nodes or edges"
        );
    }

    #[cfg(feature = "clang-cpp")]
    #[test]
    fn parse_c_calls_and_static() {
        if !probe_libclang() {
            eprintln!("skip: libclang not available");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("api.c");
        std::fs::write(
            &src,
            r#"
static void helper(void) {}
int api_add(int a, int b) { helper(); return a + b; }
int main(void) { return api_add(1, 2); }
"#,
        )
        .unwrap();
        let opts = ClangParseOptions {
            directory: dir.path().to_path_buf(),
            args: vec!["-x".into(), "c".into(), "-std=c11".into()],
            is_cpp: false,
        };
        let result = parse_cpp_file(&src, &opts).expect("clang C parse");
        let helper = result
            .nodes
            .iter()
            .find(|n| n.name == "helper" && n.kind == EntityKind::Function)
            .expect("static helper");
        assert_eq!(
            helper.properties.get("is_static").map(String::as_str),
            Some("true"),
            "clang must stamp is_static"
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::Calls),
            "clang C path must emit CALLS, edges={:?}",
            result
                .edges
                .iter()
                .map(|e| format!("{:?}", e.kind))
                .collect::<Vec<_>>()
        );
        assert!(
            result.calls.iter().any(|c| c == "api_add" || c == "helper"),
            "calls list: {:?}",
            result.calls
        );
        let main_calls: Vec<_> = result
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls)
            .filter(|e| {
                result
                    .nodes
                    .iter()
                    .any(|n| n.id == e.from && n.name == "main")
            })
            .collect();
        assert!(
            !main_calls.is_empty(),
            "main should CALL api_add"
        );
    }

    #[cfg(feature = "clang-cpp")]
    #[test]
    fn parse_c_skips_included_header_functions() {
        if !probe_libclang() {
            eprintln!("skip: libclang not available");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let inc = dir.path().join("inc");
        std::fs::create_dir_all(&inc).unwrap();
        std::fs::write(inc.join("api.h"), "int api_add(int a, int b);\n").unwrap();
        let src = dir.path().join("main.c");
        std::fs::write(
            &src,
            r#"
#include "api.h"
int main(void) { return api_add(1, 2); }
"#,
        )
        .unwrap();
        let opts = ClangParseOptions {
            directory: dir.path().to_path_buf(),
            args: vec![
                "-x".into(),
                "c".into(),
                "-I".into(),
                inc.display().to_string(),
            ],
            is_cpp: false,
        };
        let result = parse_cpp_file(&src, &opts).expect("clang C parse");
        // Prototype lives in header — must not CONTAIN as main.c function node
        let api_in_main = result.nodes.iter().any(|n| {
            n.name == "api_add"
                && n.kind == EntityKind::Function
                && n.path
                    .as_deref()
                    .map(|p| p.ends_with("main.c"))
                    .unwrap_or(false)
        });
        assert!(
            !api_in_main,
            "included header proto must not be attached to main.c path"
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::Calls),
            "main should still CALL api_add (call_target or resolved)"
        );
    }
}
