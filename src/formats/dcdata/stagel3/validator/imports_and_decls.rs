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

//! Pure StageL 3 module validator entrypoints, transitive `dc_imports` seeding,
//! `use` resolution, top-level positional struct/constant/routine registration,
//! and `NamespaceExports` construction.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::super::ast::{
    BlockItem, Expr, ImportTarget, Module, PositionalStructDecl, RoutineDecl,
    Span, StageLType, StructTypeRef, SymbolTarget, TestExpected, TopDecl,
    TopValueDecl, UseImportItem, format_dc_shorthand,
    is_enclosing_routine_token_dc,
};
use super::consts_and_flow::{
    AssignState, BindingEntry, NestedVerbSummary, VerbTarget,
};
use super::types::{
    BufPolicy, TypeEnv, canonicalize_type, check_pub_dc_shorthand,
    check_type_well_formed, check_unguarded_type_cycles,
    type_contains_buf_with_defs,
};
use super::{
    ImportedSymbol, NamespaceExports, ResolvedCallTarget, ResolvedValueTarget,
    RoutineKey, RoutineSig, StructDef, ValidatedModule, canonical_struct_key,
    expr_syntactically_contains_fault,
};
use crate::DcChar;
use crate::syntax::{SyntaxRuleResolver, default_syntax_resolver};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Mutable validator state shared across passes and expression checking within
/// one StageL 3 [`Module`].
pub(super) struct ModuleValidator<'a> {
    /// Module-scope constants (`local_name -> ResolvedValueTarget`), combining
    /// imported and top-level constants (at most one definition per name).
    pub(super) value_candidates: HashMap<String, ResolvedValueTarget>,
    /// Module-scope routine candidates (`local_name -> Vec<ResolvedCallTarget>`),
    /// combining imported and top-level routines with identical arity and
    /// pairwise-distinct parameter type tuples.
    pub(super) routine_candidates: HashMap<String, Vec<ResolvedCallTarget>>,
    /// Local or imported positional struct names mapped to canonical
    /// `(namespace, original_name)`.
    pub(super) local_structs: HashMap<String, (Option<String>, String)>,
    /// Local or imported positional struct Dcs mapped to canonical
    /// `(namespace, original_name)`.
    pub(super) dc_structs: HashMap<DcChar, (Option<String>, String)>,
    /// All canonical [`StructDef`]s declared or transitively reachable here.
    pub(super) struct_defs: BTreeMap<(Option<String>, String), StructDef>,
    /// Top-level constant types and StageL-internal flags keyed directly by assigned `DcChar`.
    pub(super) top_dc_values: HashMap<DcChar, (StageLType, bool)>,
    /// Top-level routine signatures keyed directly by assigned `DcChar`.
    pub(super) top_dc_routines: HashMap<DcChar, RoutineSig>,
    /// Top-level declaration names keyed by assigned `DcChar`.
    pub(super) top_dc_names: HashMap<DcChar, String>,
    /// Imported items keyed directly by `DcChar` (`dc/<shorthand>`).
    pub(super) dc_imports: HashMap<DcChar, ImportedSymbol>,
    /// Shared Dc syntax/role resolver (for `DcRole::EnclosingRoutine` etc.).
    pub(super) syntax_resolver: &'static dyn SyntaxRuleResolver,
    /// Whether `*StageLInternal` symbols are prohibited in this module.
    pub(super) forbid_stagel_internal: bool,
    /// Next unique lexical variable ID.
    pub(super) next_binding_id: usize,
    /// Active lexical variable scopes (outermost local to innermost).
    pub(super) local_scopes: Vec<HashMap<String, BindingEntry>>,
    /// Active nested routine scopes (`name -> VerbTarget`).
    pub(super) routine_scopes: Vec<HashMap<String, VerbTarget>>,
    /// Summaries of validated nested verbs keyed by numeric ID.
    pub(super) nested_summaries: HashMap<usize, NestedVerbSummary>,
    /// Recorded calls to nested verbs in current block `(nid, span, state)`.
    pub(super) pending_nested_calls: Vec<(usize, Span, AssignState)>,
    /// Recorded tail call positions `(line, col)`.
    pub(super) tail_calls: HashSet<(usize, usize)>,
    /// Statically resolved top-level/imported call targets by `(line, col)`.
    pub(super) resolved_calls: HashMap<(usize, usize), ResolvedCallTarget>,
    /// Statically resolved top-level/imported constant targets by `(line, col)`.
    pub(super) resolved_values: HashMap<(usize, usize), ResolvedValueTarget>,
    /// Statically resolved positional `struct` targets for `Expr::StructNew`.
    pub(super) resolved_structs: HashMap<(usize, usize), StructDef>,
    /// Statically resolved [`StageLType`] for every `Expr::ValueRef` site.
    pub(super) value_ref_types: HashMap<(usize, usize), StageLType>,
    /// Canonicalized static [`StageLType`] for every validated `Expr`.
    pub(super) expr_types: HashMap<(usize, usize), StageLType>,
    /// Phantom marker tying lifetime `'a` to AST borrowed references.
    pub(super) _marker: std::marker::PhantomData<&'a ()>,
}

/// Validates a single standalone StageL 3 module (no external `use` imports).
pub fn validate_module(module: &Module) -> Result<ValidatedModule> {
    validate_module_with_registry(module, &HashMap::new())
}

/// Validates a parsed StageL 3 [`Module`] against already-validated dependency
/// exports.
pub fn validate_module_with_registry(
    module: &Module,
    ns_exports: &HashMap<String, NamespaceExports>,
) -> Result<ValidatedModule> {
    validate_module_with_registry_and_dc_imports(
        module,
        ns_exports,
        &HashMap::new(),
    )
}

/// Validates a parsed StageL 3 [`Module`] against already-validated dependency
/// exports and pre-resolved direct `DcChar` symbol targets (such as transitive
/// helpers linked from [`crate::SeedGraphIndex`]).
pub fn validate_module_with_registry_and_dc_imports(
    module: &Module,
    ns_exports: &HashMap<String, NamespaceExports>,
    extra_dc_imports: &HashMap<DcChar, ImportedSymbol>,
) -> Result<ValidatedModule> {
    validate_module_with_registry_and_dc_imports_and_options(
        module,
        ns_exports,
        extra_dc_imports,
        false,
    )
}

/// Formats parameter type lists for routine signature diagnostics.
pub(super) fn format_param_types(params: &[StageLType]) -> String {
    params
        .iter()
        .map(StageLType::display_name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Validates a parsed StageL 3 [`Module`] with explicit Stage 2
/// `*StageLInternal` gating enabled when `forbid_stagel_internal` is `true`.
#[allow(
    clippy::too_many_lines,
    reason = "Unified multi-pass StageL 3 module validation pipeline cleanly sequenced in one entrypoint"
)]
pub fn validate_module_with_registry_and_dc_imports_and_options(
    module: &Module,
    ns_exports: &HashMap<String, NamespaceExports>,
    extra_dc_imports: &HashMap<DcChar, ImportedSymbol>,
    forbid_stagel_internal: bool,
) -> Result<ValidatedModule> {
    let orig_module = module;
    let syntax_resolver: &'static dyn SyntaxRuleResolver =
        default_syntax_resolver().as_ref();
    let lowered_module = lower_module_inline_calls_and_nested_self_refs(
        orig_module,
        syntax_resolver,
    );
    let module = &lowered_module;
    let namespace_key = module.namespace.as_ref().map(|segs| segs.join("/"));
    let mut exports = NamespaceExports::default();
    let mut imports: HashMap<String, Vec<ImportedSymbol>> = HashMap::new();
    let mut dc_imports = extra_dc_imports.clone();

    let mut reg =
        ModuleSymbolReg::new(forbid_stagel_internal, namespace_key.clone());

    // Pass 0: Seed transitive struct definitions from `ns_exports` and direct `dc_imports`.
    reg.seed_from_exports_and_dc_imports(ns_exports, &mut dc_imports)?;

    // Pass 1: Resolve explicit `use` imports with `*StageLInternal` checks.
    for u in &module.uses {
        let target_ns = u.path.join("/");
        let dep_exp = ns_exports.get(&target_ns).with_context(|| {
            format!("Unresolved namespace '{target_ns}' in 'use' at {}", u.span)
        })?;
        for item in &u.items {
            let resolved_list = reg.resolve_use_item_symbols(
                &target_ns,
                dep_exp,
                item,
                &mut dc_imports,
            )?;
            let first_sym = resolved_list
                .first()
                .context("Empty exported symbol list")?;
            let local_name = match (&item.alias, &item.target) {
                (Some(a), _) => a.clone(),
                (None, ImportTarget::Name(n)) => n.clone(),
                (None, ImportTarget::Dc(_)) => {
                    first_sym.original_name().to_owned()
                }
            };

            for resolved in resolved_list {
                reg.register_imported_symbol(
                    &resolved,
                    &local_name,
                    item.span,
                )?;
                imports
                    .entry(local_name.clone())
                    .or_default()
                    .push(resolved);
            }
        }
    }

    // Pass 2: Register and validate top-level positional struct declarations.
    reg.register_and_validate_types(&module.items, &mut exports)?;

    // Pass 3: Collect top-level constants and routine signatures.
    let (top_value_order, top_routine_order) =
        reg.register_top_values_and_routines(&module.items, &mut exports)?;

    exports.all_structs = reg.struct_defs.clone();

    let mut validator = ModuleValidator {
        value_candidates: reg.value_candidates,
        routine_candidates: reg.routine_candidates,
        local_structs: reg.local_structs,
        dc_structs: reg.dc_structs,
        struct_defs: reg.struct_defs,
        top_dc_values: reg.top_dc_values,
        top_dc_routines: reg.top_dc_routines,
        top_dc_names: reg.top_dc_names,
        dc_imports,
        syntax_resolver,
        forbid_stagel_internal,
        next_binding_id: 1,
        local_scopes: Vec::new(),
        routine_scopes: Vec::new(),
        nested_summaries: HashMap::new(),
        pending_nested_calls: Vec::new(),
        tail_calls: HashSet::new(),
        resolved_calls: HashMap::new(),
        resolved_values: HashMap::new(),
        resolved_structs: HashMap::new(),
        value_ref_types: HashMap::new(),
        expr_types: HashMap::new(),
        _marker: std::marker::PhantomData,
    };

    // Pass 4: Validate top-level constant initializers (acyclic pure dependencies).
    validator.validate_top_values_acyclic(&top_value_order)?;

    // Pass 5: Validate inline tests and bodies for all top-level routines.
    for r in &top_routine_order {
        validator.validate_top_routine(r)?;
    }

    validator.propagate_may_fault(&top_routine_order, &mut exports)?;

    let validated_module =
        desugar_overloaded_ops_in_module(orig_module, &validator.resolved_calls);

    Ok(ValidatedModule {
        input_index: 0,
        module: validated_module,
        namespace_key,
        imports,
        dc_imports: validator.dc_imports,
        local_structs: validator.local_structs,
        dc_structs: validator.dc_structs,
        struct_defs: validator.struct_defs,
        tail_calls: validator.tail_calls,
        resolved_calls: validator.resolved_calls,
        resolved_values: validator.resolved_values,
        resolved_structs: validator.resolved_structs,
        value_ref_types: validator.value_ref_types,
        expr_types: validator.expr_types,
        exports,
    })
}

/// Intermediate registry accumulator for Passes 0-3 of module validation.
struct ModuleSymbolReg {
    forbid_stagel_internal: bool,
    namespace_key: Option<String>,
    value_candidates: HashMap<String, ResolvedValueTarget>,
    routine_candidates: HashMap<String, Vec<ResolvedCallTarget>>,
    local_structs: HashMap<String, (Option<String>, String)>,
    dc_structs: HashMap<DcChar, (Option<String>, String)>,
    struct_defs: BTreeMap<(Option<String>, String), StructDef>,
    top_dc_values: HashMap<DcChar, (StageLType, bool)>,
    top_dc_routines: HashMap<DcChar, RoutineSig>,
    top_dc_names: HashMap<DcChar, String>,
    used_dcs: HashMap<DcChar, String>,
}

impl ModuleSymbolReg {
    fn new(
        forbid_stagel_internal: bool,
        namespace_key: Option<String>,
    ) -> Self {
        Self {
            forbid_stagel_internal,
            namespace_key,
            value_candidates: HashMap::new(),
            routine_candidates: HashMap::new(),
            local_structs: HashMap::new(),
            dc_structs: HashMap::new(),
            struct_defs: BTreeMap::new(),
            top_dc_values: HashMap::new(),
            top_dc_routines: HashMap::new(),
            top_dc_names: HashMap::new(),
            used_dcs: HashMap::new(),
        }
    }

    fn type_env(&self, forbid_internal: bool) -> TypeEnv<'_> {
        TypeEnv {
            forbid_stagel_internal: forbid_internal,
            local_structs: &self.local_structs,
            dc_structs: &self.dc_structs,
            struct_defs: &self.struct_defs,
            top_dc_names: &self.top_dc_names,
        }
    }

    fn canonicalize(
        &self,
        ty: &StageLType,
        forbid_internal: bool,
        span: Span,
    ) -> Result<StageLType> {
        canonicalize_type(ty, &self.type_env(forbid_internal), span)
    }

    fn name_conflicts_top(&self, name: &str) -> bool {
        self.value_candidates.contains_key(name)
            || self.routine_candidates.contains_key(name)
            || self.local_structs.contains_key(name)
    }

    fn register_dc_binding(
        &mut self,
        dc: DcChar,
        name: &str,
        pub_dc_syntax: bool,
        span: Span,
    ) -> Result<()> {
        if pub_dc_syntax {
            check_pub_dc_shorthand(dc, span)?;
        }
        ensure!(
            !self.used_dcs.contains_key(&dc),
            "Duplicate Dc binding '{}' on '{}' at {}",
            format_dc_shorthand(dc),
            name,
            span
        );
        self.used_dcs.insert(dc, name.to_owned());
        self.top_dc_names.insert(dc, name.to_owned());
        Ok(())
    }

    fn export_ns_for_pub(&self) -> String {
        // Reason for fallback: Anonymous StageL 3 modules without an 'ns' header use an empty namespace string.
        self.namespace_key.clone().unwrap_or_default()
    }

    fn record_export_by_dc(
        exports: &mut NamespaceExports,
        dc: DcChar,
        sym: ImportedSymbol,
        span: Span,
    ) -> Result<()> {
        if exports.by_dc.insert(dc, sym).is_some() {
            bail!(
                "Duplicate exported Dc shorthand 'dc/{}' at {span}",
                format_dc_shorthand(dc)
            );
        }
        Ok(())
    }

    fn seed_from_exports_and_dc_imports(
        &mut self,
        ns_exports: &HashMap<String, NamespaceExports>,
        dc_imports: &mut HashMap<DcChar, ImportedSymbol>,
    ) -> Result<()> {
        for dep_exp in ns_exports.values() {
            for (k, sdef) in &dep_exp.all_structs {
                self.struct_defs.insert(k.clone(), sdef.clone());
            }
        }

        let synth_span = Span { line: 1, col: 1 };
        let mut dc_import_struct_keys = Vec::new();
        for (&dc, sym) in dc_imports.iter() {
            if let ImportedSymbol::Struct {
                namespace,
                original_name,
                fields,
                dc_id,
                stagel_internal,
            } = sym
            {
                let key = canonical_struct_key(
                    &Some(namespace.clone()),
                    original_name,
                    *dc_id,
                );
                self.dc_structs.insert(dc, key.clone());
                self.struct_defs
                    .entry(key.clone())
                    .or_insert_with(|| StructDef {
                        namespace: Some(namespace.clone()),
                        original_name: original_name.clone(),
                        fields: fields.clone(),
                        is_pub: true,
                        stagel_internal: *stagel_internal,
                        dc_id: *dc_id,
                        span: synth_span,
                    });
                dc_import_struct_keys.push(key);
            }
        }

        // Canonicalize transitive type tables with `forbid_stagel_internal = false`
        // so Stage 1 transitive helpers remain linkable unless referenced directly.
        self.canonicalize_seeded_tables(
            dc_imports,
            &dc_import_struct_keys,
            synth_span,
        )
    }

    fn canonicalize_seeded_tables(
        &mut self,
        dc_imports: &mut HashMap<DcChar, ImportedSymbol>,
        dc_import_struct_keys: &[(Option<String>, String)],
        span: Span,
    ) -> Result<()> {
        let empty_local = HashMap::new();
        let empty_top_dc = HashMap::new();

        for k in dc_import_struct_keys {
            if let Some(existing) = self.struct_defs.get(k).cloned() {
                let mut out = Vec::with_capacity(existing.fields.len());
                for f in &existing.fields {
                    out.push(self.canonicalize_detached(
                        f,
                        &empty_local,
                        &empty_top_dc,
                        span,
                    )?);
                }
                if let Some(slot) = self.struct_defs.get_mut(k) {
                    slot.fields = out;
                }
            }
        }

        let dcs: Vec<DcChar> = dc_imports.keys().copied().collect();
        for dc in dcs {
            let Some(mut sym) = dc_imports.get(&dc).cloned() else {
                continue;
            };
            sym.try_map_types(|ty| {
                self.canonicalize_detached(
                    ty,
                    &empty_local,
                    &empty_top_dc,
                    span,
                )
            })?;
            dc_imports.insert(dc, sym);
        }

        Ok(())
    }

    fn canonicalize_detached(
        &self,
        ty: &StageLType,
        local_structs: &HashMap<String, (Option<String>, String)>,
        top_dc_names: &HashMap<DcChar, String>,
        span: Span,
    ) -> Result<StageLType> {
        let env = TypeEnv {
            forbid_stagel_internal: false,
            local_structs,
            dc_structs: &self.dc_structs,
            struct_defs: &self.struct_defs,
            top_dc_names,
        };
        canonicalize_type(ty, &env, span)
    }

    fn resolve_use_item_symbols(
        &mut self,
        target_ns: &str,
        dep_exp: &NamespaceExports,
        item: &UseImportItem,
        dc_imports: &mut HashMap<DcChar, ImportedSymbol>,
    ) -> Result<Vec<ImportedSymbol>> {
        match &item.target {
            ImportTarget::Name(name) => {
                if let Some((ty, dc_id, stagel_internal)) =
                    dep_exp.values.get(name)
                {
                    Ok(vec![ImportedSymbol::Value {
                        namespace: target_ns.to_owned(),
                        original_name: name.clone(),
                        ty: ty.clone(),
                        dc_id: *dc_id,
                        stagel_internal: *stagel_internal,
                    }])
                } else if let Some(sig_list) = dep_exp.routines.get(name) {
                    Ok(sig_list
                        .iter()
                        .map(|sig| ImportedSymbol::Routine {
                            namespace: target_ns.to_owned(),
                            original_name: name.clone(),
                            sig: sig.clone(),
                        })
                        .collect())
                } else if let Some(sdef) = dep_exp.structs.get(name) {
                    Ok(vec![ImportedSymbol::Struct {
                        namespace: target_ns.to_owned(),
                        original_name: sdef.original_name.clone(),
                        fields: sdef.fields.clone(),
                        dc_id: sdef.dc_id,
                        stagel_internal: sdef.stagel_internal,
                    }])
                } else {
                    bail!(
                        "Namespace '{target_ns}' has no exported 'pub' symbol named '{name}' (at {})",
                        item.span
                    );
                }
            }
            ImportTarget::Dc(dc) => {
                let single =
                    dep_exp.by_dc.get(dc).cloned().with_context(|| {
                        format!(
                            "Namespace '{target_ns}' has no exported 'pub dc/{}' (at {})",
                            format_dc_shorthand(*dc),
                            item.span
                        )
                    })?;
                if item.alias.is_none() {
                    dc_imports.insert(*dc, single.clone());
                    if let ImportedSymbol::Struct {
                        namespace,
                        original_name,
                        dc_id,
                        ..
                    } = &single
                    {
                        self.dc_structs.insert(
                            *dc,
                            canonical_struct_key(
                                &Some(namespace.clone()),
                                original_name,
                                *dc_id,
                            ),
                        );
                    }
                }
                Ok(vec![single])
            }
        }
    }

    fn check_imported_type(
        &self,
        ty: &StageLType,
        sym_desc: &str,
        span: Span,
    ) -> Result<()> {
        if self.forbid_stagel_internal
            && type_references_stagel_internal(ty, &self.struct_defs)
        {
            bail!(
                "StageL-internal type referenced inside imported {sym_desc} cannot be used outside Stage 1 at {span}"
            );
        }
        let canon = self.canonicalize(ty, self.forbid_stagel_internal, span)?;
        check_type_well_formed(
            &canon,
            &self.struct_defs,
            BufPolicy::Disallowed,
            span,
        )
    }

    fn register_imported_symbol(
        &mut self,
        resolved: &ImportedSymbol,
        local_name: &str,
        span: Span,
    ) -> Result<()> {
        let orig = resolved.original_name();
        if self.forbid_stagel_internal && resolved.is_stagel_internal() {
            bail!(
                "StageL-internal symbol '{orig}' cannot be imported outside Stage 1 at {span}"
            );
        }
        match resolved {
            ImportedSymbol::Value {
                namespace,
                original_name,
                ty,
                dc_id,
                stagel_internal,
            } => {
                self.check_imported_type(
                    ty,
                    &format!("constant '{original_name}'"),
                    span,
                )?;
                ensure!(
                    !self.routine_candidates.contains_key(local_name)
                        && !self.local_structs.contains_key(local_name),
                    "Conflicting imported name '{local_name}' at {span}: cannot share a name with a routine or type"
                );
                ensure!(
                    !self.value_candidates.contains_key(local_name),
                    "Duplicate or conflicting imported constant '{local_name}' at {span} (constant names must have a single definition)"
                );
                self.value_candidates.insert(
                    local_name.to_owned(),
                    ResolvedValueTarget {
                        namespace: Some(namespace.clone()),
                        original_name: original_name.clone(),
                        ty: ty.clone(),
                        dc_id: *dc_id,
                        stagel_internal: *stagel_internal,
                    },
                );
            }
            ImportedSymbol::Routine {
                namespace,
                original_name,
                sig,
            } => {
                self.check_imported_type(
                    &sig.return_type,
                    &format!("routine '{original_name}' return type"),
                    span,
                )?;
                for p in &sig.params {
                    self.check_imported_type(
                        p,
                        &format!("routine '{original_name}' parameter"),
                        span,
                    )?;
                }
                ensure!(
                    !self.value_candidates.contains_key(local_name)
                        && !self.local_structs.contains_key(local_name),
                    "Conflicting imported name '{local_name}' at {span}: cannot share a name with a constant or type"
                );
                let list = self
                    .routine_candidates
                    .entry(local_name.to_owned())
                    .or_default();
                if let Some(first_existing) = list.first() {
                    ensure!(
                        first_existing.sig.params.len() == sig.params.len(),
                        "Conflicting parameter count for imported routine '{local_name}' at {span}: expected {} parameter(s), found {}",
                        first_existing.sig.params.len(),
                        sig.params.len()
                    );
                }
                ensure!(
                    !list.iter().any(|c| c.sig.params == sig.params),
                    "Duplicate or conflicting imported routine '{local_name}' with parameter types ({}) at {span}",
                    format_param_types(&sig.params)
                );
                list.push(ResolvedCallTarget {
                    namespace: Some(namespace.clone()),
                    routine_name: original_name.clone(),
                    sig: sig.clone(),
                });
            }
            ImportedSymbol::Struct {
                namespace,
                original_name,
                fields,
                dc_id,
                stagel_internal,
            } => {
                for f in fields {
                    self.check_imported_type(
                        f,
                        &format!("struct '{original_name}'"),
                        span,
                    )?;
                }
                ensure!(
                    !self.name_conflicts_top(local_name),
                    "Duplicate or conflicting imported struct '{local_name}' at {span}"
                );
                let key = canonical_struct_key(
                    &Some(namespace.clone()),
                    original_name,
                    *dc_id,
                );
                self.local_structs
                    .insert(local_name.to_owned(), key.clone());
                self.struct_defs.entry(key).or_insert_with(|| StructDef {
                    namespace: Some(namespace.clone()),
                    original_name: original_name.clone(),
                    fields: fields.clone(),
                    is_pub: true,
                    stagel_internal: *stagel_internal,
                    dc_id: *dc_id,
                    span,
                });
            }
        }
        Ok(())
    }

    fn register_and_validate_types(
        &mut self,
        items: &[TopDecl],
        exports: &mut NamespaceExports,
    ) -> Result<()> {
        let mut local_struct_decls: Vec<(&PositionalStructDecl, String)> =
            Vec::new();

        // Pass 2a: Register top-level positional struct identifiers and `@dc` bindings.
        for decl in items {
            if let TopDecl::Struct(s) = decl {
                if self.forbid_stagel_internal && s.stagel_internal {
                    bail!(
                        "StageL-internal struct '{}' cannot be declared outside Stage 1 at {}",
                        s.name,
                        s.span
                    );
                }
                ensure!(
                    !s.fields.is_empty(),
                    "Positional struct '{}' at {} must declare at least 1 slot",
                    s.name,
                    s.span
                );
                let eff_name = if s.name.is_empty() {
                    let dc = s.dc_id.with_context(|| {
                        format!(
                            "Positional struct at {} has stripped identifier without `: @dc`",
                            s.span
                        )
                    })?;
                    format!("__dc_{}", format_dc_shorthand(dc))
                } else {
                    ensure!(
                        !self.name_conflicts_top(&s.name),
                        "Struct '{}' at {} duplicates/shadows an existing declaration or import",
                        s.name,
                        s.span
                    );
                    s.name.clone()
                };
                let key =
                    canonical_struct_key(&self.namespace_key, &eff_name, s.dc_id);
                if let Some(dc_id) = s.dc_id {
                    self.register_dc_binding(
                        dc_id,
                        &eff_name,
                        s.pub_dc_syntax,
                        s.span,
                    )?;
                    self.dc_structs.insert(dc_id, key.clone());
                }
                if !s.name.is_empty() {
                    self.local_structs.insert(s.name.clone(), key);
                }
                local_struct_decls.push((s, eff_name));
            }
        }

        // Pass 2b-1: Canonicalize all struct slot types.
        for (s, eff_name) in &local_struct_decls {
            let mut canon_fields = Vec::with_capacity(s.fields.len());
            for f in &s.fields {
                ensure!(
                    *f != StageLType::Void && *f != StageLType::Never,
                    "Field of struct '{}' at {} cannot have type '{}'",
                    eff_name,
                    s.span,
                    f
                );
                let cf =
                    self.canonicalize(f, self.forbid_stagel_internal, s.span)?;
                canon_fields.push(cf);
            }
            let canon_key =
                canonical_struct_key(&self.namespace_key, eff_name, s.dc_id);
            let (disp_ns, disp_name) = if s.name.is_empty()
                && let Some(prev) = self.struct_defs.get(&canon_key)
                && !prev.original_name.starts_with("__dc_")
            {
                (prev.namespace.clone(), prev.original_name.clone())
            } else {
                (self.namespace_key.clone(), eff_name.clone())
            };
            self.struct_defs.insert(
                canon_key,
                StructDef {
                    namespace: disp_ns,
                    original_name: disp_name,
                    fields: canon_fields,
                    is_pub: s.is_pub,
                    stagel_internal: s.stagel_internal,
                    dc_id: s.dc_id,
                    span: s.span,
                },
            );
        }

        // Pass 2b-2: Reject unguarded infinite-size cycles BEFORE shape/transitivity checks.
        check_unguarded_type_cycles(&self.struct_defs)?;

        // Pass 2b-3: Verify well-formedness & buffer rules, then record `exports`.
        for (s, eff_name) in &local_struct_decls {
            let key =
                canonical_struct_key(&self.namespace_key, eff_name, s.dc_id);
            let sdef = self
                .struct_defs
                .get(&key)
                .cloned()
                .context("Missing registered struct definition")?;
            let policy = if s.is_pub {
                BufPolicy::Disallowed
            } else {
                BufPolicy::LocalAllowed
            };
            for cf in &sdef.fields {
                check_type_well_formed(cf, &self.struct_defs, policy, s.span)?;
            }
            if s.is_pub {
                if !s.name.is_empty() {
                    exports.structs.insert(s.name.clone(), sdef.clone());
                }
                let export_ns = self.export_ns_for_pub();
                if let Some(dc) = s.dc_id {
                    Self::record_export_by_dc(
                        exports,
                        dc,
                        ImportedSymbol::Struct {
                            namespace: export_ns,
                            original_name: sdef.original_name.clone(),
                            fields: sdef.fields,
                            dc_id: Some(dc),
                            stagel_internal: s.stagel_internal,
                        },
                        s.span,
                    )?;
                }
            }
        }

        Ok(())
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Collects and validates top-level constants and routine overloads"
    )]
    fn register_top_values_and_routines<'a>(
        &mut self,
        items: &'a [TopDecl],
        exports: &mut NamespaceExports,
    ) -> Result<(Vec<&'a TopValueDecl>, Vec<&'a RoutineDecl>)> {
        let mut top_value_order = Vec::new();
        let mut top_routine_order = Vec::new();

        for decl in items {
            match decl {
                TopDecl::Value(v) => {
                    if self.forbid_stagel_internal && v.stagel_internal {
                        bail!(
                            "StageL-internal constant '{}' cannot be declared outside Stage 1 at {}",
                            v.name,
                            v.span
                        );
                    }
                    let eff_name = if v.name.is_empty() {
                        let dc = v.dc_id.with_context(|| {
                            format!(
                                "Top-level constant at {} has stripped identifier without `: @dc`",
                                v.span
                            )
                        })?;
                        format!("__dc_{}", format_dc_shorthand(dc))
                    } else {
                        ensure!(
                            !self.routine_candidates.contains_key(&v.name)
                                && !self.local_structs.contains_key(&v.name),
                            "Top-level constant '{}' at {} duplicates/shadows an existing routine, type, or import",
                            v.name,
                            v.span
                        );
                        ensure!(
                            !self.value_candidates.contains_key(&v.name),
                            "Top-level constant '{}' at {} duplicates/shadows existing binding or import (constant names must have a single definition)",
                            v.name,
                            v.span
                        );
                        v.name.clone()
                    };
                    ensure!(
                        v.ty != StageLType::Void && v.ty != StageLType::Never,
                        "Constant '{}' at {} cannot have type '{}'",
                        eff_name,
                        v.span,
                        v.ty
                    );
                    let canon_ty = self.canonicalize(
                        &v.ty,
                        self.forbid_stagel_internal,
                        v.span,
                    )?;
                    check_type_well_formed(
                        &canon_ty,
                        &self.struct_defs,
                        BufPolicy::Disallowed,
                        v.span,
                    )?;
                    ensure!(
                        !type_contains_buf_with_defs(
                            &canon_ty,
                            &self.struct_defs
                        ),
                        "Module-level constant '{}' at {} cannot hold local buffer 'buf/T'",
                        eff_name,
                        v.span
                    );
                    if let Some(dc) = v.dc_id {
                        self.register_dc_binding(
                            dc,
                            &eff_name,
                            v.pub_dc_syntax,
                            v.span,
                        )?;
                        self.top_dc_values
                            .insert(dc, (canon_ty.clone(), v.stagel_internal));
                    }
                    if !v.name.is_empty() {
                        self.value_candidates.insert(
                            v.name.clone(),
                            ResolvedValueTarget {
                                namespace: None,
                                original_name: v.name.clone(),
                                ty: canon_ty.clone(),
                                dc_id: v.dc_id,
                                stagel_internal: v.stagel_internal,
                            },
                        );
                    }
                    if v.is_pub {
                        let export_ns = self.export_ns_for_pub();
                        if !v.name.is_empty() {
                            exports.values.insert(
                                v.name.clone(),
                                (canon_ty.clone(), v.dc_id, v.stagel_internal),
                            );
                        }
                        if let Some(dc) = v.dc_id {
                            Self::record_export_by_dc(
                                exports,
                                dc,
                                ImportedSymbol::Value {
                                    namespace: export_ns,
                                    original_name: eff_name,
                                    ty: canon_ty,
                                    dc_id: Some(dc),
                                    stagel_internal: v.stagel_internal,
                                },
                                v.span,
                            )?;
                        }
                    }
                    top_value_order.push(v);
                }
                TopDecl::Routine(r) => {
                    if self.forbid_stagel_internal && r.stagel_internal {
                        bail!(
                            "StageL-internal routine '{}' cannot be declared outside Stage 1 at {}",
                            r.name,
                            r.span
                        );
                    }
                    ensure!(
                        !self.value_candidates.contains_key(&r.name)
                            && !self.local_structs.contains_key(&r.name),
                        "Routine '{}' at {} duplicates/shadows an existing constant, struct, or import",
                        r.name,
                        r.span
                    );
                    let canon_ret = self.canonicalize(
                        &r.return_type,
                        self.forbid_stagel_internal,
                        r.span,
                    )?;
                    let ret_policy = if r.is_pub {
                        BufPolicy::Disallowed
                    } else {
                        BufPolicy::LocalAllowed
                    };
                    check_type_well_formed(
                        &canon_ret,
                        &self.struct_defs,
                        ret_policy,
                        r.span,
                    )?;

                    let mut seen_params = HashSet::new();
                    let mut param_tys = Vec::with_capacity(r.params.len());
                    for p in &r.params {
                        ensure!(
                            p.ty != StageLType::Void
                                && p.ty != StageLType::Never,
                            "Parameter '{}' of routine '{}' at {} cannot have type '{}'",
                            p.name,
                            r.name,
                            p.span,
                            p.ty
                        );
                        let canon_pty = self.canonicalize(
                            &p.ty,
                            self.forbid_stagel_internal,
                            p.span,
                        )?;
                        check_type_well_formed(
                            &canon_pty,
                            &self.struct_defs,
                            ret_policy,
                            p.span,
                        )?;
                        ensure!(
                            seen_params.insert(p.name.clone()),
                            "Duplicate parameter '{}' in routine '{}' at {}",
                            p.name,
                            r.name,
                            p.span
                        );
                        param_tys.push(canon_pty);
                    }

                    if let Some(rlist) = self.routine_candidates.get(&r.name) {
                        if let Some(first_existing) = rlist.first() {
                            ensure!(
                                first_existing.sig.params.len()
                                    == param_tys.len(),
                                "Conflicting parameter count for overloaded routine '{}' at {}: expected {} parameter(s), found {}",
                                r.name,
                                r.span,
                                first_existing.sig.params.len(),
                                param_tys.len()
                            );
                        }
                        ensure!(
                            !rlist.iter().any(|c| c.sig.params == param_tys),
                            "Routine '{}' at {} duplicates/shadows an existing routine or import with parameter types ({}) (return-type-only overloading is disallowed)",
                            r.name,
                            r.span,
                            format_param_types(&param_tys)
                        );
                    }
                    if let Some(dc) = r.dc_id {
                        self.register_dc_binding(
                            dc,
                            &r.name,
                            r.pub_dc_syntax,
                            r.span,
                        )?;
                    }
                    let sig = RoutineSig {
                        return_type: canon_ret,
                        params: param_tys,
                        is_pub: r.is_pub,
                        stagel_internal: r.stagel_internal,
                        dc_id: r.dc_id,
                        may_fault: expr_syntactically_contains_fault(&r.body),
                    };
                    if let Some(dc) = r.dc_id {
                        self.top_dc_routines.insert(dc, sig.clone());
                    }
                    self.routine_candidates
                        .entry(r.name.clone())
                        .or_default()
                        .push(ResolvedCallTarget {
                            namespace: None,
                            routine_name: r.name.clone(),
                            sig: sig.clone(),
                        });
                    if r.is_pub {
                        let export_ns = self.export_ns_for_pub();
                        exports
                            .routines
                            .entry(r.name.clone())
                            .or_default()
                            .push(sig.clone());
                        if let Some(dc) = r.dc_id {
                            Self::record_export_by_dc(
                                exports,
                                dc,
                                ImportedSymbol::Routine {
                                    namespace: export_ns,
                                    original_name: r.name.clone(),
                                    sig,
                                },
                                r.span,
                            )?;
                        }
                    }
                    top_routine_order.push(r);
                }
                TopDecl::Comment(_) | TopDecl::Struct(_) => {}
            }
        }

        Ok((top_value_order, top_routine_order))
    }
}

fn type_references_stagel_internal(
    ty: &StageLType,
    struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
) -> bool {
    match ty {
        StageLType::Struct(StructTypeRef::Canonical { namespace, name }) => {
            struct_defs
                .get(&(namespace.clone(), name.clone()))
                .is_some_and(|sdef| sdef.stagel_internal)
        }
        StageLType::List(inner) | StageLType::Buf(inner) => {
            type_references_stagel_internal(inner, struct_defs)
        }
        StageLType::Tuple(elems) => elems
            .iter()
            .any(|el| type_references_stagel_internal(el, struct_defs)),
        _ => false,
    }
}

impl<'a> ModuleValidator<'a> {
    /// Propagates Stage 1 `may_fault` transitively across routines in this
    /// module and updates `exports`, `top_dc_routines`, and `resolved_calls`.
    pub(super) fn propagate_may_fault(
        &mut self,
        top_routines: &[&RoutineDecl],
        exports: &mut NamespaceExports,
    ) -> Result<()> {
        let mut faulting: HashSet<RoutineKey> = HashSet::new();
        let mut local_edges: Vec<(RoutineKey, Vec<RoutineKey>)> =
            Vec::with_capacity(top_routines.len());

        for &r in top_routines {
            let mut params = Vec::with_capacity(r.params.len());
            for p in &r.params {
                params.push(self.canonicalize_type(&p.ty, p.span)?);
            }
            let key = RoutineKey {
                name: r.name.clone(),
                params,
            };
            let mut spans = Vec::new();
            collect_expr_call_spans(&r.body, &mut spans);
            let mut direct_fault = expr_syntactically_contains_fault(&r.body);
            let mut callees = Vec::new();
            for sp in spans {
                if let Some(rc) = self.resolved_calls.get(&sp) {
                    if rc.sig.may_fault {
                        direct_fault = true;
                    }
                    if rc.namespace.is_none() {
                        callees.push(rc.routine_key());
                    }
                }
            }
            if direct_fault {
                faulting.insert(key.clone());
            }
            local_edges.push((key, callees));
        }

        loop {
            let mut changed = false;
            for (caller_key, callees) in &local_edges {
                if !faulting.contains(caller_key)
                    && callees.iter().any(|callee| faulting.contains(callee))
                {
                    faulting.insert(caller_key.clone());
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        for (name, sigs) in &mut exports.routines {
            for sig in sigs {
                let key = RoutineKey {
                    name: name.clone(),
                    params: sig.params.clone(),
                };
                if faulting.contains(&key) {
                    sig.may_fault = true;
                }
            }
        }
        for sym in exports.by_dc.values_mut() {
            if let ImportedSymbol::Routine {
                original_name, sig, ..
            } = sym
            {
                let key = RoutineKey {
                    name: original_name.clone(),
                    params: sig.params.clone(),
                };
                if faulting.contains(&key) {
                    sig.may_fault = true;
                }
            }
        }
        for (&dc, sig) in &mut self.top_dc_routines {
            if let Some(orig_name) = self.top_dc_names.get(&dc) {
                let key = RoutineKey {
                    name: orig_name.clone(),
                    params: sig.params.clone(),
                };
                if faulting.contains(&key) {
                    sig.may_fault = true;
                }
            }
        }
        for rc in self.resolved_calls.values_mut() {
            if rc.namespace.is_none() && faulting.contains(&rc.routine_key()) {
                rc.sig.may_fault = true;
            }
        }
        Ok(())
    }
}

fn collect_expr_call_spans(expr: &Expr, out: &mut Vec<(usize, usize)>) {
    match expr {
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Bytes { .. }
        | Expr::ValueRef { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. } => {}
        Expr::List { elements, .. } | Expr::TupleNew { elements, .. } => {
            for e in elements {
                collect_expr_call_spans(e, out);
            }
        }
        Expr::StructNew { fields, .. } => {
            for f in fields {
                collect_expr_call_spans(f, out);
            }
        }
        Expr::Field { base, .. }
        | Expr::BufNew { capacity: base, .. }
        | Expr::Conv { expr: base, .. }
        | Expr::Bitcast { expr: base, .. }
        | Expr::Const { value: base, .. }
        | Expr::Set { value: base, .. } => {
            collect_expr_call_spans(base, out);
        }
        Expr::Let { init, .. } => {
            if let Some(e) = init {
                collect_expr_call_spans(e, out);
            }
        }
        Expr::Return { value, .. } => {
            if let Some(e) = value {
                collect_expr_call_spans(e, out);
            }
        }
        Expr::With { base, value, .. }
        | Expr::While {
            cond: base,
            body: value,
            ..
        }
        | Expr::ForEach {
            list: base,
            body: value,
            ..
        } => {
            collect_expr_call_spans(base, out);
            collect_expr_call_spans(value, out);
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_expr_call_spans(cond, out);
            collect_expr_call_spans(then_branch, out);
            collect_expr_call_spans(else_branch, out);
        }
        Expr::Unary { operand, span, .. } => {
            out.push((span.line, span.col));
            collect_expr_call_spans(operand, out);
        }
        Expr::Binary {
            left, right, span, ..
        } => {
            out.push((span.line, span.col));
            collect_expr_call_spans(left, out);
            collect_expr_call_spans(right, out);
        }
        Expr::Ternary {
            first,
            second,
            third,
            span,
            ..
        } => {
            out.push((span.line, span.col));
            collect_expr_call_spans(first, out);
            collect_expr_call_spans(second, out);
            collect_expr_call_spans(third, out);
        }
        Expr::Call { args, span, .. } => {
            out.push((span.line, span.col));
            for a in args {
                collect_expr_call_spans(a, out);
            }
        }
        Expr::RoutineDecl(r) => collect_expr_call_spans(&r.body, out),
        Expr::AnonRoutine(r) => collect_expr_call_spans(&r.body, out),
        Expr::InlineCall {
            routine,
            args,
            span,
        } => {
            out.push((span.line, span.col));
            collect_expr_call_spans(&routine.body, out);
            for a in args {
                collect_expr_call_spans(a, out);
            }
        }
        Expr::Block { stmts, .. } => {
            for item in stmts {
                if let BlockItem::Expr(sub) = item {
                    collect_expr_call_spans(sub, out);
                }
            }
        }
    }
}

fn desugar_expr_in_place(
    expr: &mut Expr,
    resolved_calls: &HashMap<(usize, usize), ResolvedCallTarget>,
) {
    match expr {
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Bytes { .. }
        | Expr::ValueRef { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. } => {}
        Expr::List { elements, .. } | Expr::TupleNew { elements, .. } => {
            for e in elements {
                desugar_expr_in_place(e, resolved_calls);
            }
        }
        Expr::StructNew { fields, .. } => {
            for f in fields {
                desugar_expr_in_place(f, resolved_calls);
            }
        }
        Expr::Field { base, .. }
        | Expr::BufNew { capacity: base, .. }
        | Expr::Conv { expr: base, .. }
        | Expr::Bitcast { expr: base, .. }
        | Expr::Const { value: base, .. }
        | Expr::Set { value: base, .. } => {
            desugar_expr_in_place(base, resolved_calls);
        }
        Expr::Let { init, .. } => {
            if let Some(e) = init {
                desugar_expr_in_place(e, resolved_calls);
            }
        }
        Expr::Return { value, .. } => {
            if let Some(e) = value {
                desugar_expr_in_place(e, resolved_calls);
            }
        }
        Expr::With { base, value, .. }
        | Expr::While {
            cond: base,
            body: value,
            ..
        }
        | Expr::ForEach {
            list: base,
            body: value,
            ..
        } => {
            desugar_expr_in_place(base, resolved_calls);
            desugar_expr_in_place(value, resolved_calls);
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            desugar_expr_in_place(cond, resolved_calls);
            desugar_expr_in_place(then_branch, resolved_calls);
            desugar_expr_in_place(else_branch, resolved_calls);
        }
        Expr::Unary { operand, .. } => {
            desugar_expr_in_place(operand, resolved_calls);
        }
        Expr::Binary { left, right, .. } => {
            desugar_expr_in_place(left, resolved_calls);
            desugar_expr_in_place(right, resolved_calls);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            desugar_expr_in_place(first, resolved_calls);
            desugar_expr_in_place(second, resolved_calls);
            desugar_expr_in_place(third, resolved_calls);
        }
        Expr::Call { args, .. } => {
            for a in args {
                desugar_expr_in_place(a, resolved_calls);
            }
        }
        Expr::RoutineDecl(r) => {
            desugar_routine_in_place(r, resolved_calls);
        }
        Expr::AnonRoutine(r) => {
            desugar_expr_in_place(&mut r.body, resolved_calls);
        }
        Expr::InlineCall { routine, args, .. } => {
            desugar_expr_in_place(&mut routine.body, resolved_calls);
            for a in args {
                desugar_expr_in_place(a, resolved_calls);
            }
        }
        Expr::Block { stmts, .. } => {
            for item in stmts {
                if let BlockItem::Expr(sub) = item {
                    desugar_expr_in_place(sub, resolved_calls);
                }
            }
        }
    }

    let op_span = expr.span();
    if !resolved_calls.contains_key(&(op_span.line, op_span.col)) {
        return;
    }
    if !matches!(
        expr,
        Expr::Unary { .. } | Expr::Binary { .. } | Expr::Ternary { .. }
    ) {
        return;
    }
    let taken = std::mem::replace(expr, Expr::Nop { span: op_span });
    *expr = match taken {
        Expr::Unary { op, operand, span } => Expr::Call {
            target: SymbolTarget::Ident(op.keyword().to_owned()),
            args: vec![*operand],
            span,
        },
        Expr::Binary {
            op,
            left,
            right,
            span,
        } => Expr::Call {
            target: SymbolTarget::Ident(op.keyword().to_owned()),
            args: vec![*left, *right],
            span,
        },
        Expr::Ternary {
            op,
            first,
            second,
            third,
            span,
        } => Expr::Call {
            target: SymbolTarget::Ident(op.keyword().to_owned()),
            args: vec![*first, *second, *third],
            span,
        },
        other => other,
    };
}

fn desugar_routine_in_place(
    r: &mut RoutineDecl,
    resolved_calls: &HashMap<(usize, usize), ResolvedCallTarget>,
) {
    for tb in &mut r.tests {
        for tc in &mut tb.cases {
            for inp in &mut tc.inputs {
                desugar_expr_in_place(inp, resolved_calls);
            }
            if let TestExpected::Expr(exp) = &mut tc.expected {
                desugar_expr_in_place(exp, resolved_calls);
            }
        }
    }
    desugar_expr_in_place(&mut r.body, resolved_calls);
}

fn desugar_overloaded_ops_in_module(
    module: &Module,
    resolved_calls: &HashMap<(usize, usize), ResolvedCallTarget>,
) -> Module {
    let mut out = module.clone();
    if resolved_calls.is_empty() {
        return out;
    }
    for item in &mut out.items {
        match item {
            TopDecl::Value(v) => {
                desugar_expr_in_place(&mut v.value, resolved_calls);
            }
            TopDecl::Routine(r) => {
                desugar_routine_in_place(r, resolved_calls);
            }
            TopDecl::Struct(_) | TopDecl::Comment(_) => {}
        }
    }
    out
}

pub(super) fn lower_module_for_execution(module: &Module) -> Module {
    let resolver = default_syntax_resolver();
    lower_module_inline_calls_and_nested_self_refs(module, resolver.as_ref())
}

fn lower_module_inline_calls_and_nested_self_refs(
    module: &Module,
    resolver: &dyn SyntaxRuleResolver,
) -> Module {
    let mut out = module.clone();
    let mut anon_counter = 0usize;
    for item in &mut out.items {
        if let TopDecl::Routine(r) = item {
            lower_routine_body_expr(
                &mut r.body,
                None,
                &mut anon_counter,
                resolver,
            );
        }
    }
    out
}

fn lower_routine_body_expr(
    expr: &mut Expr,
    enclosing_nested_name: Option<&str>,
    anon_counter: &mut usize,
    resolver: &dyn SyntaxRuleResolver,
) {
    match expr {
        Expr::RoutineDecl(nr) => {
            let name = nr.name.clone();
            lower_routine_body_expr(
                &mut nr.body,
                Some(&name),
                anon_counter,
                resolver,
            );
        }
        Expr::AnonRoutine(_) => {}
        Expr::InlineCall { span, .. } => {
            let call_span = *span;
            let taken = std::mem::replace(expr, Expr::Nop { span: call_span });
            let Expr::InlineCall {
                mut routine,
                mut args,
                span,
            } = taken
            else {
                return;
            };
            for arg in &mut args {
                lower_routine_body_expr(
                    arg,
                    enclosing_nested_name,
                    anon_counter,
                    resolver,
                );
            }
            let id = *anon_counter;
            *anon_counter = anon_counter.saturating_add(1);
            let anon_name = format!("$anon_{id}");
            lower_routine_body_expr(
                &mut routine.body,
                Some(&anon_name),
                anon_counter,
                resolver,
            );
            let decl = RoutineDecl {
                stagel_internal: false,
                is_pub: false,
                pub_dc_syntax: false,
                dc_id: None,
                return_type: routine.return_type,
                name: anon_name.clone(),
                params: routine.params,
                tests: Vec::new(),
                body: routine.body,
                inline_body: true,
                comments_before: Vec::new(),
                span: routine.span,
            };
            *expr = Expr::Block {
                stmts: vec![
                    BlockItem::Expr(Expr::RoutineDecl(Box::new(decl))),
                    BlockItem::Expr(Expr::Call {
                        target: SymbolTarget::Ident(anon_name),
                        args,
                        span,
                    }),
                ],
                span,
            };
        }
        Expr::Call { target, args, .. } => {
            if let Some(nested_name) = enclosing_nested_name
                && let SymbolTarget::Dc(dc) = target
                && is_enclosing_routine_token_dc(resolver, *dc)
            {
                *target = SymbolTarget::Ident(nested_name.to_owned());
            }
            for arg in args {
                lower_routine_body_expr(
                    arg,
                    enclosing_nested_name,
                    anon_counter,
                    resolver,
                );
            }
        }
        Expr::Block { stmts, .. } => {
            for item in stmts {
                if let BlockItem::Expr(sub) = item {
                    lower_routine_body_expr(
                        sub,
                        enclosing_nested_name,
                        anon_counter,
                        resolver,
                    );
                }
            }
        }
        Expr::List { elements, .. } | Expr::TupleNew { elements, .. } => {
            for el in elements {
                lower_routine_body_expr(
                    el,
                    enclosing_nested_name,
                    anon_counter,
                    resolver,
                );
            }
        }
        Expr::StructNew { fields, .. } => {
            for f in fields {
                lower_routine_body_expr(
                    f,
                    enclosing_nested_name,
                    anon_counter,
                    resolver,
                );
            }
        }
        Expr::Field { base, .. }
        | Expr::BufNew { capacity: base, .. }
        | Expr::Conv { expr: base, .. }
        | Expr::Bitcast { expr: base, .. }
        | Expr::Const { value: base, .. }
        | Expr::Set { value: base, .. }
        | Expr::Unary { operand: base, .. } => {
            lower_routine_body_expr(
                base,
                enclosing_nested_name,
                anon_counter,
                resolver,
            );
        }
        Expr::Let { init, .. } => {
            if let Some(e) = init {
                lower_routine_body_expr(
                    e,
                    enclosing_nested_name,
                    anon_counter,
                    resolver,
                );
            }
        }
        Expr::Return { value, .. } => {
            if let Some(e) = value {
                lower_routine_body_expr(
                    e,
                    enclosing_nested_name,
                    anon_counter,
                    resolver,
                );
            }
        }
        Expr::With { base, value, .. }
        | Expr::While {
            cond: base,
            body: value,
            ..
        }
        | Expr::ForEach {
            list: base,
            body: value,
            ..
        }
        | Expr::Binary {
            left: base,
            right: value,
            ..
        } => {
            lower_routine_body_expr(
                base,
                enclosing_nested_name,
                anon_counter,
                resolver,
            );
            lower_routine_body_expr(
                value,
                enclosing_nested_name,
                anon_counter,
                resolver,
            );
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        }
        | Expr::Ternary {
            first: cond,
            second: then_branch,
            third: else_branch,
            ..
        } => {
            lower_routine_body_expr(
                cond,
                enclosing_nested_name,
                anon_counter,
                resolver,
            );
            lower_routine_body_expr(
                then_branch,
                enclosing_nested_name,
                anon_counter,
                resolver,
            );
            lower_routine_body_expr(
                else_branch,
                enclosing_nested_name,
                anon_counter,
                resolver,
            );
        }
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Bytes { .. }
        | Expr::ValueRef { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. } => {}
    }
}
