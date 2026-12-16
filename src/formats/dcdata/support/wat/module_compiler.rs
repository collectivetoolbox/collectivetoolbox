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

//! WebAssembly Text (`.wat`) module declaration parser, dead-helper reachability pruner, and `.WASM` shorthand emitter.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

#[derive(Debug, Clone)]
struct ParsedWatFunc {
    id: Option<String>,
    export_name: Option<String>,
    contexts: Vec<Vec<DcShorthand>>,
    params: Vec<(Option<String>, WatValType)>,
    result: Option<WatValType>,
    locals: Vec<(Option<String>, WatValType)>,
    consts: BTreeMap<String, i64>,
    body: Vec<SExpr>,
}

#[derive(Debug, Clone)]
struct ParsedWatGlobal {
    id: Option<String>,
    export_name: Option<String>,
    valtype: WatValType,
    init_val: i64,
}

#[derive(Debug, Clone)]
struct ParsedWatData {
    name: String,
    bytes: Vec<u8>,
}

fn parse_func_decl(
    items: &[SExpr],
    func_ordinal: usize,
    module_consts: &BTreeMap<String, i64>,
) -> Result<ParsedWatFunc> {
    let mut pos = 1usize;
    let mut id = None;
    let mut export_name = None;
    let mut params = Vec::new();
    let mut result = None;
    let mut locals = Vec::new();
    let mut consts = module_consts.clone();

    if let Some(SExpr::Atom(a)) = items.get(pos)
        && a.starts_with('$')
    {
        id = Some(a.clone());
        pos = pos.saturating_add(1);
    }

    while let Some(SExpr::List(sub)) = items.get(pos) {
        let Some(tag) = sub.first().and_then(SExpr::as_atom) else {
            break;
        };
        match tag {
            "export" => {
                let Some(SExpr::StringLit(name_bytes)) = sub.get(1) else {
                    bail!(
                        "WAT (export ...) in (func ...) requires a string name"
                    );
                };
                export_name = Some(
                    String::from_utf8(name_bytes.clone())
                        .context("WAT export name must be valid UTF-8")?,
                );
                pos = pos.saturating_add(1);
            }
            "param" => {
                if sub.len() >= 3
                    && let Some(SExpr::Atom(pname)) = sub.get(1)
                    && pname.starts_with('$')
                {
                    ensure!(
                        sub.len() == 3,
                        "Named WAT (param $name <type>) takes exactly one type"
                    );
                    let tname = sub
                        .get(2)
                        .and_then(SExpr::as_atom)
                        .context("Expected type in (param $name <type>)")?;
                    let vt =
                        WatValType::from_name(tname).with_context(|| {
                            format!("Unsupported WAT param type '{tname}'")
                        })?;
                    params.push((Some(pname.clone()), vt));
                } else {
                    for item in sub.iter().skip(1) {
                        let tname = item
                            .as_atom()
                            .context("Expected type atom in (param ...)")?;
                        let vt = WatValType::from_name(tname).with_context(
                            || format!("Unsupported WAT param type '{tname}'"),
                        )?;
                        params.push((None, vt));
                    }
                }
                pos = pos.saturating_add(1);
            }
            "result" => {
                result = parse_result_type_list(sub)?;
                pos = pos.saturating_add(1);
            }
            "local" => {
                if sub.len() >= 3
                    && let Some(SExpr::Atom(lname)) = sub.get(1)
                    && lname.starts_with('$')
                {
                    ensure!(
                        sub.len() == 3,
                        "Named WAT (local $name <type>) takes exactly one type"
                    );
                    let tname = sub
                        .get(2)
                        .and_then(SExpr::as_atom)
                        .context("Expected type in (local $name <type>)")?;
                    let vt =
                        WatValType::from_name(tname).with_context(|| {
                            format!("Unsupported WAT local type '{tname}'")
                        })?;
                    locals.push((Some(lname.clone()), vt));
                } else {
                    for item in sub.iter().skip(1) {
                        let tname = item
                            .as_atom()
                            .context("Expected type atom in (local ...)")?;
                        let vt = WatValType::from_name(tname).with_context(
                            || format!("Unsupported WAT local type '{tname}'"),
                        )?;
                        locals.push((None, vt));
                    }
                }
                pos = pos.saturating_add(1);
            }
            "const" => {
                parse_const_decl(sub, &mut consts)?;
                pos = pos.saturating_add(1);
            }
            _ => break,
        }
    }

    let _ = func_ordinal;
    let body = items
        .get(pos..)
        .context("Invalid function declaration body slice")?
        .to_vec();
    Ok(ParsedWatFunc {
        id,
        export_name,
        contexts: Vec::new(),
        params,
        result,
        locals,
        consts,
        body,
    })
}

fn parse_global_decl(
    items: &[SExpr],
    global_ordinal: usize,
    module_consts: &BTreeMap<String, i64>,
) -> Result<ParsedWatGlobal> {
    let mut pos = 1usize;
    let mut id = None;
    let mut export_name = None;

    if let Some(SExpr::Atom(a)) = items.get(pos)
        && a.starts_with('$')
    {
        id = Some(a.clone());
        pos = pos.saturating_add(1);
    }
    if let Some(SExpr::List(sub)) = items.get(pos)
        && sub.first().and_then(SExpr::as_atom) == Some("export")
    {
        let Some(SExpr::StringLit(name_bytes)) = sub.get(1) else {
            bail!("WAT (export ...) in (global ...) requires a string name");
        };
        export_name = Some(
            String::from_utf8(name_bytes.clone())
                .context("WAT global export name must be valid UTF-8")?,
        );
        pos = pos.saturating_add(1);
    }

    let ty_expr = items.get(pos).context("Missing type in WAT (global ...)")?;
    pos = pos.saturating_add(1);
    let valtype = match ty_expr {
        SExpr::Atom(tname) => {
            WatValType::from_name(tname).with_context(|| {
                format!("Unsupported WAT global type '{tname}'")
            })?
        }
        SExpr::List(sub) => {
            ensure!(
                sub.first().and_then(SExpr::as_atom) == Some("mut")
                    && sub.len() == 2,
                "Expected (mut <type>) in WAT global declaration"
            );
            let tname = sub
                .get(1)
                .and_then(SExpr::as_atom)
                .context("Expected value type inside (mut <type>)")?;
            WatValType::from_name(tname).with_context(|| {
                format!("Unsupported WAT global type '{tname}'")
            })?
        }
        SExpr::StringLit(_) | SExpr::ContextDirective(_) => {
            bail!("Invalid non-type token in WAT (global ...)")
        }
    };

    let init_expr = items
        .get(pos)
        .and_then(SExpr::as_list)
        .context("Expected initializer S-expression (i32.const|i64.const <N>) in WAT (global ...)")?;
    let init_op = init_expr
        .first()
        .and_then(SExpr::as_atom)
        .context("Missing opcode in WAT global initializer")?;
    let init_lit = init_expr
        .get(1)
        .and_then(SExpr::as_atom)
        .context("Missing literal value in WAT global initializer")?;
    let resolved_const = if init_lit.starts_with('$') {
        Some(*module_consts.get(init_lit).with_context(|| {
            format!("Unknown WAT constant '{init_lit}' in global initializer")
        })?)
    } else {
        None
    };
    let init_val = match init_op {
        "i32.const" => {
            if let Some(c) = resolved_const {
                i64::from(i32::try_from(c).with_context(|| {
                    format!("WAT constant '{init_lit}' ({c}) overflows i32")
                })?)
            } else {
                i64::from(parse_wat_i32(init_lit)?)
            }
        }
        "i64.const" => {
            if let Some(c) = resolved_const {
                c
            } else {
                parse_wat_i64(init_lit)?
            }
        }
        other => bail!("Unsupported WAT global initializer opcode '{other}'"),
    };
    let _ = global_ordinal;

    Ok(ParsedWatGlobal {
        id,
        export_name,
        valtype,
        init_val,
    })
}

fn parse_data_decl(
    items: &[SExpr],
    data_ordinal: usize,
) -> Result<ParsedWatData> {
    let mut pos = 1usize;
    let mut name = format!("data_{data_ordinal}");
    if let Some(SExpr::Atom(a)) = items.get(pos)
        && a.starts_with('$')
    {
        name = a.trim_start_matches('$').to_owned();
        pos = pos.saturating_add(1);
    }
    while let Some(SExpr::List(_)) = items.get(pos) {
        pos = pos.saturating_add(1);
    }
    let mut bytes = Vec::new();
    while let Some(SExpr::StringLit(chunk)) = items.get(pos) {
        bytes.extend_from_slice(chunk);
        pos = pos.saturating_add(1);
    }
    Ok(ParsedWatData { name, bytes })
}

pub(super) fn push_identifier_shorthands(
    name: &str,
    type_prefix: &[DcShorthand],
    out: &mut Vec<DcShorthand>,
) {
    out.push(dc_to_sh(DC_BEGIN_IDENTIFIER));
    out.extend_from_slice(type_prefix);
    for ch in name.chars() {
        out.push(DcShorthand::Unicode(u32::from(ch)));
    }
    out.push(dc_to_sh(DC_END_IDENTIFIER));
}

fn validate_memory_decl(items: &[SExpr]) -> Result<()> {
    let mut pos = 1usize;
    if let Some(SExpr::Atom(a)) = items.get(pos)
        && a.starts_with('$')
    {
        pos = pos.saturating_add(1);
    }
    while let Some(SExpr::List(sub)) = items.get(pos) {
        ensure!(
            sub.first().and_then(SExpr::as_atom) == Some("export"),
            "Unsupported list clause inside WAT (memory ...)"
        );
        pos = pos.saturating_add(1);
    }
    if let Some(SExpr::Atom(min_str)) = items.get(pos) {
        let min_pages = parse_wat_u32(min_str)?;
        ensure!(
            min_pages == 1,
            "Dc-WASM modules always instantiate 1 initial 64 KiB page and grow via (memory.grow ...); got (memory {min_pages})"
        );
        pos = pos.saturating_add(1);
        if let Some(SExpr::Atom(max_str)) = items.get(pos) {
            let max_pages = parse_wat_u32(max_str)?;
            ensure!(
                max_pages >= min_pages,
                "WAT (memory {min_pages} {max_pages}) maximum pages must be >= minimum pages"
            );
            pos = pos.saturating_add(1);
        }
    }
    ensure!(
        pos == items.len(),
        "Unexpected trailing tokens in WAT (memory ...) declaration"
    );
    Ok(())
}

#[allow(
    clippy::too_many_arguments,
    reason = "Carries module-level function/global symbol tables and types into routine emission"
)]
fn emit_wasm_routine_shorthands(
    func: &ParsedWatFunc,
    func_indices: &BTreeMap<String, u32>,
    func_symbols: Option<&[String]>,
    func_param_types: &[Vec<WatValType>],
    global_indices: &BTreeMap<String, u32>,
    global_symbols: Option<&[String]>,
    global_types: &[WatValType],
    out: &mut Vec<DcShorthand>,
) -> Result<()> {
    out.push(dc_to_sh(DC_BEGIN_LITERAL));
    out.push(dc_to_sh(DC_BEGIN_TYPE_DEF));
    out.push(dc_to_sh(DC_TYPE_ROUTINE));

    if let Some(ret_vt) = func.result {
        out.push(ret_vt.to_shorthand());
    } else if !func.params.is_empty() {
        out.push(dc_to_sh(DC_OPTIONAL_ABSENT));
    }

    if !func.params.is_empty() {
        out.push(dc_to_sh(DC_BEGIN_LIST));
        out.push(dc_to_sh(DC_TYPE_ANY));
        for (idx, (pname_opt, pvt)) in func.params.iter().enumerate() {
            if idx > 0 {
                out.push(dc_to_sh(DC_LIST_ELEMENT_SEPARATOR));
            }
            let clean_name = pname_opt
                .as_deref()
                .map(|s| s.trim_start_matches('$').to_owned())
                // Reason for fallback: unnamed WAT parameters default to synthetic p{idx} identifier.
                .unwrap_or_else(|| format!("p{idx}"));
            push_identifier_shorthands(&clean_name, &[pvt.to_shorthand()], out);
        }
        out.push(dc_to_sh(DC_END_LIST));
    }

    out.push(dc_to_sh(DC_END_TYPE_DEF));

    if !func.locals.is_empty() {
        out.push(dc_to_sh(DC_BEGIN_LIST));
        out.push(DcShorthand::Short(SHORT_TYPE_META));
        for (idx, (_, lvt)) in func.locals.iter().enumerate() {
            if idx > 0 {
                out.push(dc_to_sh(DC_LIST_ELEMENT_SEPARATOR));
            }
            out.push(lvt.to_shorthand());
        }
        out.push(dc_to_sh(DC_END_LIST));
    }

    let mut local_indices = BTreeMap::new();
    let mut local_types =
        Vec::with_capacity(func.params.len().saturating_add(func.locals.len()));
    let mut next_local = 0u32;
    for (pname_opt, pvt) in &func.params {
        if let Some(pname) = pname_opt {
            local_indices.insert(pname.clone(), next_local);
        }
        local_types.push(*pvt);
        next_local = next_local.saturating_add(1);
    }
    for (lname_opt, lvt) in &func.locals {
        if let Some(lname) = lname_opt {
            local_indices.insert(lname.clone(), next_local);
        }
        local_types.push(*lvt);
        next_local = next_local.saturating_add(1);
    }

    let mut ctx = FuncCompileCtx {
        func_indices: func_indices.clone(),
        func_symbols: func_symbols.map(<[String]>::to_vec),
        func_param_types: func_param_types.to_vec(),
        global_indices: global_indices.clone(),
        global_symbols: global_symbols.map(<[String]>::to_vec),
        global_types: global_types.to_vec(),
        local_indices,
        local_types,
        const_values: func.consts.clone(),
        label_stack: Vec::new(),
    };

    compile_instr_sequence(&func.body, &mut ctx, out)?;
    ensure!(
        ctx.label_stack.is_empty(),
        "Unclosed block/loop/if in WAT function body"
    );

    out.push(dc_to_sh(DC_END_LITERAL));
    Ok(())
}

fn collect_sexpr_block_labels(
    exprs: &[SExpr],
    labels: &mut std::collections::BTreeSet<String>,
) {
    let mut idx = 0usize;
    while let Some(expr) = exprs.get(idx) {
        idx = idx.saturating_add(1);
        match expr {
            SExpr::List(sub) => {
                if let Some(head) = sub.first().and_then(SExpr::as_atom)
                    && matches!(head, "block" | "loop" | "if" | "when")
                    && let Some(SExpr::Atom(lbl)) = sub.get(1)
                    && lbl.starts_with('$')
                {
                    labels.insert(lbl.clone());
                }
                collect_sexpr_block_labels(sub, labels);
            }
            SExpr::Atom(head)
                if matches!(head.as_str(), "block" | "loop" | "if") =>
            {
                if let Some(SExpr::Atom(lbl)) = exprs.get(idx)
                    && lbl.starts_with('$')
                {
                    labels.insert(lbl.clone());
                }
            }
            _ => {}
        }
    }
}

fn collect_sexpr_dollar_refs(
    exprs: &[SExpr],
    local_or_const_or_label: &std::collections::BTreeSet<String>,
    func_by_id: &BTreeMap<String, usize>,
    global_by_id: &BTreeMap<String, usize>,
    ref_funcs: &mut std::collections::BTreeSet<usize>,
    ref_globals: &mut std::collections::BTreeSet<usize>,
) {
    for expr in exprs {
        match expr {
            SExpr::List(sub) => {
                if sub.first().and_then(SExpr::as_atom) == Some("const") {
                    continue;
                }
                collect_sexpr_dollar_refs(
                    sub,
                    local_or_const_or_label,
                    func_by_id,
                    global_by_id,
                    ref_funcs,
                    ref_globals,
                );
            }
            SExpr::Atom(atom) if atom.starts_with('$') => {
                if local_or_const_or_label.contains(atom) {
                    continue;
                }
                if let Some(&f_idx) = func_by_id.get(atom) {
                    ref_funcs.insert(f_idx);
                }
                if let Some(&g_idx) = global_by_id.get(atom) {
                    ref_globals.insert(g_idx);
                }
            }
            _ => {}
        }
    }
}

fn collect_inline_const_names(
    exprs: &[SExpr],
    names: &mut std::collections::BTreeSet<String>,
) {
    for expr in exprs {
        if let SExpr::List(sub) = expr {
            if sub.first().and_then(SExpr::as_atom) == Some("const") {
                if let Some(SExpr::Atom(cname)) = sub.get(1) {
                    names.insert(cname.clone());
                }
            } else {
                collect_inline_const_names(sub, names);
            }
        }
    }
}

fn emit_parsed_wat_module(
    funcs: &[ParsedWatFunc],
    globals: &[ParsedWatGlobal],
    datas: &[ParsedWatData],
) -> Result<Vec<DcShorthand>> {
    let mut func_indices = BTreeMap::new();
    let mut func_param_types = Vec::with_capacity(funcs.len());
    for (idx, f) in funcs.iter().enumerate() {
        if let Some(id) = &f.id {
            func_indices.insert(id.clone(), u32::try_from(idx)?);
        }
        func_param_types.push(f.params.iter().map(|(_, vt)| *vt).collect());
    }
    let mut global_indices = BTreeMap::new();
    let mut global_types = Vec::with_capacity(globals.len());
    for (idx, g) in globals.iter().enumerate() {
        if let Some(id) = &g.id {
            global_indices.insert(id.clone(), u32::try_from(idx)?);
        }
        global_types.push(g.valtype);
    }

    let mut out = Vec::new();
    out.push(dc_to_sh(DC_BEGIN_WASM_PROGRAM));

    // Single-function module with default `"main"` / `"_start"` export and no globals/data segments
    // emits the compact `1927 <wasm_routine> 1928` form.
    if funcs.len() == 1
        && globals.is_empty()
        && datas.is_empty()
        && let Some(only_fn) = funcs.first()
        && matches!(
            // Reason for fallback: unexported single function defaults to "main" export name.
            only_fn.export_name.as_deref().unwrap_or("main"),
            "main" | "_start"
        )
    {
        emit_wasm_routine_shorthands(
            only_fn,
            &func_indices,
            None,
            &func_param_types,
            &global_indices,
            None,
            &global_types,
            &mut out,
        )?;
        out.push(dc_to_sh(DC_END_WASM_PROGRAM));
        return Ok(out);
    }

    // Precompute exact KV member symbol names so multi-member modules emit symbolic
    // `Dc 270 <name> Dc 271` immediates immune to helper/global index shifts.
    let mut seen_global_names = std::collections::BTreeSet::new();
    for d in datas {
        ensure!(
            seen_global_names.insert(d.name.clone()),
            "Duplicate WAT data/global member symbol '{}'",
            d.name
        );
    }
    let mut global_kv_names = Vec::with_capacity(globals.len());
    for (idx, g) in globals.iter().enumerate() {
        let gname = g
            .export_name
            .clone()
            .or_else(|| {
                g.id.as_deref()
                    .map(|s| s.trim_start_matches('$').to_owned())
            })
            // Reason for fallback: unnamed global defaults to synthetic global_{idx} identifier.
            .unwrap_or_else(|| format!("global_{idx}"));
        ensure!(
            seen_global_names.insert(gname.clone()),
            "Duplicate WAT data/global member symbol '{gname}'"
        );
        global_kv_names.push(gname);
    }

    let mut seen_func_names = std::collections::BTreeSet::new();
    let mut func_kv_names = Vec::with_capacity(funcs.len());
    for (idx, f) in funcs.iter().enumerate() {
        let fname = f
            .export_name
            .clone()
            .or_else(|| {
                f.id.as_deref()
                    .map(|s| s.trim_start_matches('$').to_owned())
            })
            // Reason for fallback: unnamed function defaults to main for index 0 or func_{idx}.
            .unwrap_or_else(|| {
                if idx == 0 {
                    "main".to_owned()
                } else {
                    format!("func_{idx}")
                }
            });
        ensure!(
            seen_func_names.insert(fname.clone()),
            "Duplicate WAT function member symbol '{fname}'"
        );
        func_kv_names.push(fname);
    }

    // Multi-member module emits an ordered key-value array (`Dc 559`..`Dc 560`)
    out.push(dc_to_sh(DC_BEGIN_KV_MAP));
    out.push(dc_to_sh(DC_TYPE_ANY));
    out.push(dc_to_sh(DC_TYPE_ANY));

    for d in datas {
        out.push(dc_to_sh(DC_BEGIN_KV_PAIR));
        push_identifier_shorthands(&d.name, &[], &mut out);
        out.push(dc_to_sh(DC_LIST_ELEMENT_SEPARATOR));
        out.extend(encode_binary_data_shorthands(&d.bytes));
        out.push(dc_to_sh(DC_END_KV_PAIR));
    }

    for (g, gname) in globals.iter().zip(global_kv_names.iter()) {
        out.push(dc_to_sh(DC_BEGIN_KV_PAIR));
        push_identifier_shorthands(
            gname,
            &[g.valtype.to_shorthand()],
            &mut out,
        );
        out.push(dc_to_sh(DC_LIST_ELEMENT_SEPARATOR));
        out.extend(encode_i64_dc_shorthands(g.init_val));
        out.push(dc_to_sh(DC_END_KV_PAIR));
    }

    for (f, fname) in funcs.iter().zip(func_kv_names.iter()) {
        out.push(dc_to_sh(DC_BEGIN_KV_PAIR));
        push_identifier_shorthands(fname, &[], &mut out);
        out.push(dc_to_sh(DC_LIST_ELEMENT_SEPARATOR));
        emit_wasm_routine_shorthands(
            f,
            &func_indices,
            Some(&func_kv_names),
            &func_param_types,
            &global_indices,
            Some(&global_kv_names),
            &global_types,
            &mut out,
        )?;
        out.push(dc_to_sh(DC_END_KV_PAIR));
    }

    out.push(dc_to_sh(DC_END_KV_MAP));
    out.push(dc_to_sh(DC_END_WASM_PROGRAM));
    Ok(out)
}

#[allow(
    clippy::too_many_lines,
    reason = "Parses WAT module declarations, optional @context(...) annotations, exports, and transitive helper reachability"
)]
fn compile_wat_entries_inner(
    wat_src: &str,
    preserve_context_directives: bool,
) -> Result<Vec<(Vec<DcShorthand>, Vec<DcShorthand>)>> {
    let tokens = tokenize_wat_inner(wat_src, preserve_context_directives)?;
    let sexprs = parse_sexprs(&tokens)?;
    ensure!(!sexprs.is_empty(), "Empty WAT source");

    let module_items: &[SExpr] = if sexprs.len() == 1
        && let Some(list) = sexprs.first().and_then(SExpr::as_list)
        && list.first().and_then(SExpr::as_atom) == Some("module")
    {
        let start = if list
            .get(1)
            .and_then(SExpr::as_atom)
            .is_some_and(|a| a.starts_with('$'))
        {
            2
        } else {
            1
        };
        list.get(start..)
            .context("Invalid module declaration item slice")?
    } else {
        sexprs.as_slice()
    };

    let has_module_decls = module_items.iter().any(|item| {
        matches!(item, SExpr::ContextDirective(_))
            || item
                .as_list()
                .and_then(|l| l.first())
                .and_then(SExpr::as_atom)
                .is_some_and(|tag| {
                    matches!(
                        tag,
                        "func" | "global" | "data" | "memory" | "export"
                    )
                })
    });

    if !has_module_decls {
        let mut out = Vec::new();
        out.push(dc_to_sh(DC_BEGIN_WASM_PROGRAM));
        let mut ctx = FuncCompileCtx::default();
        compile_instr_sequence(module_items, &mut ctx, &mut out)?;
        ensure!(
            ctx.label_stack.is_empty(),
            "Unclosed block/loop/if in bare WAT instruction stream"
        );
        out.push(dc_to_sh(DC_END_WASM_PROGRAM));
        return Ok(vec![(Vec::new(), out)]);
    }

    let mut funcs = Vec::new();
    let mut globals = Vec::new();
    let mut datas = Vec::new();
    let mut module_consts: BTreeMap<String, i64> = BTreeMap::new();
    let mut pending_func_exports: Vec<(String, String)> = Vec::new();
    let mut pending_global_exports: Vec<(String, String)> = Vec::new();
    let mut pending_contexts: Vec<Vec<DcShorthand>> = Vec::new();

    for item in module_items {
        if let SExpr::ContextDirective(ctx_tokens) = item {
            pending_contexts.push(ctx_tokens.clone());
            continue;
        }
        let list = item
            .as_list()
            .context("Expected top-level S-expression inside WAT module")?;
        let tag = list
            .first()
            .and_then(SExpr::as_atom)
            .context("Expected keyword at start of WAT module member")?;
        if tag != "func" {
            ensure!(
                pending_contexts.is_empty(),
                "`; @context(...)` directive in WAT must immediately precede a `(func ...)` declaration, found `({tag} ...)`"
            );
        }
        match tag {
            "memory" => {
                validate_memory_decl(list)?;
            }
            "const" => {
                parse_const_decl(list, &mut module_consts)?;
            }
            "func" => {
                let mut f = parse_func_decl(list, funcs.len(), &module_consts)?;
                f.contexts = std::mem::take(&mut pending_contexts);
                funcs.push(f);
            }
            "global" => {
                let g = parse_global_decl(list, globals.len(), &module_consts)?;
                globals.push(g);
            }
            "data" => {
                let d = parse_data_decl(list, datas.len())?;
                datas.push(d);
            }
            "export" => {
                let Some(SExpr::StringLit(exp_bytes)) = list.get(1) else {
                    bail!("WAT (export ...) requires an export name string");
                };
                let exp_name = String::from_utf8(exp_bytes.clone())
                    .context("WAT export name must be UTF-8")?;
                let target = list
                    .get(2)
                    .and_then(SExpr::as_list)
                    .context("WAT (export ...) requires target descriptor")?;
                let kind = target
                    .first()
                    .and_then(SExpr::as_atom)
                    .context("WAT (export ...) target descriptor requires an export kind")?;
                let target_ref = target
                    .get(1)
                    .and_then(SExpr::as_atom)
                    .context("WAT (export ...) target descriptor requires an identifier or index")?
                    .to_owned();
                match kind {
                    "func" => pending_func_exports.push((exp_name, target_ref)),
                    "global" => {
                        pending_global_exports.push((exp_name, target_ref));
                    }
                    "memory" => {}
                    other => bail!("Unsupported WAT export kind '{other}'"),
                }
            }
            other => {
                bail!("Unsupported WAT module declaration '({other} ...)'")
            }
        }
    }

    ensure!(
        pending_contexts.is_empty(),
        "Trailing `;; @context(...)` directive at end of WAT module without a following `(func ...)`"
    );

    let mut func_by_id = BTreeMap::new();
    for (idx, f) in funcs.iter().enumerate() {
        if let Some(id) = &f.id {
            func_by_id.insert(id.clone(), idx);
        }
    }
    let mut global_by_id = BTreeMap::new();
    for (idx, g) in globals.iter().enumerate() {
        if let Some(id) = &g.id {
            global_by_id.insert(id.clone(), idx);
        }
    }

    for (exp_name, target_ref) in pending_func_exports {
        let idx = if target_ref.starts_with('$') {
            *func_by_id.get(&target_ref).with_context(|| {
                format!("Unknown exported WAT function '{target_ref}'")
            })?
        } else {
            usize::try_from(parse_wat_u32(&target_ref)?)?
        };
        if let Some(f) = funcs.get_mut(idx) {
            f.export_name = Some(exp_name);
        }
    }
    for (exp_name, target_ref) in pending_global_exports {
        let idx = if target_ref.starts_with('$') {
            *global_by_id.get(&target_ref).with_context(|| {
                format!("Unknown exported WAT global '{target_ref}'")
            })?
        } else {
            usize::try_from(parse_wat_u32(&target_ref)?)?
        };
        if let Some(g) = globals.get_mut(idx) {
            g.export_name = Some(exp_name);
        }
    }

    let has_any_context = funcs.iter().any(|f| !f.contexts.is_empty());
    if !preserve_context_directives || !has_any_context {
        let tokens = emit_parsed_wat_module(&funcs, &globals, &datas)?;
        return Ok(vec![(Vec::new(), tokens)]);
    }

    let mut entries = Vec::new();
    for (entry_idx, entry_fn) in funcs.iter().enumerate() {
        if entry_fn.contexts.is_empty() {
            continue;
        }
        let mut reachable_funcs = std::collections::BTreeSet::new();
        let mut reachable_globals = std::collections::BTreeSet::new();
        let mut worklist = vec![entry_idx];
        reachable_funcs.insert(entry_idx);

        while let Some(cur_idx) = worklist.pop() {
            let Some(cur_fn) = funcs.get(cur_idx) else {
                continue;
            };
            let mut shadowed = std::collections::BTreeSet::new();
            for (pname_opt, _) in &cur_fn.params {
                if let Some(pname) = pname_opt {
                    shadowed.insert(pname.clone());
                }
            }
            for (lname_opt, _) in &cur_fn.locals {
                if let Some(lname) = lname_opt {
                    shadowed.insert(lname.clone());
                }
            }
            for cname in cur_fn.consts.keys() {
                shadowed.insert(cname.clone());
            }
            collect_inline_const_names(&cur_fn.body, &mut shadowed);
            collect_sexpr_block_labels(&cur_fn.body, &mut shadowed);

            let mut direct_funcs = std::collections::BTreeSet::new();
            collect_sexpr_dollar_refs(
                &cur_fn.body,
                &shadowed,
                &func_by_id,
                &global_by_id,
                &mut direct_funcs,
                &mut reachable_globals,
            );
            for f_idx in direct_funcs {
                if reachable_funcs.insert(f_idx) {
                    worklist.push(f_idx);
                }
            }
        }

        let mut sub_funcs = Vec::with_capacity(reachable_funcs.len());
        let mut primary = entry_fn.clone();
        primary.export_name = Some("main".to_owned());
        sub_funcs.push(primary);
        for &helper_idx in &reachable_funcs {
            if helper_idx != entry_idx
                && let Some(helper_fn) = funcs.get(helper_idx)
            {
                sub_funcs.push(helper_fn.clone());
            }
        }

        let mut sub_globals = Vec::with_capacity(reachable_globals.len());
        for &g_idx in &reachable_globals {
            if let Some(g) = globals.get(g_idx) {
                sub_globals.push(g.clone());
            }
        }

        let prog_tokens =
            emit_parsed_wat_module(&sub_funcs, &sub_globals, &datas)?;
        for ctx in &entry_fn.contexts {
            entries.push((ctx.clone(), prog_tokens.clone()));
        }
    }

    Ok(entries)
}

/// Converts WebAssembly Text Format (`.wat`) source into a canonical `.WASM` Document
/// Character shorthand sequence (`Dc 1927 "Begin WASM program"` .. `Dc 1928 "End WASM program"`).
///
/// # Errors
/// Returns an error if the `.wat` source contains syntax errors or unknown instructions/identifiers.
pub fn wat_to_dc_shorthands(wat_src: &str) -> Result<Vec<DcShorthand>> {
    let mut entries = compile_wat_entries_inner(wat_src, false)?;
    entries
        .pop()
        .map(|(_, tokens)| tokens)
        .context("WAT compilation produced zero entries")
}

/// Compiles a staged `.wat` implementation file into one or more `(context_tokens, wasm_tokens)`
/// pairs, splitting `;; @context(...)`-annotated `(func ...)` definitions into self-contained
/// `.WASM` programs (`Dc 1927 "Begin WASM program"` .. `Dc 1928 "End WASM program"`).
///
/// # Errors
/// Returns an error if the `.wat` source contains invalid syntax, directives, or instructions.
pub fn wat_to_staged_dc_entries(
    wat_src: &str,
) -> Result<Vec<(Vec<DcShorthand>, Vec<DcShorthand>)>> {
    compile_wat_entries_inner(wat_src, true)
}

/// Converts WebAssembly Text Format (`.wat`) source into a space-separated Dc shorthand string.
///
/// # Errors
/// Returns an error if [`wat_to_dc_shorthands`] fails.
pub fn wat_to_dc_shorthand_string(wat_src: &str) -> Result<String> {
    let shorthands = wat_to_dc_shorthands(wat_src)?;
    let parts: Vec<String> =
        shorthands.iter().map(ToString::to_string).collect();
    Ok(parts.join(" "))
}

/// Parses a `.dcsh` implementation file (supporting `#` and `;;` line comments and `"..."` UTF-8 strings)
/// into a sequence of [`DcShorthand`]s.
///
/// # Errors
/// Returns an error if any token is not a valid Dc shorthand or string literal.
pub fn parse_dcsh_impl_tokens(src: &str) -> Result<Vec<DcShorthand>> {
    let bytes = src.as_bytes();
    let mut pos = 0usize;
    let mut out = Vec::new();

    while let Some(&b) = bytes.get(pos) {
        if b.is_ascii_whitespace() {
            pos = pos.saturating_add(1);
            continue;
        }
        if b == b'#'
            || (b == b';' && bytes.get(pos.saturating_add(1)) == Some(&b';'))
        {
            while let Some(&ch) = bytes.get(pos) {
                pos = pos.saturating_add(1);
                if ch == b'\n' {
                    break;
                }
            }
            continue;
        }
        if b == b'"' {
            pos = pos.saturating_add(1);
            let start = pos;
            while let Some(&ch) = bytes.get(pos) {
                if ch == b'"' {
                    break;
                }
                pos = pos.saturating_add(1);
            }
            ensure!(
                bytes.get(pos) == Some(&b'"'),
                "Unclosed string literal in .dcsh implementation file"
            );
            let slice = src
                .get(start..pos)
                .context("Invalid UTF-8 in .dcsh string literal")?;
            for c in slice.chars() {
                out.push(DcShorthand::Unicode(u32::from(c)));
            }
            pos = pos.saturating_add(1);
            continue;
        }
        let start = pos;
        while let Some(&ch) = bytes.get(pos) {
            if ch.is_ascii_whitespace() || ch == b'#' || ch == b'"' {
                break;
            }
            pos = pos.saturating_add(1);
        }
        let tok_str = src
            .get(start..pos)
            .context("Invalid token slice in .dcsh implementation file")?;
        let sh = DcShorthand::parse(tok_str).map_err(|e| {
            anyhow!("Invalid DcShorthand '{tok_str}' in .dcsh file: {e}")
        })?;
        out.push(sh);
    }

    ensure!(
        !out.is_empty(),
        ".dcsh implementation file produced zero Dc tokens"
    );
    Ok(out)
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


    #[crate::ctb_test]
    fn test_wat_context_directives_and_helper_reachability() -> Result<()> {
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (global $__heap_ptr (mut i32) (i32.const 256))

              (func $_alloc (param $n i32) (result i32)
                (local $p i32)
                (set $p $__heap_ptr)
                (global.set $__heap_ptr (i32.add $p $n))
                (get $p))

              ;; @context(f208)
              ;; @context(f207)
              (func $i32_u32 (param $a i32) (param $b i32) (result i32)
                (i32.add $a $b))

              ;; @context(2576 275)
              (func $alloc_hdr (result i32)
                (call $_alloc 16)))
        "#;
        let entries = wat_to_staged_dc_entries(wat)?;
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].0, vec![DcShorthand::Format(208)]);
        assert_eq!(entries[1].0, vec![DcShorthand::Format(207)]);
        assert_eq!(entries[0].1, entries[1].1);
        // Single-function entry without helpers/globals emits compact `1927 260 ... 261 1928`.
        assert_eq!(entries[0].1[1], dc_to_sh(DC_BEGIN_LITERAL));

        assert_eq!(
            entries[2].0,
            vec![DcShorthand::Short(2576), DcShorthand::Short(275)]
        );
        // Entry reaching `$_alloc` and `$__heap_ptr` emits `1927 559 ... 560 1928`.
        assert_eq!(entries[2].1[1], dc_to_sh(DC_BEGIN_KV_MAP));
        Ok(())
    }


    #[crate::ctb_test]
    fn test_wat_multi_member_emits_symbolic_call_and_global_targets_immune_to_helper_insertion()
    -> Result<()> {
        let wat_v1 = r#"
            (module
              (memory (export "memory") 1)
              (global $g_acc (mut i32) (i32.const 10))
              (func $helper (param $x i32) (result i32)
                (i32.add $x $g_acc))
              (func (export "main") (param $n i32) (result i32)
                (global.set $g_acc (call $helper $n))
                (return_call $helper (global.get $g_acc))))
        "#;
        let wat_v2 = r#"
            (module
              (memory (export "memory") 1)
              (global $g_extra (mut i32) (i32.const 99))
              (global $g_acc (mut i32) (i32.const 10))
              (func $inserted_before (param $z i32) (result i32)
                (i32.sub $z $g_extra))
              (func $helper (param $x i32) (result i32)
                (i32.add $x $g_acc))
              (func (export "main") (param $n i32) (result i32)
                (global.set $g_acc (call $helper $n))
                (return_call $helper (global.get $g_acc))))
        "#;
        let toks_v1 = wat_to_dc_shorthands(wat_v1)?;
        let toks_v2 = wat_to_dc_shorthands(wat_v2)?;

        // Extract the trailing `(export "main")` `Dc 260..261` routine literal from both modules:
        // despite shifting both `$g_acc` (0 -> 1) and `$helper` (0 -> 1), `main`'s Dc routine is identical!
        let extract_last_routine = |toks: &[DcShorthand]| -> Vec<DcShorthand> {
            let start = toks
                .iter()
                .rposition(|&t| t == dc_to_sh(DC_BEGIN_LITERAL))
                .unwrap();
            let end = toks[start..]
                .iter()
                .position(|&t| t == dc_to_sh(DC_END_LITERAL))
                .unwrap();
            toks[start..=start + end].to_vec()
        };
        let main_v1 = extract_last_routine(&toks_v1);
        let main_v2 = extract_last_routine(&toks_v2);
        assert_eq!(main_v1, main_v2);
        assert!(main_v1.contains(&dc_to_sh(DC_BEGIN_IDENTIFIER)));
        Ok(())
    }
}
