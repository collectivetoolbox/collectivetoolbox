// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Linter preventing silent discarding of `FormatLog` and conversion wrapper
//! `.log` fields in non-test code.
//!
//! Because `rustc` and Clippy do not warn when:
//! 1. A `(T, FormatLog)` tuple is destructured as `let (val, _) = ...` or
//!    `let (val, _log) = ...`,
//! 2. A wrapper struct containing `pub log: FormatLog` (such as
//!    `ConversionOutput`, `DcConversionResult`, `DcExportResult`,
//!    `StreamConversionReceipt`, or `StreamExportReceipt`) has its primary
//!    payload field accessed while `.log` is never read or logged,
//! 3. A function accepts `_log: &mut FormatLog` (or never uses its `FormatLog`
//!    parameter), or
//! 4. A local `FormatLog::default()` is populated by a helper call (`&mut log`)
//!    and then dropped without inspecting, merging, logging, or returning it,
//!
//! this linter walks the AST of all non-test source files in `src/` and flags
//! any such discarded `FormatLog` instances.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Result, bail};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::unwrap_or::collect_rs_files;

/// A single discarded-`FormatLog` lint violation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatLogViolation {
    pub file: String,
    pub line: usize,
    pub message: String,
}

/// Checks whether a relative path should be skipped by the `FormatLog` linter.
#[must_use]
pub fn should_skip_path(rel_path: &str) -> bool {
    rel_path.contains("/tests/")
        || rel_path.ends_with("_tests.rs")
        || rel_path.contains("build_support")
        || rel_path.contains("vendor")
}

/// Canonical `FormatLog` type identifier and wrapper `log` field identifier.
const FORMAT_LOG_TYPE_NAME: &str = "FormatLog";
const LOG_FIELD_IDENT: &str = "log";

/// Seed wrapper types `(TypeName, PayloadFieldNames)` containing `pub log: FormatLog`.
/// Workspace-wide struct/type-alias discovery automatically augments this set.
const DEFAULT_WRAPPER_SPECS: &[(&str, &[&str])] = &[
    ("ConversionOutput", &["result"]),
    ("DcConversionResult", &["document"]),
    ("DcExportResult", &["bytes"]),
    ("StreamConversionReceipt", &["bytes_written"]),
    ("StreamExportReceipt", &["bytes_written"]),
];

/// Naming conventions for functions returning `(..., FormatLog)` tuples, used
/// alongside workspace-wide AST return-signature discovery.
const DEFAULT_TUPLE_FN_PREFIXES: &[&str] =
    &["dca_to_", "dca_from_", "dcmstring_to_"];
const DEFAULT_TUPLE_FN_SUFFIXES: &[&str] = &["_with_log"];

/// Core `(..., FormatLog)` tuple-returning function names seeded for standalone
/// single-snippet checks; workspace runs also auto-discover all matching `fn`s.
const DEFAULT_TUPLE_FN_NAMES: &[&str] = &[
    "dcmm_to_dcmstring",
    "dcmm_to_dcmstring_best_effort",
    "dcmm_to_dcmstring_with_options",
    "validate_and_copy_dcmm_stream_with_options",
    "dc_to_format",
    "dc_from_format",
    "import_document",
    "export_document",
    "import_and_export",
];

/// Core conversion-wrapper-returning function names seeded for standalone
/// single-snippet checks; workspace runs also auto-discover all matching `fn`s.
const DEFAULT_WRAPPER_FN_NAMES: &[&str] = &[
    "convert_bytes_to_dcmstring",
    "convert_dcmstring_to_bytes",
    "convert_file_to_dcmstring",
    "convert_dcmstring_to_file",
    "stream_file_to_dcmwriter",
    "stream_reader_to_dcmwriter",
    "stream_dcmfile_to_writer",
    "stream_dcmreader_to_writer",
    "dctext_to_dcstring",
    "dcts_to_dcstring",
    "dcal_to_dclist",
    "dcal_to_dcstring",
    "utf8_to_dclist",
    "utf8_to_dcstring",
    "ascii_to_dclist",
    "ascii_to_dcstring",
    "eite_to_dcstring",
    "dcarray_to_dclist",
    "dcarray_to_dcstring",
    "dclist_to_dcarray",
    "dcstring_to_dcarray",
];

/// Core `FormatLog` inspection/reporting methods (`&self` / `self`), augmented
/// automatically from `impl FormatLog` blocks during workspace discovery.
const DEFAULT_CONSUMING_METHODS: &[&str] = &[
    "auto_log",
    "format_all",
    "format_errors",
    "format_warnings",
    "format_debug",
    "get_errors",
    "get_warnings",
    "has_errors",
    "has_no_errors",
    "has_warnings",
    "has_debug_messages",
    "has_any",
    "has_warnings_or_errors",
    "has_no_warnings_or_errors",
    "to_string",
];

/// Workspace-discovered + seed registry of `FormatLog` wrapper types, payload
/// fields, consuming methods, and functions returning `FormatLog` values.
#[derive(Debug, Clone)]
pub struct FormatLogRegistry {
    wrapper_types: HashSet<String>,
    payload_fields: HashSet<String>,
    tuple_log_fns: HashSet<String>,
    wrapper_fns: HashSet<String>,
    consuming_methods: HashSet<String>,
}

impl Default for FormatLogRegistry {
    fn default() -> Self {
        let mut wrapper_types = HashSet::new();
        let mut payload_fields = HashSet::new();
        for (ty_name, fields) in DEFAULT_WRAPPER_SPECS {
            wrapper_types.insert((*ty_name).to_string());
            for field in *fields {
                payload_fields.insert((*field).to_string());
            }
        }
        Self {
            wrapper_types,
            payload_fields,
            tuple_log_fns: DEFAULT_TUPLE_FN_NAMES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            wrapper_fns: DEFAULT_WRAPPER_FN_NAMES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            consuming_methods: DEFAULT_CONSUMING_METHODS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
        }
    }
}

impl FormatLogRegistry {
    /// Auto-discovers `FormatLog`-carrying structs, type aliases, `FormatLog`
    /// `&self`/`self` methods, and functions/methods returning `(..., FormatLog)`
    /// or wrapper structs across `rs_files` under `src/`.
    #[must_use]
    pub fn discover_from_paths(
        workspace_root: &Path,
        rs_files: &[ std::path::PathBuf ],
    ) -> Self {
        let mut candidates: Vec<(String, String)> = Vec::new();
        for file_path in rs_files {
            let rel_path = file_path
                .strip_prefix(workspace_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .replace('\\', "/");
            if !rel_path.starts_with("hosts/main/src/") || should_skip_path(&rel_path) {
                continue;
            }
            if let Ok(content) = fs::read_to_string(file_path) {
                candidates.push((rel_path, content));
            }
        }
        let refs: Vec<(&str, &str)> = candidates
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        Self::discover_from_sources(&refs)
    }

    /// Auto-discovers `FormatLog` types and signatures from `(rel_path, content)`
    /// source pairs without requiring manual list updates when new converters or
    /// receipt structs are added.
    #[must_use]
    pub fn discover_from_sources(sources: &[(&str, &str)]) -> Self {
        let mut reg = Self::default();
        let mut parsed_indices: HashMap<usize, syn::File> = HashMap::new();

        // Fixed-point discovery of wrapper structs, `impl FormatLog` consuming
        // methods, and type aliases referencing `FormatLog` or wrapper structs.
        loop {
            let mut newly_parsed = false;
            for (idx, &(rel_path, content)) in sources.iter().enumerate() {
                if should_skip_path(rel_path)
                    || parsed_indices.contains_key(&idx)
                {
                    continue;
                }
                let mentions_relevant_type =
                    content.contains(FORMAT_LOG_TYPE_NAME)
                        || reg
                            .wrapper_types
                            .iter()
                            .any(|w| content.contains(w.as_str()));
                if mentions_relevant_type
                    && let Ok(syntax) = syn::parse_file(content)
                {
                    parsed_indices.insert(idx, syntax);
                    newly_parsed = true;
                }
            }

            let prev_wrapper_count = reg.wrapper_types.len();
            for syntax in parsed_indices.values() {
                reg.collect_types_and_methods_from_items(&syntax.items);
            }
            if !newly_parsed && reg.wrapper_types.len() == prev_wrapper_count {
                break;
            }
        }

        // Collect all functions/methods returning `(..., FormatLog)` or any
        // discovered wrapper struct across the relevant parsed files.
        for syntax in parsed_indices.values() {
            reg.collect_fn_return_sigs_from_items(&syntax.items);
        }

        reg
    }

    /// Fast conservative single-pass identifier precheck derived directly from
    /// this registry's canonical rules and discovered symbols. Used only to skip
    /// `syn::parse_file` on large `.generated.rs` files that have no `FormatLog`
    /// definitions or call sites.
    #[must_use]
    pub fn may_have_findings(&self, content: &str) -> bool {
        if content.contains('\\') || content.contains("include!") {
            return true;
        }
        content
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|ident| !ident.is_empty())
            .any(|ident| {
                ident == FORMAT_LOG_TYPE_NAME
                    || ident == LOG_FIELD_IDENT
                    || ident.ends_with("_log")
                    || DEFAULT_TUPLE_FN_PREFIXES
                        .iter()
                        .any(|p| ident.starts_with(p))
                    || DEFAULT_TUPLE_FN_SUFFIXES
                        .iter()
                        .any(|s| ident.ends_with(s))
                    || self.wrapper_types.contains(ident)
                    || self.tuple_log_fns.contains(ident)
                    || self.wrapper_fns.contains(ident)
            })
    }

    fn is_format_log_tuple_fn(&self, name: &str) -> bool {
        DEFAULT_TUPLE_FN_PREFIXES
            .iter()
            .any(|p| name.starts_with(p))
            || DEFAULT_TUPLE_FN_SUFFIXES.iter().any(|s| name.ends_with(s))
            || self.tuple_log_fns.contains(name)
    }

    fn is_conversion_wrapper_fn(&self, name: &str) -> bool {
        self.wrapper_fns.contains(name)
    }

    fn is_conversion_wrapper_type(&self, type_name: &str) -> bool {
        self.wrapper_types.contains(type_name)
    }

    fn is_wrapper_payload_field(&self, field_name: &str) -> bool {
        self.payload_fields.contains(field_name)
    }

    fn is_consuming_method(&self, method_name: &str) -> bool {
        self.consuming_methods.contains(method_name)
    }

    fn collect_types_and_methods_from_items(&mut self, items: &[syn::Item]) {
        for item in items {
            match item {
                syn::Item::Mod(item_mod) => {
                    if !is_test_mod(item_mod)
                        && let Some((_, ref sub_items)) = item_mod.content
                    {
                        self.collect_types_and_methods_from_items(sub_items);
                    }
                }
                syn::Item::Struct(item_struct) => {
                    if has_test_attr(&item_struct.attrs) {
                        continue;
                    }
                    if let syn::Fields::Named(ref named) = item_struct.fields {
                        let has_format_log_field =
                            named.named.iter().any(|f| {
                                f.ident.as_ref().is_some_and(|id| {
                                    id == LOG_FIELD_IDENT
                                }) && type_mentions_format_log(&f.ty)
                            });
                        if has_format_log_field {
                            self.wrapper_types
                                .insert(item_struct.ident.to_string());
                            for f in &named.named {
                                if let Some(ref id) = f.ident
                                    && id != LOG_FIELD_IDENT
                                {
                                    self.payload_fields.insert(id.to_string());
                                }
                            }
                        }
                    }
                }
                syn::Item::Type(item_type) => {
                    if has_test_attr(&item_type.attrs) {
                        continue;
                    }
                    let target = unwrap_result_or_wrapper_return(&item_type.ty);
                    if let syn::Type::Path(tp) = target
                        && let Some(seg) = tp.path.segments.last()
                        && self.wrapper_types.contains(&seg.ident.to_string())
                    {
                        self.wrapper_types.insert(item_type.ident.to_string());
                    }
                }
                syn::Item::Impl(item_impl) => {
                    if has_test_attr(&item_impl.attrs) {
                        continue;
                    }
                    if type_mentions_format_log(&item_impl.self_ty) {
                        for impl_item in &item_impl.items {
                            if let syn::ImplItem::Fn(m) = impl_item
                                && !has_test_attr(&m.attrs)
                                && let Some(syn::FnArg::Receiver(recv)) =
                                    m.sig.inputs.first()
                                && recv.mutability.is_none()
                            {
                                self.consuming_methods
                                    .insert(m.sig.ident.to_string());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn collect_fn_return_sigs_from_items(&mut self, items: &[syn::Item]) {
        for item in items {
            match item {
                syn::Item::Mod(item_mod) => {
                    if !is_test_mod(item_mod)
                        && let Some((_, ref sub_items)) = item_mod.content
                    {
                        self.collect_fn_return_sigs_from_items(sub_items);
                    }
                }
                syn::Item::Fn(item_fn) => {
                    if !has_test_attr(&item_fn.attrs) {
                        self.record_sig(&item_fn.sig);
                    }
                }
                syn::Item::Impl(item_impl) => {
                    if !has_test_attr(&item_impl.attrs) {
                        for impl_item in &item_impl.items {
                            if let syn::ImplItem::Fn(m) = impl_item
                                && !has_test_attr(&m.attrs)
                            {
                                self.record_sig(&m.sig);
                            }
                        }
                    }
                }
                syn::Item::Trait(item_trait) => {
                    if !has_test_attr(&item_trait.attrs) {
                        for trait_item in &item_trait.items {
                            if let syn::TraitItem::Fn(m) = trait_item
                                && !has_test_attr(&m.attrs)
                            {
                                self.record_sig(&m.sig);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn record_sig(&mut self, sig: &syn::Signature) {
        let syn::ReturnType::Type(_, ref ret_ty) = sig.output else {
            return;
        };
        let fn_name = sig.ident.to_string();
        // Test-assertion helpers (`assert_*` / `_assert_*`) validate the log internally.
        if fn_name.starts_with("assert_") || fn_name.starts_with("_assert_") {
            return;
        }
        let payload_ty = unwrap_result_or_wrapper_return(ret_ty);
        match payload_ty {
            syn::Type::Tuple(tup)
                if tup.elems.len() >= 2
                    && tup
                        .elems
                        .last()
                        .is_some_and(type_mentions_format_log) =>
            {
                self.tuple_log_fns.insert(fn_name);
            }
            syn::Type::Path(tp) => {
                if let Some(seg) = tp.path.segments.last()
                    && self.wrapper_types.contains(&seg.ident.to_string())
                {
                    self.wrapper_fns.insert(fn_name);
                }
            }
            _ => {}
        }
    }
}

fn unwrap_result_or_wrapper_return(mut ty: &syn::Type) -> &syn::Type {
    loop {
        match ty {
            syn::Type::Paren(p) => ty = &p.elem,
            syn::Type::Group(g) => ty = &g.elem,
            syn::Type::Path(tp) => {
                if let Some(seg) = tp.path.segments.last()
                    && matches!(
                        seg.ident.to_string().as_str(),
                        "Result" | "Option" | "Poll"
                    )
                    && let syn::PathArguments::AngleBracketed(ref ab) =
                        seg.arguments
                    && let Some(syn::GenericArgument::Type(inner_ty)) =
                        ab.args.first()
                {
                    ty = inner_ty;
                    continue;
                }
                return ty;
            }
            _ => return ty,
        }
    }
}

/// Checks a single parsed Rust file AST for discarded `FormatLog` violations
/// using symbols discovered from `syntax` plus the default seed registry.
#[must_use]
pub fn check_file_ast(
    rel_path: &str,
    syntax: &syn::File,
) -> Vec<FormatLogViolation> {
    let mut registry = FormatLogRegistry::default();
    registry.collect_types_and_methods_from_items(&syntax.items);
    registry.collect_fn_return_sigs_from_items(&syntax.items);
    check_file_ast_with_registry(rel_path, syntax, &registry)
}

/// Checks a single parsed Rust file AST using a workspace-wide [`FormatLogRegistry`].
#[must_use]
pub fn check_file_ast_with_registry(
    rel_path: &str,
    syntax: &syn::File,
    registry: &FormatLogRegistry,
) -> Vec<FormatLogViolation> {
    let mut visitor = FileFormatLogVisitor {
        rel_path,
        registry,
        violations: Vec::new(),
    };
    visitor.visit_file(syntax);
    visitor.violations
}

struct FileFormatLogVisitor<'a> {
    rel_path: &'a str,
    registry: &'a FormatLogRegistry,
    violations: Vec<FormatLogViolation>,
}

impl<'ast> Visit<'ast> for FileFormatLogVisitor<'_> {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if is_test_mod(node) {
            return;
        }
        visit::visit_item_mod(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if has_test_attr(&node.attrs) {
            return;
        }
        check_fn_like(
            self.rel_path,
            self.registry,
            &node.sig.inputs,
            &node.block,
            &mut self.violations,
        );
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if has_test_attr(&node.attrs) {
            return;
        }
        check_fn_like(
            self.rel_path,
            self.registry,
            &node.sig.inputs,
            &node.block,
            &mut self.violations,
        );
        visit::visit_impl_item_fn(self, node);
    }
}

fn is_test_mod(node: &syn::ItemMod) -> bool {
    node.ident == "tests"
        || node.ident.to_string().ends_with("_tests")
        || has_test_attr(&node.attrs)
}

fn has_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if attr.path().is_ident("test") || attr.path().is_ident("ctb_test") {
            return true;
        }
        if attr.path().is_ident("cfg")
            && let syn::Meta::List(ref list) = attr.meta
        {
            return list.tokens.to_string().contains("test");
        }
        false
    })
}

fn type_mentions_format_log(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Path(type_path) => type_path
            .path
            .segments
            .last()
            .is_some_and(|seg| seg.ident == FORMAT_LOG_TYPE_NAME),
        syn::Type::Reference(type_ref) => {
            type_mentions_format_log(&type_ref.elem)
        }
        syn::Type::Paren(paren) => type_mentions_format_log(&paren.elem),
        syn::Type::Group(group) => type_mentions_format_log(&group.elem),
        _ => false,
    }
}

/// Checks a function or method for:
/// 1. Unused `FormatLog` parameters (`_log: &mut FormatLog`, `_: &mut FormatLog`, or unreferenced parameter).
/// 2. Tuple destructuring that discards a `FormatLog` element (`let (x, _) = ...`, `let (x, _log) = ...`).
/// 3. Struct destructuring of a conversion wrapper that ignores `log`.
/// 4. Direct field access on a conversion wrapper call that drops `.log` (`foo()?.result`).
/// 5. Local variables holding a conversion wrapper struct where `.result`/`.document`/`.bytes`/`.bytes_written`
///    is accessed (or initialized from a conversion wrapper function), the struct is not moved/returned as a whole,
///    and `.log` is never accessed.
/// 6. Local variables initialized with `FormatLog::default()` / `FormatLog::new()` that are never read,
///    logged, merged, or returned.
fn check_fn_like(
    rel_path: &str,
    registry: &FormatLogRegistry,
    inputs: &syn::punctuated::Punctuated<syn::FnArg, syn::Token![,]>,
    block: &syn::Block,
    violations: &mut Vec<FormatLogViolation>,
) {
    let mut format_log_params: Vec<(String, usize)> = Vec::new();

    for arg in inputs {
        if let syn::FnArg::Typed(pat_type) = arg
            && type_mentions_format_log(&pat_type.ty)
        {
            let line = pat_type.pat.span().start().line;
            match &*pat_type.pat {
                syn::Pat::Wild(_) => {
                    violations.push(FormatLogViolation {
                        file: rel_path.to_string(),
                        line,
                        message: "FormatLog parameter is discarded with `_`; propagate or log messages into it".to_string(),
                    });
                }
                syn::Pat::Ident(pat_ident) => {
                    let name = pat_ident.ident.to_string();
                    if name.starts_with('_') {
                        violations.push(FormatLogViolation {
                            file: rel_path.to_string(),
                            line,
                            message: format!(
                                "FormatLog parameter `{name}` is prefixed with `_` and ignored; propagate or record diagnostics into it"
                            ),
                        });
                    } else {
                        format_log_params.push((name, line));
                    }
                }
                _ => {}
            }
        }
    }

    let mut analyzer = FnBodyAnalyzer::new(rel_path, registry);
    analyzer.visit_block(block);

    for (param_name, line) in format_log_params {
        if !analyzer.referenced_idents.contains(&param_name) {
            violations.push(FormatLogViolation {
                file: rel_path.to_string(),
                line,
                message: format!(
                    "FormatLog parameter `{param_name}` is never used in function body"
                ),
            });
        }
    }

    violations.extend(analyzer.into_violations());
}

#[derive(Debug, Clone)]
struct WrapperVarInfo {
    line: usize,
    from_known_wrapper_call: bool,
    payload_field_accessed: bool,
    log_field_accessed: bool,
    used_as_whole_value: bool,
}

#[derive(Debug, Clone)]
struct LocalFormatLogInfo {
    line: usize,
    consumed_or_returned: bool,
}

struct FnBodyAnalyzer<'a> {
    rel_path: &'a str,
    registry: &'a FormatLogRegistry,
    violations: Vec<FormatLogViolation>,
    referenced_idents: HashSet<String>,
    wrapper_vars: HashMap<String, WrapperVarInfo>,
    local_format_logs: HashMap<String, LocalFormatLogInfo>,
}

impl<'a> FnBodyAnalyzer<'a> {
    fn new(rel_path: &'a str, registry: &'a FormatLogRegistry) -> Self {
        Self {
            rel_path,
            registry,
            violations: Vec::new(),
            referenced_idents: HashSet::new(),
            wrapper_vars: HashMap::new(),
            local_format_logs: HashMap::new(),
        }
    }

    fn into_violations(mut self) -> Vec<FormatLogViolation> {
        let mut wrapper_entries: Vec<(String, WrapperVarInfo)> =
            self.wrapper_vars.into_iter().collect();
        wrapper_entries.sort_by_key(|(_, info)| info.line);

        for (name, info) in wrapper_entries {
            if (info.from_known_wrapper_call || info.payload_field_accessed)
                && !info.log_field_accessed
                && !info.used_as_whole_value
            {
                self.violations.push(FormatLogViolation {
                    file: self.rel_path.to_string(),
                    line: info.line,
                    message: format!(
                        "conversion result `{name}` never accesses `{name}.log`; merge, return, or call `{name}.log.auto_log()`"
                    ),
                });
            }
        }

        let mut log_entries: Vec<(String, LocalFormatLogInfo)> =
            self.local_format_logs.into_iter().collect();
        log_entries.sort_by_key(|(_, info)| info.line);

        for (name, info) in log_entries {
            if !info.consumed_or_returned {
                self.violations.push(FormatLogViolation {
                    file: self.rel_path.to_string(),
                    line: info.line,
                    message: format!(
                        "local FormatLog `{name}` is created but never inspected, merged, logged via `.auto_log()`, or returned"
                    ),
                });
            }
        }

        self.violations.sort_by_key(|v| v.line);
        self.violations
    }

    fn check_pat_for_discarded_log(
        &mut self,
        pat: &syn::Pat,
        init_expr: Option<&syn::Expr>,
    ) {
        let is_tuple_log_call = init_expr
            .is_some_and(|e| expr_returns_format_log_tuple(e, self.registry));
        let is_any_log_call = init_expr.is_some_and(|e| {
            expr_returns_format_log_tuple(e, self.registry)
                || expr_returns_conversion_wrapper(e, self.registry)
        });

        match pat {
            syn::Pat::Wild(wild) => {
                if is_any_log_call {
                    self.violations.push(FormatLogViolation {
                        file: self.rel_path.to_string(),
                        line: wild.span().start().line,
                        message: "discarding return value containing `FormatLog` with `let _ = ...`".to_string(),
                    });
                }
            }
            syn::Pat::Ident(pat_ident) => {
                let name = pat_ident.ident.to_string();
                let line = pat_ident.ident.span().start().line;
                if (name == "_log" || name.ends_with("_log"))
                    && name.starts_with('_')
                {
                    self.violations.push(FormatLogViolation {
                        file: self.rel_path.to_string(),
                        line,
                        message: format!(
                            "FormatLog binding `{name}` is prefixed with `_` and discarded"
                        ),
                    });
                } else if let Some(init) = init_expr {
                    if expr_returns_conversion_wrapper(init, self.registry) {
                        self.wrapper_vars.insert(
                            name,
                            WrapperVarInfo {
                                line,
                                from_known_wrapper_call: true,
                                payload_field_accessed: false,
                                log_field_accessed: false,
                                used_as_whole_value: false,
                            },
                        );
                    } else if expr_creates_format_log(init) {
                        self.local_format_logs.insert(
                            name,
                            LocalFormatLogInfo {
                                line,
                                consumed_or_returned: false,
                            },
                        );
                    }
                }
            }
            syn::Pat::Tuple(pat_tuple) => {
                let len = pat_tuple.elems.len();
                for (idx, elem) in pat_tuple.elems.iter().enumerate() {
                    if let syn::Pat::Ident(pat_ident) = elem {
                        let name = pat_ident.ident.to_string();
                        if (name == "_log" || name.ends_with("_log"))
                            && name.starts_with('_')
                        {
                            self.violations.push(FormatLogViolation {
                                file: self.rel_path.to_string(),
                                line: pat_ident.ident.span().start().line,
                                message: format!(
                                    "tuple destructuring discards FormatLog binding `{name}`"
                                ),
                            });
                            continue;
                        }
                    }

                    // In 2-tuples (or last element of tuple) from a FormatLog-returning call,
                    // disallow `_` or `_`-prefixed bindings for the FormatLog element.
                    if is_tuple_log_call && idx.saturating_add(1) == len {
                        match elem {
                            syn::Pat::Wild(wild) => {
                                self.violations.push(FormatLogViolation {
                                    file: self.rel_path.to_string(),
                                    line: wild.span().start().line,
                                    message: "tuple destructuring discards `FormatLog` with `_`".to_string(),
                                });
                            }
                            syn::Pat::Ident(pat_ident)
                                if pat_ident
                                    .ident
                                    .to_string()
                                    .starts_with('_') =>
                            {
                                let name = pat_ident.ident.to_string();
                                self.violations.push(FormatLogViolation {
                                    file: self.rel_path.to_string(),
                                    line: pat_ident.ident.span().start().line,
                                    message: format!(
                                        "tuple destructuring discards `FormatLog` with `{name}`"
                                    ),
                                });
                            }
                            _ => {}
                        }
                    }
                }
            }
            syn::Pat::TupleStruct(pat_ts) => {
                // Handle `if let Ok((doc, _)) = dca_to_format(...)`
                let is_ok = pat_ts
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident == "Ok");
                if is_ok && pat_ts.elems.len() == 1 {
                    if let Some(first) = pat_ts.elems.first() {
                        self.check_pat_for_discarded_log(first, init_expr);
                    }
                }
            }
            syn::Pat::Struct(pat_struct) => {
                let type_name = pat_struct
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                let is_wrapper_struct =
                    self.registry.is_conversion_wrapper_type(&type_name);
                let mut has_log_field = false;
                for field_pat in &pat_struct.fields {
                    if let syn::Member::Named(ref ident) = field_pat.member
                        && ident == LOG_FIELD_IDENT
                    {
                        has_log_field = true;
                        match &*field_pat.pat {
                            syn::Pat::Wild(w) => {
                                self.violations.push(FormatLogViolation {
                                    file: self.rel_path.to_string(),
                                    line: w.span().start().line,
                                    message: "struct pattern discards `log: _`"
                                        .to_string(),
                                });
                            }
                            syn::Pat::Ident(pi)
                                if pi.ident.to_string().starts_with('_') =>
                            {
                                self.violations.push(FormatLogViolation {
                                    file: self.rel_path.to_string(),
                                    line: pi.ident.span().start().line,
                                    message: format!(
                                        "struct pattern discards `log` via `{}`",
                                        pi.ident
                                    ),
                                });
                            }
                            _ => {}
                        }
                    }
                }
                if (is_wrapper_struct || is_any_log_call)
                    && !has_log_field
                    && pat_struct.qself.is_none()
                    && pat_struct.rest.is_some()
                {
                    self.violations.push(FormatLogViolation {
                        file: self.rel_path.to_string(),
                        line: pat_struct.span().start().line,
                        message: format!(
                            "struct pattern on `{type_name}` omits `.log` via `..`"
                        ),
                    });
                }
            }
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for FnBodyAnalyzer<'_> {
    fn visit_item_fn(&mut self, _node: &'ast syn::ItemFn) {
        // Nested functions are visited separately by FileFormatLogVisitor.
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        let init_expr = node.init.as_ref().map(|i| &*i.expr);
        self.check_pat_for_discarded_log(&node.pat, init_expr);
        visit::visit_local(self, node);
    }

    fn visit_expr_let(&mut self, node: &'ast syn::ExprLet) {
        self.check_pat_for_discarded_log(&node.pat, Some(&node.expr));
        visit::visit_expr_let(self, node);
    }

    fn visit_expr_field(&mut self, node: &'ast syn::ExprField) {
        if let syn::Member::Named(ref field_ident) = node.member {
            let field_name = field_ident.to_string();

            // Check direct field access on a temporary conversion call: `foo()?.result`
            if self.registry.is_wrapper_payload_field(&field_name)
                && expr_returns_conversion_wrapper(&node.base, self.registry)
            {
                self.violations.push(FormatLogViolation {
                    file: self.rel_path.to_string(),
                    line: field_ident.span().start().line,
                    message: format!(
                        "accessing `.{field_name}` directly on a conversion call drops the temporary struct and discards `.log`"
                    ),
                });
            }

            // Track field access on local variables (`var.log` vs `var.result`)
            if let Some(base_ident) = extract_root_ident(&node.base) {
                self.referenced_idents.insert(base_ident.clone());
                if let Some(info) = self.wrapper_vars.get_mut(&base_ident) {
                    if field_name == LOG_FIELD_IDENT {
                        info.log_field_accessed = true;
                    } else if self
                        .registry
                        .is_wrapper_payload_field(&field_name)
                    {
                        info.payload_field_accessed = true;
                    }
                }
                // Visit anything inside subexpressions of base, but do not mark `base_ident` as `used_as_whole_value`.
                return;
            }
        }
        visit::visit_expr_field(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        let method_name = node.method.to_string();
        if let Some(recv_ident) = extract_root_ident(&node.receiver) {
            self.referenced_idents.insert(recv_ident.clone());
            if let Some(log_info) = self.local_format_logs.get_mut(&recv_ident)
            {
                if self.registry.is_consuming_method(&method_name) {
                    log_info.consumed_or_returned = true;
                }
            }
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_reference(&mut self, node: &'ast syn::ExprReference) {
        if let Some(ident) = extract_root_ident(&node.expr) {
            self.referenced_idents.insert(ident.clone());
            if node.mutability.is_none() {
                // Shared borrow `&log` (e.g. `other.merge(&log)` or `assert_vec_u8_eq_log(..., &log)`) consumes/reads the log.
                if let Some(log_info) = self.local_format_logs.get_mut(&ident) {
                    log_info.consumed_or_returned = true;
                }
            }
            // Note: `&mut log` only populates `log`, so we do NOT mark `consumed_or_returned = true` for `&mut log`!
            return;
        }
        visit::visit_expr_reference(self, node);
    }

    fn visit_expr_path(&mut self, node: &'ast syn::ExprPath) {
        if node.qself.is_none()
            && let Some(ident) = node.path.get_ident()
        {
            let name = ident.to_string();
            self.referenced_idents.insert(name.clone());
            if let Some(info) = self.wrapper_vars.get_mut(&name) {
                info.used_as_whole_value = true;
            }
            if let Some(log_info) = self.local_format_logs.get_mut(&name) {
                log_info.consumed_or_returned = true;
            }
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        collect_macro_idents(
            node.tokens.clone(),
            &mut self.referenced_idents,
            &mut self.local_format_logs,
        );
        visit::visit_macro(self, node);
    }
}

fn collect_macro_idents(
    tokens: proc_macro2::TokenStream,
    referenced_idents: &mut HashSet<String>,
    local_format_logs: &mut HashMap<String, LocalFormatLogInfo>,
) {
    for tt in tokens {
        match tt {
            proc_macro2::TokenTree::Ident(ident) => {
                let name = ident.to_string();
                referenced_idents.insert(name.clone());
                if let Some(info) = local_format_logs.get_mut(&name) {
                    info.consumed_or_returned = true;
                }
            }
            proc_macro2::TokenTree::Group(group) => {
                collect_macro_idents(
                    group.stream(),
                    referenced_idents,
                    local_format_logs,
                );
            }
            _ => {}
        }
    }
}

fn extract_root_ident(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Path(ep) if ep.qself.is_none() => {
            ep.path.get_ident().map(ToString::to_string)
        }
        syn::Expr::Paren(p) => extract_root_ident(&p.expr),
        syn::Expr::Group(g) => extract_root_ident(&g.expr),
        _ => None,
    }
}

fn unwrap_try_and_context(mut expr: &syn::Expr) -> &syn::Expr {
    loop {
        match expr {
            syn::Expr::Try(e_try) => {
                expr = &e_try.expr;
            }
            syn::Expr::Paren(e_paren) => {
                expr = &e_paren.expr;
            }
            syn::Expr::Group(e_group) => {
                expr = &e_group.expr;
            }
            syn::Expr::Await(e_await) => {
                expr = &e_await.base;
            }
            syn::Expr::MethodCall(mc)
                if matches!(
                    mc.method.to_string().as_str(),
                    "context"
                        | "with_context"
                        | "map_err"
                        | "unwrap"
                        | "expect"
                ) =>
            {
                expr = &mc.receiver;
            }
            _ => return expr,
        }
    }
}

fn extract_called_fn_name(expr: &syn::Expr) -> Option<String> {
    let inner = unwrap_try_and_context(expr);
    match inner {
        syn::Expr::Call(call) => {
            if let syn::Expr::Path(ref ep) = *call.func {
                ep.path.segments.last().map(|s| s.ident.to_string())
            } else {
                None
            }
        }
        syn::Expr::MethodCall(mc) => Some(mc.method.to_string()),
        _ => None,
    }
}

fn expr_creates_format_log(expr: &syn::Expr) -> bool {
    let inner = unwrap_try_and_context(expr);
    if let syn::Expr::Call(call) = inner
        && let syn::Expr::Path(ref ep) = *call.func
    {
        let segs: Vec<String> = ep
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        if segs.len() >= 2
            && segs.get(segs.len().saturating_sub(2)).map(String::as_str)
                == Some(FORMAT_LOG_TYPE_NAME)
            && matches!(
                segs.last().map(String::as_str),
                Some("default" | "new")
            )
        {
            return true;
        }
    }
    false
}

/// Returns true if `expr` is a call to a function/method that returns a `(..., FormatLog)` tuple.
fn expr_returns_format_log_tuple(
    expr: &syn::Expr,
    registry: &FormatLogRegistry,
) -> bool {
    let Some(name) = extract_called_fn_name(expr) else {
        return false;
    };
    registry.is_format_log_tuple_fn(&name)
}

/// Returns true if `expr` is a call to a function that returns a `FormatLog` wrapper struct.
fn expr_returns_conversion_wrapper(
    expr: &syn::Expr,
    registry: &FormatLogRegistry,
) -> bool {
    let Some(name) = extract_called_fn_name(expr) else {
        return false;
    };
    registry.is_conversion_wrapper_fn(&name)
}

/// Runs the standalone `format-log` linter across `src/`.
pub fn run(workspace_root: &Path) -> Result<()> {
    let src_dir = workspace_root.join("hosts/main/src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files)?;

    let registry = FormatLogRegistry::discover_from_paths(workspace_root, &files);

    let mut violations = Vec::new();
    for file_path in &files {
        let rel_path = file_path
            .strip_prefix(workspace_root)
            .unwrap_or(file_path)
            .to_string_lossy()
            .to_string();

        if should_skip_path(&rel_path) {
            continue;
        }

        let Ok(content) = fs::read_to_string(file_path) else {
            continue;
        };
        if rel_path.ends_with(".generated.rs")
            && !registry.may_have_findings(&content)
        {
            continue;
        }
        let Ok(syntax) = syn::parse_file(&content) else {
            continue;
        };

        violations.extend(check_file_ast_with_registry(
            &rel_path, &syntax, &registry,
        ));
    }

    if violations.is_empty() {
        println!(
            "FormatLog lint passed (no discarded FormatLog instances found)."
        );
        Ok(())
    } else {
        eprintln!(
            "FormatLog lint failed: found {} discarded FormatLog violation(s):",
            violations.len()
        );
        for v in &violations {
            eprintln!("  {}:{}: {}", v.file, v.line, v.message);
        }
        bail!("discarded FormatLog instances found");
    }
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;

    fn lint_snippet(code: &str) -> Vec<FormatLogViolation> {
        let syntax = syn::parse_file(code).expect("valid Rust snippet");
        check_file_ast("src/example.rs", &syntax)
    }

    #[test]
    fn test_flags_tuple_wildcard_discard() {
        let v = lint_snippet(
            r"
            fn example(bytes: &[u8]) -> Result<()> {
                let (doc, _) = ctb_formats_dcstring::dcmm_to_dcmstring(bytes)?;
                Ok(())
            }
            ",
        );
        assert_eq!(v.len(), 1);
        assert!(
            v[0].message
                .contains("tuple destructuring discards `FormatLog`")
        );
    }

    #[test]
    fn test_flags_tuple_underscore_log_discard() {
        let v = lint_snippet(
            r"
            fn example(r: &mut R, w: &mut W) -> Result<u64> {
                let (n, _log) = validate_and_copy_dcmm_stream_with_options(r, w, &opts)?;
                Ok(n)
            }
            ",
        );
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains("`_log`"));
    }

    #[test]
    fn test_flags_unconsumed_conversion_output_log_field() {
        let v = lint_snippet(
            r"
            fn example(document: Vec<u8>) -> Result<Vec<u8>> {
                let out = dctext_to_dcstring(&document)?;
                Ok(out.result.into_bytes())
            }
            ",
        );
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains("never accesses `out.log`"));
    }

    #[test]
    fn test_flags_direct_field_access_on_conversion_call() {
        let v = lint_snippet(
            r"
            fn example(document: Vec<u8>) -> Result<Vec<u8>> {
                Ok(dctext_to_dcstring(&document)?.result.into_bytes())
            }
            ",
        );
        assert_eq!(v.len(), 1);
        assert!(
            v[0].message
                .contains("drops the temporary struct and discards `.log`")
        );
    }

    #[test]
    fn test_flags_unused_format_log_param() {
        let v = lint_snippet(
            r"
            fn example(data: &str, _log: &mut FormatLog) -> Result<Vec<u8>> {
                Ok(data.as_bytes().to_vec())
            }
            ",
        );
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains("FormatLog parameter `_log`"));
    }

    #[test]
    fn test_flags_unconsumed_local_format_log_default() {
        let v = lint_snippet(
            r"
            fn get_version(data: &[u8]) -> String {
                let mut log = FormatLog::default();
                get_version_with_log(data, &mut log)
            }
            ",
        );
        assert_eq!(v.len(), 1);
        assert!(
            v[0].message.contains(
                "local FormatLog `log` is created but never inspected"
            )
        );
    }

    #[test]
    fn test_allows_properly_logged_or_returned_format_log() {
        let v = lint_snippet(
            r#"
            fn example_a(bytes: &[u8]) -> Result<()> {
                let (doc, log) = ctb_formats_dcstring::dcmm_to_dcmstring(bytes)?;
                log.auto_log();
                let out = dctext_to_dcstring(bytes)?;
                out.log.auto_log();
                Ok(())
            }

            fn example_b(data: &[u8]) -> Result<(Vec<u8>, FormatLog)> {
                let mut log = FormatLog::default();
                let res = dce_convert_internal(data, "dc", "utf8", &mut log)?;
                Ok((res, log))
            }
            "#,
        );
        assert!(v.is_empty(), "expected no violations, got: {v:?}");
    }

    #[test]
    fn test_auto_discovers_custom_structs_aliases_and_functions_across_files() {
        let defs_file = r"
            pub struct CustomWidgetReceipt {
                pub widget_count: usize,
                pub log: FormatLog,
            }
        ";
        let api_file = r"
            pub type AliasedWidgetReceipt = CustomWidgetReceipt;
            pub fn build_custom_tuple(input: &[u8]) -> Result<(Vec<u8>, FormatLog)> {
                todo!()
            }
            pub fn build_custom_widget(input: &[u8]) -> Result<AliasedWidgetReceipt> {
                todo!()
            }
        ";
        let caller_file = r"
            fn bad_caller(input: &[u8]) -> Result<usize> {
                let (bytes, _) = build_custom_tuple(input)?;
                let receipt = build_custom_widget(&bytes)?;
                let AliasedWidgetReceipt { widget_count, .. } = build_custom_widget(&bytes)?;
                Ok(receipt.widget_count + widget_count)
            }
        ";

        let registry = FormatLogRegistry::discover_from_sources(&[
            ("src/defs.rs", defs_file),
            ("src/api.rs", api_file),
            ("src/caller.rs", caller_file),
        ]);

        // Even if `caller.rs` were a `.generated.rs` file without mentioning
        // `FormatLog` or `log`, `may_have_findings` catches it via the
        // auto-discovered function and wrapper type names.
        assert!(registry.may_have_findings(caller_file));
        assert!(
            !registry.may_have_findings(
                "pub const CHUNK: &[u8] = &[1, 2, 3, 4];"
            )
        );

        let caller_ast =
            syn::parse_file(caller_file).expect("valid caller Rust snippet");
        let violations = check_file_ast_with_registry(
            "src/caller.rs",
            &caller_ast,
            &registry,
        );
        assert_eq!(
            violations.len(),
            3,
            "expected tuple discard, unconsumed local receipt, and `..` struct pattern violations; got: {violations:?}"
        );
    }

    #[test]
    fn test_may_have_findings_covers_all_violation_shapes() {
        let registry = FormatLogRegistry::default();
        let positive_snippets = [
            "fn f(x: &str, _l: &mut FormatLog) {}",
            "fn f() { let (doc, _) = dcmm_to_dcmstring(b\"\").unwrap(); }",
            "fn f() { let (doc, _log) = unknown_fn(); }",
            "fn f() { let out = dctext_to_dcstring(b\"\").unwrap(); let _ = out.result; }",
            "fn f() { let Foo { log : _, .. } = bar(); }",
            "fn f() { let DcExportResult { bytes, .. } = bar(); }",
            "fn f() { let mut l = FormatLog::default(); fill(&mut l); }",
        ];
        for snippet in positive_snippets {
            let syntax = syn::parse_file(snippet).expect("valid snippet");
            let v =
                check_file_ast_with_registry("src/check.rs", &syntax, &registry);
            assert!(
                !v.is_empty(),
                "fixture should produce a violation: {snippet}"
            );
            assert!(
                registry.may_have_findings(snippet),
                "may_have_findings missed a snippet with violations: {snippet}"
            );
        }
    }
}
