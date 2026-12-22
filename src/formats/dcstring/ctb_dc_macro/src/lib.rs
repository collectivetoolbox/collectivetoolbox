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

//! Procedural derive macro for `DcMixed` serialization and deserialization.
//!
//! This macro generates implementations of `DcMixedEncode` and `DcMixedDecode`
//! for Rust structs and enums, integrating them with Collective Toolbox's
//! Document Character (Dc) data model.
//!
//! # Specification and Supported Syntaxes
//!
//! Dc identifiers assigned in `#[dc(...)]` attributes can be specified in several
//! formats:
//!
//! - **Short Dc integer**: `#[dc(401)]` or `#[dc(begin = 490, end = 491)]`.
//!   Maps to `SHORT_DC_REGION_START + N` (global ID range `1_114_112..=2_228_223`).
//! - **Format Dc shorthand**: `#[dc(f315)]`.
//!   Maps to `FORMAT_REGION_START + N` (global ID range `2_228_224..=3_342_335`).
//! - **Long Dc shorthand**: `#[dc(l1114513)]`.
//!   Maps directly to the specified global `u128` Dc identifier.
//! - **Unicode shorthand**: `#[dc(u01a3)]`.
//!   Maps to `UNICODE_REGION_START + hex_val` (global ID range `0..=1_114_111`).
//! - **String literals**: `#[dc("f315")]`, `#[dc("401")]`, etc.
//!
//! Every Dc ID is statically converted to a global `u128` representation and
//! matched via `DcChar::from_u128`. No field mapping is ever done by field name
//! or reflection: all mappings are explicit and stable across schema versions.
//!
//! `#[dc(key_value)]` writes a Dc 559..560 array of Dc 514..515 pairs with explicit
//! `#[dc(key = "...")]` fields. Keys and values have Object type headers;
//! Dc 312 separates each key and value; pairs are adjacent without separators.
//! Deprecated flat Dc 313..314 maps remain readable. Field replacement preserves
//! the source array's framing. All declared keys are required,
//! including fields whose value is an explicitly encoded `Option`.
//! `#[dc(names)]` selects explicit `#[dc(name = "...")]` enum names.
//! Payload variants require boundaries and may use `binary`.
//! `#[dc(nested = <id>, shared = "field-name")]` marks an Arc field as
//! eligible for references to definitions in an explicit shared-value context.
//! Ordinary encoding remains inline. Contextual JSON uses an explicit envelope.
//!
//! # Container Attributes (Structs)
//!
//! Structs deriving `DcMixed` represent bounded compound objects and must define
//! opening and closing boundary Dc characters:
//!
//! - `#[dc(begin = <id>, end = <id>)]` or `#[dc(<begin_id>, <end_id>)]`:
//!   Specifies the container's opening (`begin`) and closing (`end`) delimiter
//!   Dc characters.
//! - `#[dc(begin = <id>, end = <id>, flags)]`: Encodes enabled boolean fields
//!   as a typed Object list of semantic flag Dcs inside the boundaries.
//!
//! During serialization, the macro emits `mst.push_char(begin)`, serializes all
//! active fields, and then emits `mst.push_char(end)`. During deserialization,
//! the macro expects `reader.expect_char(begin)`, loops until `reader.peek_char()`
//! matches `end`, and dispatches fields by their identifying tag.
//!
//! # Field Attributes
//!
//! Each field in a struct must have an explicit `#[dc(...)]` attribute:
//!
//! - `#[dc(<id>)]`: Associates the field with the given Dc character.
//!   - For regular types `T`: encodes `<id>` followed by `val.encode_dc_mixed_to`.
//!   - For `Option<T>`: encodes `<id>` followed by Dc 315 and the inner value
//!     for `Some`, or `<id>` followed by Dc 316 for `None`. Nested options retain
//!     a marker for each level. `omit_default` can omit a default-valued field.
//!   - For `Vec<T>`: repeatedly emits `<id>` followed by each element's encoding.
//! - `#[dc(<id>, default)]`: Tagged field that defaults to `Default::default()`
//!   if not encountered in the serialized stream.
//! - `#[dc(<id>, equivalents = (<semantic_id>, number))]`: Emits Dc 397 with a
//!   typed Object list containing semantic and numeric representations.
//! - `#[dc(<id>, binary)]`: Binary byte payload. Enclosed within Dc binary
//!   delimiter characters (Dc 203..204).
//! - `#[dc(<id>, representation = f524)]`: Encloses a single field value in
//!   Dc 511, the declared format identifier, and Dc 512. An absent optional
//!   field is omitted; a present one wraps its inner value without Dc 315.
//! - `#[dc(<id>, via = Type)]` on struct fields: Converts a value through `Type`
//!   (not supported on flag records or alongside another field codec), using
//!   `TryFrom<&T>` for encoding and `T::try_from(Type)` for decoding. Optional
//!   fields convert their inner value; absent values are omitted.
//! - `#[dc(nested = <end_id>)]`: Multi-level nested child structure ending with
//!   `<end_id>`.
//! - `#[dc(begin = <b_id>, end = <e_id>)]`: Field bounded by explicit delimiters.
//! - `#[dc(skip, reason = "...")]`: Skips serialization and deserialization of
//!   this field. The field is initialized with `Default::default()` on decode.
//!   A descriptive `reason` is required.
//!
//! # Enum Attributes
//!
//! Enums deriving `DcMixed` represent tagged unions or discriminated variants:
//!
//! - `#[dc(<id>)]` on each variant: associates the variant with a specific Dc tag.
//!   - Unit variants (e.g. `#[dc(f315)] AppleSingle`): encodes `<id>`.
//!   - Single-field tuple variants (e.g. `#[dc(401)] Payload(T)`): encodes
//!     `<id>` followed by the inner value's encoding.

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use std::collections::HashSet;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Expr, ExprLit, Fields, Lit, parse_macro_input};

use ctb_storage_minimal::global_graph_layout::{
    FORMAT_REGION_END, FORMAT_REGION_START, SHORT_DC_REGION_START,
};
use ctb_storage_minimal::shorthand::DcShorthand;

const MAX_SHORT_DC: u32 = 1_114_111;

mod expand_compound_struct;
mod expand_enum;
mod expand_flattened_struct;

#[proc_macro_derive(DcMixed, attributes(dc))]
pub fn derive_dc_mixed(input: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(input as DeriveInput);
    let mut encode_only = false;
    input.attrs.retain(|attribute| {
        if attribute.path().is_ident("dc")
            && attribute
                .parse_args::<syn::Ident>()
                .is_ok_and(|flag| flag == "encode_only")
        {
            encode_only = true;
            false
        } else {
            true
        }
    });
    match expand_derive_dc_mixed(&input) {
        Ok(expanded) if encode_only => match syn::parse2::<syn::File>(expanded)
        {
            Ok(mut file) => {
                file.items.retain_mut(|item| {
                    let syn::Item::Impl(implementation) = item else { return false; };
                    let Some((_, path, _)) = &implementation.trait_ else {
                        implementation.items.retain(|item| matches!(item, syn::ImplItem::Fn(method)
                            if method.sig.ident == "encode_fields" || method.sig.ident == "encode_fields_with_context"));
                        return !implementation.items.is_empty();
                    };
                    let Some(segment) = path.segments.last() else { return false; };
                    segment.ident == "DcMixedEncode"
                });
                TokenStream::from(quote! { #file })
            }
            Err(error) => TokenStream::from(error.to_compile_error()),
        },
        Ok(expanded) => TokenStream::from(expanded),
        Err(err) => TokenStream::from(err.to_compile_error()),
    }
}

struct StructDcAttr {
    begin: Option<u128>,
    end: Option<u128>,
    flags: bool,
    binary: bool,
    flatten: bool,
    ignore_unknown: bool,
    try_from: Option<syn::Type>,
    try_into: Option<syn::Type>,
}

#[derive(Clone, Debug)]
enum EquivalentItem {
    Number,
    Dc,
}

struct FieldDcAttr {
    tag: Option<u128>,
    nested: Vec<u128>,
    begin: Option<u128>,
    end: Option<u128>,
    binary: bool,
    checksum: bool,
    skip: bool,
    default: bool,
    omit_default: bool,
    equivalents: Option<Vec<EquivalentItem>>,
    aliases: Vec<u128>,
    flatten: bool,
    shared: Option<syn::LitStr>,
    raw: Option<(syn::Ident, u128)>,
    representation: Option<u128>,
    via: Option<syn::Type>,
    extra: bool,
}

fn extract_type_from_option(ty: &syn::Type) -> Option<&syn::Type> {
    extract_type_from_container(ty, "Option")
}

fn extract_type_from_container<'a>(
    ty: &'a syn::Type,
    name: &str,
) -> Option<&'a syn::Type> {
    if let syn::Type::Path(syn::TypePath { qself: None, path }) = ty {
        if let Some(segment) = path.segments.last() {
            if segment.ident == name {
                if let syn::PathArguments::AngleBracketed(args) =
                    &segment.arguments
                {
                    if let Some(syn::GenericArgument::Type(inner_ty)) =
                        args.args.first()
                    {
                        return Some(inner_ty);
                    }
                }
            }
        }
    }
    None
}

fn parse_shorthand_str(s: &str, span: Span) -> syn::Result<u128> {
    let shorthand = DcShorthand::parse(s).map_err(|e| {
        syn::Error::new(span, format!("Invalid Dc shorthand '{s}': {e}"))
    })?;
    shorthand.to_global_id().map_err(|e| {
        syn::Error::new(span, format!("Unsupported Dc shorthand '{s}': {e}"))
    })
}

fn parse_dc_expr(expr: &Expr) -> syn::Result<u128> {
    match expr {
        Expr::Paren(syn::ExprParen { expr: inner, .. }) => parse_dc_expr(inner),
        Expr::Lit(ExprLit {
            lit: Lit::Int(lit_int),
            ..
        }) => {
            let val: u32 = lit_int.base10_parse()?;
            if val > MAX_SHORT_DC {
                return Err(syn::Error::new(
                    lit_int.span(),
                    format!(
                        "short Dc {val} exceeds maximum short Dc {MAX_SHORT_DC}"
                    ),
                ));
            }
            Ok(SHORT_DC_REGION_START.saturating_add(u128::from(val)))
        }
        Expr::Lit(ExprLit {
            lit: Lit::Str(lit_str),
            ..
        }) => parse_shorthand_str(&lit_str.value(), lit_str.span()),
        Expr::Path(syn::ExprPath { path, .. }) => {
            if let Some(ident) = path.get_ident() {
                parse_shorthand_str(&ident.to_string(), ident.span())
            } else {
                Err(syn::Error::new(
                    expr.span(),
                    "Expected identifier, shorthand, or integer literal",
                ))
            }
        }
        _ => Err(syn::Error::new(
            expr.span(),
            "Expected integer literal, shorthand identifier (e.g. f315, u01a3), or string",
        )),
    }
}

fn parse_optional_container_attrs(
    input: &DeriveInput,
) -> syn::Result<Option<StructDcAttr>> {
    let mut begin = None;
    let mut end = None;
    let mut flags = false;
    let mut binary = false;
    let mut flatten = false;
    let mut ignore_unknown = false;
    let mut try_from = None;
    let mut try_into = None;
    let mut has_dc_attr = false;

    for attr in &input.attrs {
        if !attr.path().is_ident("dc") {
            continue;
        }
        has_dc_attr = true;

        attr.parse_args_with(|stream: syn::parse::ParseStream| {
            while !stream.is_empty() {
                if stream.peek(syn::LitInt) {
                    let lit: syn::LitInt = stream.parse()?;
                    let val: u32 = lit.base10_parse()?;
                    let gid = SHORT_DC_REGION_START.saturating_add(u128::from(val));
                    if begin.is_none() {
                        begin = Some(gid);
                    } else if end.is_none() {
                        end = Some(gid);
                    } else {
                        return Err(syn::Error::new(lit.span(), "Unexpected additional container Dc"));
                    }
                } else if stream.peek(syn::Ident) {
                    let ident: syn::Ident = stream.parse()?;
                    if stream.peek(syn::Token![=]) {
                        stream.parse::<syn::Token![=]>()?;
                        let key = ident.to_string();
                        match key.as_str() {
                            "begin" => {
                                let expr: Expr = stream.parse()?;
                                begin = Some(parse_dc_expr(&expr)?);
                            }
                            "end" => {
                                let expr: Expr = stream.parse()?;
                                end = Some(parse_dc_expr(&expr)?);
                            }
                            "flags" => {
                                let expr: Expr = stream.parse()?;
                                if let Expr::Lit(ExprLit { lit: Lit::Bool(b), .. }) = &expr {
                                    flags = b.value;
                                }
                            }
                            "binary" => {
                                let expr: Expr = stream.parse()?;
                                if let Expr::Lit(ExprLit { lit: Lit::Bool(b), .. }) = &expr {
                                    binary = b.value;
                                }
                            }
                            "flatten" => {
                                let expr: Expr = stream.parse()?;
                                if let Expr::Lit(ExprLit { lit: Lit::Bool(b), .. }) = &expr {
                                    flatten = b.value;
                                }
                            }
                            "ignore_unknown" => {
                                let expr: Expr = stream.parse()?;
                                if let Expr::Lit(ExprLit { lit: Lit::Bool(b), .. }) = &expr {
                                    ignore_unknown = b.value;
                                }
                            }
                            "try_from" => {
                                if stream.peek(syn::LitStr) {
                                    let lit_str: syn::LitStr = stream.parse()?;
                                    let ty: syn::Type = syn::parse_str(&lit_str.value())?;
                                    try_from = Some(ty);
                                } else {
                                    let ty: syn::Type = stream.parse()?;
                                    try_from = Some(ty);
                                }
                            }
                            "try_into" => {
                                if stream.peek(syn::LitStr) {
                                    let lit_str: syn::LitStr = stream.parse()?;
                                    let ty: syn::Type = syn::parse_str(&lit_str.value())?;
                                    try_into = Some(ty);
                                } else {
                                    let ty: syn::Type = stream.parse()?;
                                    try_into = Some(ty);
                                }
                            }
                            other => {
                                return Err(syn::Error::new(
                                    ident.span(),
                                    format!("Unknown container attribute key `{other}`; expected `begin`, `end`, `flags`, `binary`, `flatten`, `ignore_unknown`, `try_from`, or `try_into`"),
                                ));
                            }
                        }
                    } else {
                        let ident_str = ident.to_string();
                        if ident_str == "flags" {
                            flags = true;
                        } else if ident_str == "binary" {
                            binary = true;
                        } else if ident_str == "flatten" {
                            flatten = true;
                        } else if ident_str == "ignore_unknown" {
                            ignore_unknown = true;
                        } else {
                            let gid = parse_shorthand_str(&ident_str, ident.span())?;
                            if begin.is_none() {
                                begin = Some(gid);
                            } else if end.is_none() {
                                end = Some(gid);
                            } else {
                                return Err(syn::Error::new(ident.span(), "Unexpected additional container Dc shorthand"));
                            }
                        }
                    }
                } else {
                    return Err(stream.error("Expected identifier or integer in #[dc(...)]"));
                }

                if stream.peek(syn::Token![,]) {
                    stream.parse::<syn::Token![,]>()?;
                }
            }
            Ok(())
        })?;
    }

    if !has_dc_attr {
        return Ok(None);
    }

    if binary || flatten || try_from.is_some() || try_into.is_some() {
        return Ok(Some(StructDcAttr {
            begin,
            end,
            flags,
            binary,
            flatten,
            ignore_unknown,
            try_from,
            try_into,
        }));
    }

    let begin = begin.ok_or_else(|| {
        syn::Error::new(
            input.span(),
            "Missing `#[dc(begin = ...)]` attribute on compound type.",
        )
    })?;

    let end = end.ok_or_else(|| {
        syn::Error::new(
            input.span(),
            "Missing `#[dc(end = ...)]` attribute on compound type.",
        )
    })?;

    if begin == end {
        return Err(syn::Error::new(
            input.span(),
            format!("Begin and end Dc cannot be identical (both {begin})"),
        ));
    }

    if begin == SHORT_DC_REGION_START.saturating_add(313)
        || end == SHORT_DC_REGION_START.saturating_add(314)
        || begin == SHORT_DC_REGION_START.saturating_add(559)
        || end == SHORT_DC_REGION_START.saturating_add(560)
    {
        return Err(syn::Error::new(
            input.span(),
            "Dc key-value arrays require #[dc(key_value)] with explicit field keys",
        ));
    }

    Ok(Some(StructDcAttr {
        begin: Some(begin),
        end: Some(end),
        flags,
        binary,
        flatten,
        ignore_unknown,
        try_from,
        try_into,
    }))
}

fn parse_struct_attrs(input: &DeriveInput) -> syn::Result<StructDcAttr> {
    let container = parse_optional_container_attrs(input)?;
    container.ok_or_else(|| {
        syn::Error::new(
            input.span(),
            "Missing `#[dc(...)]` attribute on struct. Structs require `#[dc(begin = ..., end = ...)]`, `#[dc(binary)]`, `#[dc(flatten)]`, or `#[dc(try_from = ..., try_into = ...)]`.",
        )
    })
}

fn parse_field_attrs(field: &syn::Field) -> syn::Result<FieldDcAttr> {
    let mut tag = None;
    let mut nested = Vec::new();
    let mut begin = None;
    let mut end = None;
    let mut binary = false;
    let mut checksum = false;
    let mut skip = false;
    let mut skip_has_reason = false;
    let mut default = false;
    let mut omit_default = false;
    let mut equivalents = None;
    let mut aliases = Vec::new();
    let mut flatten = false;
    let mut shared = None;
    let mut raw = None;
    let mut representation = None;
    let mut via = None;
    let mut extra = false;
    let mut has_dc_attr = false;

    for attr in &field.attrs {
        if !attr.path().is_ident("dc") {
            continue;
        }
        has_dc_attr = true;

        attr.parse_args_with(|stream: syn::parse::ParseStream| {
            while !stream.is_empty() {
                if stream.peek(syn::LitInt) {
                    let lit: syn::LitInt = stream.parse()?;
                    let val: u32 = lit.base10_parse()?;
                    if val > MAX_SHORT_DC {
                        return Err(syn::Error::new(
                            lit.span(),
                            format!("short Dc {val} exceeds maximum short Dc {MAX_SHORT_DC}"),
                        ));
                    }
                    tag = Some(SHORT_DC_REGION_START.saturating_add(u128::from(val)));
                } else if stream.peek(syn::Ident) {
                    let ident: syn::Ident = stream.parse()?;
                    if stream.peek(syn::Token![=]) {
                        stream.parse::<syn::Token![=]>()?;
                        let key = ident.to_string();
                        match key.as_str() {
                            "via" => {
                                via = Some(stream.parse::<syn::Type>()?);
                            }
                            "shared" => {
                                shared = Some(stream.parse::<syn::LitStr>()?);
                            }
                            "representation" => {
                                let expr: Expr = stream.parse()?;
                                let format = parse_dc_expr(&expr)?;
                                if !(FORMAT_REGION_START..=FORMAT_REGION_START.saturating_add(u128::from(MAX_SHORT_DC))).contains(&format) {
                                    return Err(syn::Error::new(expr.span(), "representation requires a format identifier"));
                                }
                                representation = Some(format);
                            }
                            "short" => {
                                let expr: Expr = stream.parse()?;
                                tag = Some(parse_dc_expr(&expr)?);
                            }
                            "format" => {
                                let expr: Expr = stream.parse()?;
                                if let Expr::Lit(ExprLit { lit: Lit::Int(lit_int), .. }) = &expr {
                                    let val: u32 = lit_int.base10_parse()?;
                                    if val > MAX_SHORT_DC {
                                        return Err(syn::Error::new(
                                            lit_int.span(),
                                            format!("Format Dc {val} exceeds maximum {MAX_SHORT_DC}"),
                                        ));
                                    }
                                    tag = Some(FORMAT_REGION_START.saturating_add(u128::from(val)));
                                } else {
                                    tag = Some(parse_dc_expr(&expr)?);
                                }
                            }
                            "long" => {
                                let expr: Expr = stream.parse()?;
                                tag = Some(parse_dc_expr(&expr)?);
                            }
                            "unicode" => {
                                let expr: Expr = stream.parse()?;
                                tag = Some(parse_dc_expr(&expr)?);
                            }
                            "begin" => {
                                let expr: Expr = stream.parse()?;
                                begin = Some(parse_dc_expr(&expr)?);
                            }
                            "end" => {
                                let expr: Expr = stream.parse()?;
                                end = Some(parse_dc_expr(&expr)?);
                            }
                            "nested" => {
                                let expr: Expr = stream.parse()?;
                                match expr {
                                    Expr::Array(syn::ExprArray { elems, .. }) => {
                                        for elem in elems {
                                            nested.push(parse_dc_expr(&elem)?);
                                        }
                                    }
                                    Expr::Tuple(syn::ExprTuple { elems, .. }) => {
                                        for elem in elems {
                                            nested.push(parse_dc_expr(&elem)?);
                                        }
                                    }
                                    Expr::Range(syn::ExprRange { start, end, limits, .. }) => {
                                        let start_val = match start.as_deref() {
                                            Some(e) => parse_dc_expr(e)?,
                                            None => return Err(syn::Error::new(ident.span(), "Expected range start")),
                                        };
                                        let end_val = match end.as_deref() {
                                            Some(e) => parse_dc_expr(e)?,
                                            None => return Err(syn::Error::new(ident.span(), "Expected range end")),
                                        };
                                        let is_inclusive = matches!(limits, syn::RangeLimits::Closed(_));
                                        let range_end = if is_inclusive { end_val } else { end_val.saturating_sub(1) };
                                        for v in start_val..=range_end {
                                            nested.push(v);
                                        }
                                    }
                                    _ => {
                                        nested.push(parse_dc_expr(&expr)?);
                                    }
                                }
                            }
                            "equivalents" => {
                                let content;
                                syn::parenthesized!(content in stream);
                                let mut eq_list = Vec::new();
                                while !content.is_empty() {
                                    if content.peek(syn::Ident) {
                                        let item_ident: syn::Ident = content.parse()?;
                                        let item_str = item_ident.to_string();
                                        if item_str == "number" {
                                            eq_list.push(EquivalentItem::Number);
                                        } else {
                                            let _gid = parse_shorthand_str(&item_str, item_ident.span())?;
                                            eq_list.push(EquivalentItem::Dc);
                                        }
                                    } else if content.peek(syn::LitInt) {
                                        let lit: syn::LitInt = content.parse()?;
                                        let _val: u32 = lit.base10_parse()?;
                                        eq_list.push(EquivalentItem::Dc);
                                    } else {
                                        return Err(content.error("Expected `number` or Dc identifier in equivalents"));
                                    }
                                    if content.peek(syn::Token![,]) {
                                        content.parse::<syn::Token![,]>()?;
                                    }
                                }
                                equivalents = Some(eq_list);
                            }
                            "alias" => {
                                let expr: Expr = stream.parse()?;
                                aliases.push(parse_dc_expr(&expr)?);
                            }
                            "raw" => {
                                if stream.peek(syn::token::Paren) {
                                    let content;
                                    syn::parenthesized!(content in stream);
                                    let raw_ident: syn::Ident = content.parse()?;
                                    content.parse::<syn::Token![,]>()?;
                                    let expr: Expr = content.parse()?;
                                    let raw_tag = parse_dc_expr(&expr)?;
                                    raw = Some((raw_ident, raw_tag));
                                } else {
                                    let raw_ident: syn::Ident = stream.parse()?;
                                    raw = Some((raw_ident, SHORT_DC_REGION_START.saturating_add(539)));
                                }
                            }
                            "reason" => {
                                skip_has_reason = true;
                                let _expr: Expr = stream.parse()?;
                            }
                            other => {
                                return Err(syn::Error::new(
                                    ident.span(),
                                    format!("Unknown field attribute key `{other}`"),
                                ));
                            }
                        }
                    } else {
                        let key = ident.to_string();
                        match key.as_str() {
                            "binary" => binary = true,
                            "checksum" => checksum = true,
                            "skip" => skip = true,
                            "default" => default = true,
                            "flatten" => flatten = true,
                            "extra" => extra = true,
                            "omit_default" => {
                                omit_default = true;
                                default = true;
                            }
                            other => {
                                tag = Some(parse_shorthand_str(other, ident.span())?);
                            }
                        }
                    }
                } else {
                    return Err(stream.error("Expected identifier, shorthand, or integer literal in #[dc(...)]"));
                }

                if stream.peek(syn::Token![,]) {
                    stream.parse::<syn::Token![,]>()?;
                }
            }
            Ok(())
        })?;
    }

    let field_name = match &field.ident {
        Some(i) => i.to_string(),
        None => "<unnamed>".to_string(),
    };

    if !has_dc_attr {
        return Err(syn::Error::new(
            field.span(),
            format!(
                "Field `{field_name}` is missing a #[dc(...)] attribute. All serializable fields must have an assigned Dc or explicitly #[dc(skip, reason = \"...\")]."
            ),
        ));
    }

    if skip && !skip_has_reason {
        return Err(syn::Error::new(
            field.span(),
            format!(
                "Field `{field_name}` has #[dc(skip)] without a documented reason. Use #[dc(skip, reason = \"...\")]."
            ),
        ));
    }

    if let Some(name) = &shared {
        // Reason for fallback: a required shared field uses Arc directly, so
        // absence of an Option wrapper is valid rather than an extraction error.
        let value_ty = extract_type_from_option(&field.ty).unwrap_or(&field.ty);
        if name.value().is_empty()
            || extract_type_from_container(value_ty, "Arc").is_none()
            || nested.is_empty()
            || skip
            || binary
            || checksum
            || flatten
            || tag.is_some()
            || begin.is_some()
            || end.is_some()
            || equivalents.is_some()
            || omit_default
        {
            return Err(syn::Error::new(
                field.span(),
                "shared requires a nonempty name and a nested Arc<T> or Option<Arc<T>> field",
            ));
        }
    }

    if representation.is_some()
        && (tag.is_none()
            || !nested.is_empty()
            || begin.is_some()
            || end.is_some()
            || binary
            || checksum
            || flatten
            || skip
            || equivalents.is_some()
            || shared.is_some()
            || raw.is_some())
    {
        return Err(syn::Error::new(
            field.span(),
            "representation requires a tagged value field without another codec",
        ));
    }

    if via.is_some()
        && (tag.is_none()
            || !nested.is_empty()
            || begin.is_some()
            || end.is_some()
            || binary
            || checksum
            || flatten
            || skip
            || equivalents.is_some()
            || shared.is_some()
            || raw.is_some()
            || representation.is_some()
            || extract_type_from_container(&field.ty, "Vec").is_some())
    {
        return Err(syn::Error::new(
            field.span(),
            "via requires a single tagged value field without another codec",
        ));
    }

    if let (Some(b), Some(e)) = (begin, end) {
        if b == e {
            return Err(syn::Error::new(
                field.span(),
                format!(
                    "Begin and end Dc cannot be identical (both {b}) on field `{field_name}`"
                ),
            ));
        }
    }

    if begin == Some(SHORT_DC_REGION_START.saturating_add(313))
        || end == Some(SHORT_DC_REGION_START.saturating_add(314))
        || begin == Some(SHORT_DC_REGION_START.saturating_add(559))
        || end == Some(SHORT_DC_REGION_START.saturating_add(560))
    {
        return Err(syn::Error::new(
            field.span(),
            "Map fields must use their map codec, not an untyped boundary wrapper",
        ));
    }

    if extra
        && (tag.is_some()
            || !nested.is_empty()
            || begin.is_some()
            || end.is_some()
            || binary
            || checksum
            || flatten
            || skip
            || equivalents.is_some()
            || shared.is_some()
            || raw.is_some()
            || representation.is_some()
            || via.is_some()
            || extract_type_from_container(&field.ty, "Vec").is_none())
    {
        return Err(syn::Error::new(
            field.span(),
            "`#[dc(extra)]` requires a `Vec<T>` field without another tag or codec attribute",
        ));
    }

    if !skip
        && !flatten
        && !extra
        && tag.is_none()
        && nested.is_empty()
        && (begin.is_none() || end.is_none())
    {
        return Err(syn::Error::new(
            field.span(),
            format!(
                "Field `{field_name}` must have an assigned Dc ID (e.g. #[dc(401)], #[dc(f315)], #[dc(nested = ...)], #[dc(begin = ..., end = ...)], #[dc(flatten)], #[dc(extra)], or #[dc(skip, reason = \"...\")])"
            ),
        ));
    }

    Ok(FieldDcAttr {
        tag,
        nested,
        begin,
        end,
        binary,
        checksum,
        skip,
        default: default || omit_default,
        omit_default,
        equivalents,
        aliases,
        flatten,
        shared,
        raw,
        representation,
        via,
        extra,
    })
}

fn is_field_skipped_in_forgiving_default(
    field: &syn::Field,
) -> syn::Result<bool> {
    let has_dc_attr = field.attrs.iter().any(|attr| attr.path().is_ident("dc"));
    if !has_dc_attr {
        return Ok(false);
    }
    let has_key = field.attrs.iter().any(|attr| {
        if !attr.path().is_ident("dc") {
            return false;
        }
        let syn::Meta::List(list) = &attr.meta else { return false; };
        list.tokens.clone().into_iter().any(|token| {
            matches!(token, proc_macro2::TokenTree::Ident(ident) if ident == "key")
        })
    });
    if has_key {
        return Ok(false);
    }
    Ok(parse_field_attrs(field)?.skip)
}

fn expand_dc_forgiving_default(
    input: &DeriveInput,
    crate_root: &proc_macro2::TokenStream,
) -> syn::Result<proc_macro2::TokenStream> {
    let type_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    let body = match &input.data {
        Data::Struct(data_struct) => match &data_struct.fields {
            Fields::Named(named) => {
                let mut inits = Vec::new();
                for f in &named.named {
                    let ident = &f.ident;
                    let ty = &f.ty;
                    if is_field_skipped_in_forgiving_default(f)? {
                        inits.push(quote! { #ident: ::std::default::Default::default() });
                    } else {
                        inits.push(quote! { #ident: <#ty as #crate_root::DcForgivingDefault>::dc_forgiving_default() });
                    }
                }
                quote! { Self { #(#inits),* } }
            }
            Fields::Unnamed(unnamed) => {
                let inits = unnamed.unnamed.iter().map(|f| {
                    let ty = &f.ty;
                    quote! { <#ty as #crate_root::DcForgivingDefault>::dc_forgiving_default() }
                });
                quote! { Self(#(#inits),*) }
            }
            Fields::Unit => quote! { Self },
        },
        Data::Enum(data_enum) => {
            let first = data_enum.variants.first().ok_or_else(|| {
                syn::Error::new(
                    input.span(),
                    "Cannot derive DcMixed for empty enum",
                )
            })?;
            let v_ident = &first.ident;
            match &first.fields {
                Fields::Unit => quote! { Self::#v_ident },
                Fields::Unnamed(unnamed) => {
                    let inits = unnamed.unnamed.iter().map(|f| {
                        let ty = &f.ty;
                        quote! { <#ty as #crate_root::DcForgivingDefault>::dc_forgiving_default() }
                    });
                    quote! { Self::#v_ident(#(#inits),*) }
                }
                Fields::Named(named) => {
                    let mut inits = Vec::new();
                    for f in &named.named {
                        let ident = &f.ident;
                        let ty = &f.ty;
                        if is_field_skipped_in_forgiving_default(f)? {
                            inits.push(quote! { #ident: ::std::default::Default::default() });
                        } else {
                            inits.push(quote! { #ident: <#ty as #crate_root::DcForgivingDefault>::dc_forgiving_default() });
                        }
                    }
                    quote! { Self::#v_ident { #(#inits),* } }
                }
            }
        }
        Data::Union(_) => {
            return Err(syn::Error::new(
                input.span(),
                "Unions are not supported by #[derive(DcMixed)]",
            ));
        }
    };
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #crate_root::DcForgivingDefault for #type_name #ty_generics #where_clause {
            fn dc_forgiving_default() -> Self {
                #body
            }
        }
    })
}

fn generate_via_field_encoder(
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
    field_ident: &syn::Ident,
    field_ty: &syn::Type,
    attr: &FieldDcAttr,
) -> proc_macro2::TokenStream {
    let via = &attr.via;
    let id = &attr.tag;
    let encode = quote! {
        let repr = <#via as ::std::convert::TryFrom<_>>::try_from(value)
            .map_err(|error| #anyhow_path::anyhow!("Failed to convert field `{}` for encoding: {error}", stringify!(#field_ident)))?;
        mst.push_char(#crate_root::DcChar::from_u128(#id))?;
        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&repr, mst, context)?;
    };
    if extract_type_from_option(field_ty).is_some() {
        quote! { if let Some(value) = &self.#field_ident { #encode } }
    } else if attr.omit_default {
        quote! {
            if self.#field_ident != <#field_ty as ::std::default::Default>::default() {
                let value = &self.#field_ident;
                #encode
            }
        }
    } else {
        quote! { let value = &self.#field_ident; #encode }
    }
}

fn generate_field_value_decoder(
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
    field_ident: &syn::Ident,
    field_ty: &syn::Type,
    attr: &FieldDcAttr,
    node_id_expr: &proc_macro2::TokenStream,
) -> syn::Result<proc_macro2::TokenStream> {
    let type_str = quote!(#field_ty).to_string();
    let is_vec = type_str.starts_with("Vec <") || type_str.starts_with("Vec<");
    let inner_opt = extract_type_from_option(field_ty);

    if attr.skip {
        return Ok(quote! { ::std::default::Default::default() });
    }

    if let Some(via) = &attr.via {
        let value_ty = if let Some(inner_ty) = inner_opt {
            inner_ty
        } else {
            field_ty
        };
        let decode = quote! {{
            let repr = <#via as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr)?;
            <#value_ty as ::std::convert::TryFrom<#via>>::try_from(repr)
                .map_err(|error| #anyhow_path::anyhow!("Failed to convert decoded field `{}`: {error}", stringify!(#field_ident)))?
        }};
        return Ok(if inner_opt.is_some() {
            quote! { Some(#decode) }
        } else {
            decode
        });
    }

    if let Some(format) = attr.representation {
        if is_vec {
            return Err(syn::Error::new(
                field_ident.span(),
                "representation requires a single value, not a repeated Vec field",
            ));
        }
        return Ok(if let Some(inner_ty) = inner_opt {
            quote! {
                #crate_root::dc_mixed_serde::decode_format_representation::<#inner_ty>(
                    ctx, #node_id_expr, #crate_root::DcChar::from_u128(#format)
                ).map(::std::option::Option::Some)?
            }
        } else {
            quote! {
                #crate_root::dc_mixed_serde::decode_format_representation::<#field_ty>(
                    ctx, #node_id_expr, #crate_root::DcChar::from_u128(#format)
                )?
            }
        });
    }

    if attr.checksum || attr.binary {
        let raw_extract = quote! {
            let raw_bytes: ::std::borrow::Cow<'_, [u8]> = ctx.decode_transparent(#node_id_expr, |ctx, unwrap_id| {
                let unwrap_node = ctx.node(unwrap_id)?;
                match &unwrap_node.kind {
                    #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                        ctx.materialize_binary(payload)
                            .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))
                    }
                    other => #anyhow_path::bail!("Expected Binary node for binary/checksum payload for field `{}`, found {other:?}", stringify!(#field_ident)),
                }
            })?;
        };
        return Ok(if let Some(inner_ty) = inner_opt {
            quote! {
                {
                    #raw_extract
                    let val = <#inner_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary/checksum payload for field `{}`: {e}", stringify!(#field_ident)))?;
                    ::std::option::Option::Some(val)
                }
            }
        } else {
            quote! {
                {
                    #raw_extract
                    <#field_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary/checksum payload for field `{}`: {e}", stringify!(#field_ident)))?
                }
            }
        });
    }

    if attr.equivalents.is_some() {
        return Ok(quote! {
            {
                ctx.decode_transparent(#node_id_expr, |ctx, eq_id| {
                    if ctx.arena.is_number_with_resolver(eq_id, ctx.resolver()) {
                        <#field_ty as #crate_root::dc_mixed_serde::DcMixedNumber>::decode_dc_number(ctx, eq_id)
                    } else {
                        <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, eq_id)
                    }
                })?
            }
        });
    }

    if let (Some(_begin_id), Some(_end_id)) = (attr.begin, attr.end) {
        if is_vec {
            return Ok(quote! {
                {
                    ctx.decode_transparent(#node_id_expr, |ctx, cand_id| {
                        let cnode = ctx.node(cand_id)?;
                        let children = match &cnode.kind {
                            #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children,
                            other => #anyhow_path::bail!("Expected Container for bounded field `{}`, found {other:?}", stringify!(#field_ident)),
                        };
                        if let [single_child] = children.as_slice() {
                            if let Ok(list) = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, *single_child) {
                                return Ok(list);
                            }
                            if let Ok(elem) = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, *single_child) {
                                return Ok(::std::vec![elem]);
                            }
                            let cands = ctx.transparent_candidates(*single_child)?;
                            if cands.len() > 1 {
                                let mut list = ::std::vec::Vec::with_capacity(cands.len());
                                for &cid in &cands {
                                    list.push(<<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, cid)?);
                                }
                                return Ok(list);
                            }
                            Ok(::std::vec![<<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, *single_child)?])
                        } else {
                            let mut list = ::std::vec::Vec::new();
                            for &child_id in children {
                                list.push(<<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, child_id)?);
                            }
                            Ok(list)
                        }
                    })?
                }
            });
        }
        if let Some(inner_ty) = inner_opt {
            return Ok(quote! {
                ::std::option::Option::Some(<#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr)?)
            });
        }
        return Ok(quote! {
            <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr)?
        });
    }

    if is_vec {
        return Ok(quote! {
            <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr)?
        });
    }

    if !attr.nested.is_empty() {
        if let Some(inner_ty) = inner_opt {
            return Ok(quote! {
                match <#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr) {
                    ::std::result::Result::Ok(v) => ::std::option::Option::Some(v),
                    ::std::result::Result::Err(_orig_err) => {
                        match <#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, unwrap_id) {
                            ::std::result::Result::Ok(v) => ::std::option::Option::Some(v),
                            ::std::result::Result::Err(_) => return ::std::result::Result::Err(_orig_err),
                        }
                    }
                }
            });
        }
        return Ok(quote! {
            match <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr) {
                ::std::result::Result::Ok(v) => v,
                ::std::result::Result::Err(_orig_err) => {
                    match <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, unwrap_id) {
                        ::std::result::Result::Ok(v) => v,
                        ::std::result::Result::Err(_) => return ::std::result::Result::Err(_orig_err),
                    }
                }
            }
        });
    }

    if let Some(inner_ty) = inner_opt {
        return Ok(quote! {
            {
                ctx.decode_equivalent(#node_id_expr, |ctx, unwrap_opt| {
                    let unwrap_opt = ctx.unwrap_equivalent_or_self(unwrap_opt)?;
                    let opt_node = ctx.node(unwrap_opt)?;
                    match &opt_node.kind {
                        #crate_root::navigator::DcSyntaxKind::Atom(ch) if ctx.token_fills_role(*ch, #crate_root::DcRole::OptionalAbsent) => ::std::result::Result::Ok(::std::option::Option::None),
                        #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } if ctx.token_fills_role(*tag, #crate_root::DcRole::OptionalPresent) => {
                            let inner_id = args.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Empty optional tagged construct (Dc 315)"))?;
                            ::std::result::Result::Ok(::std::option::Option::Some(<#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, inner_id)?))
                        }
                        #crate_root::navigator::DcSyntaxKind::Container { opener, children, .. } if ctx.token_fills_role(*opener, #crate_root::DcRole::OptionalPresent) => {
                            let inner_id = children.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Empty optional container (Dc 315)"))?;
                            ::std::result::Result::Ok(::std::option::Option::Some(<#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, inner_id)?))
                        }
                        _ => {
                            ::std::result::Result::Ok(::std::option::Option::Some(<#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, unwrap_opt)?))
                        }
                    }
                })?
            }
        });
    }

    Ok(quote! {
        <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, #node_id_expr)?
    })
}

fn expand_named_representation(
    input: &DeriveInput,
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
) -> syn::Result<Option<proc_macro2::TokenStream>> {
    let named_mode = input.attrs.iter().any(|attr| {
        if !attr.path().is_ident("dc") {
            return false;
        }
        let syn::Meta::List(list) = &attr.meta else { return false; };
        list.tokens.clone().into_iter().any(|token| {
            matches!(token, proc_macro2::TokenTree::Ident(ident) if ident == "key_value" || ident == "names")
        })
    });
    if !named_mode {
        return Ok(None);
    }

    let mut key_value = false;
    let mut names = false;
    let mut begin = None;
    let mut end = None;
    for attr in &input.attrs {
        if attr.path().is_ident("dc") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("key_value") {
                    key_value = true;
                } else if meta.path.is_ident("names") {
                    names = true;
                } else if meta.path.is_ident("begin") {
                    begin =
                        Some(parse_dc_expr(&meta.value()?.parse::<Expr>()?)?);
                } else if meta.path.is_ident("end") {
                    end = Some(parse_dc_expr(&meta.value()?.parse::<Expr>()?)?);
                } else {
                    return Err(
                        meta.error("Expected key_value, names, begin, or end")
                    );
                }
                Ok(())
            })?;
        }
    }
    if key_value == names {
        return Err(syn::Error::new(
            input.span(),
            "Choose exactly one of key_value or names",
        ));
    }
    if key_value && (begin.is_some() || end.is_some()) {
        return Err(syn::Error::new(
            input.span(),
            "key_value uses the Dc 559..560 array boundaries",
        ));
    }
    if begin.is_some() != end.is_some() || (begin.is_some() && begin == end) {
        return Err(syn::Error::new(
            input.span(),
            "Supply distinct begin and end boundaries together",
        ));
    }
    if begin == Some(SHORT_DC_REGION_START.saturating_add(313))
        || end == Some(SHORT_DC_REGION_START.saturating_add(314))
        || begin == Some(SHORT_DC_REGION_START.saturating_add(559))
        || end == Some(SHORT_DC_REGION_START.saturating_add(560))
    {
        return Err(syn::Error::new(
            input.span(),
            "Named variants cannot use map boundaries; use key_value on a record",
        ));
    }

    let forgiving_default_impl =
        expand_dc_forgiving_default(input, crate_root)?;
    let type_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    let mut encode_parts = Vec::new();
    let mut decode_parts = Vec::new();
    let mut field_inits = Vec::new();
    let mut construct_fields = Vec::new();
    let mut seen_names = HashSet::new();
    let mut field_encode_parts = Vec::new();
    let (encode_body, decode_body) = match &input.data {
        Data::Struct(data) if key_value => {
            let Fields::Named(fields) = &data.fields else {
                return Err(syn::Error::new(
                    input.span(),
                    "key_value requires named struct fields",
                ));
            };
            for field in &fields.named {
                let field_ident = field.ident.as_ref().ok_or_else(|| {
                    syn::Error::new(field.span(), "Expected named field")
                })?;
                let field_ty = &field.ty;
                let mut key = None;
                for attr in &field.attrs {
                    if attr.path().is_ident("dc") {
                        attr.parse_nested_meta(|meta| {
                            if meta.path.is_ident("key") {
                                key = Some(meta.value()?.parse::<syn::LitStr>()?);
                                Ok(())
                            } else {
                                Err(meta.error("key_value fields require #[dc(key = \"...\")]"))
                            }
                        })?;
                    }
                }
                let key = key.ok_or_else(|| {
                    syn::Error::new(
                        field.span(),
                        "Missing #[dc(key = \"...\")]",
                    )
                })?;
                if !seen_names.insert(key.value()) {
                    return Err(syn::Error::new(
                        key.span(),
                        "Duplicate map key",
                    ));
                }
                encode_parts.push(quote! {
                    encoding.encode_entry_begin_to(mst, true)?;
                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#key, mst, context)?;
                    mst.push_char(#crate_root::dc::DC_LIST_ELEMENT_SEPARATOR)?;
                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                    encoding.encode_entry_end_to(mst)?;
                });
                field_encode_parts.push(quote! {
                    stringify!(#field_ident) => {
                        encoding.encode_entry_begin_to(mst, true)?;
                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#key, mst, context)?;
                        mst.push_char(#crate_root::dc::DC_LIST_ELEMENT_SEPARATOR)?;
                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                        encoding.encode_entry_end_to(mst)?;
                        Ok(())
                    },
                });
                field_inits.push(quote! {
                    let mut #field_ident: ::std::option::Option<#field_ty> = None;
                });
                decode_parts.push(quote! {
                    _k if *_k == #key => {
                        #anyhow_path::ensure!(#field_ident.is_none(), "Duplicate map key {}", #key);
                        #field_ident = Some(<#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?);
                        ctx.annotate_map_field(::std::any::type_name::<Self>(), stringify!(#field_ident), entry_span.clone(), encoding);
                    }
                });
                construct_fields.push(quote! {
                    #field_ident: match #field_ident {
                        ::std::option::Option::Some(v) => v,
                        ::std::option::Option::None => {
                            ctx.handle_unconsumed_or_incomplete(&[], &[#key])?;
                            <#field_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default()
                        }
                    }
                });
            }
            (
                quote! {
                    let encoding = #crate_root::DcKvMapEncoding::Pairs;
                    encoding.encode_header_to(mst)?;
                    #(#encode_parts)*
                    encoding.encode_end_to(mst)?;
                },
                quote! {
                    ctx.decode_transparent(node_id, |ctx, node_id| {
                        let (encoding, entries) = ctx.extract_kv_map_entries(node_id)?;

                        #(#field_inits)*

                        for entry_res in entries {
                            let (k_id, val_id, entry_span, start_pos) = entry_res?;
                            ctx.current_position = start_pos;
                            let key = <#crate_root::DcMstring as #crate_root::DcMixedDecode>::decode_dc_node(ctx, k_id)?;
                            match &key {
                                #(#decode_parts)*
                                _ => {
                                    ctx.handle_unconsumed_or_incomplete(
                                        &[format!("Unknown map key {:?} for {}", key, stringify!(#type_name))],
                                        &[],
                                    )?;
                                }
                            }
                        }
                        Ok(Self { #(#construct_fields),* })
                    })?
                },
            )
        }
        Data::Enum(data) if names => {
            let is_list =
                begin == Some(SHORT_DC_REGION_START.saturating_add(310));
            if is_list && end != Some(SHORT_DC_REGION_START.saturating_add(311))
            {
                return Err(syn::Error::new(
                    input.span(),
                    "Dc 310 lists must end with Dc 311",
                ));
            }
            let list_header = is_list.then(
                || quote! { mst.push_char(#crate_root::dc::DC_TYPE_ANY)?; },
            );
            let payload_separator = is_list.then(|| quote! { mst.push_char(#crate_root::dc::DC_LIST_ELEMENT_SEPARATOR)?; });
            for variant in &data.variants {
                let variant_ident = &variant.ident;
                let mut name = None;
                let mut binary = false;
                for attr in &variant.attrs {
                    if attr.path().is_ident("dc") {
                        attr.parse_nested_meta(|meta| {
                            if meta.path.is_ident("name") {
                                name =
                                    Some(meta.value()?.parse::<syn::LitStr>()?);
                            } else if meta.path.is_ident("binary") {
                                binary = true;
                            } else {
                                return Err(
                                    meta.error("Expected name or binary")
                                );
                            }
                            Ok(())
                        })?;
                    }
                }
                let name = name.ok_or_else(|| {
                    syn::Error::new(
                        variant.span(),
                        "Missing #[dc(name = \"...\")]",
                    )
                })?;
                if !seen_names.insert(name.value()) {
                    return Err(syn::Error::new(
                        name.span(),
                        "Duplicate variant name",
                    ));
                }
                match &variant.fields {
                    Fields::Unit if !binary => {
                        encode_parts.push(quote! { Self::#variant_ident => #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#name, mst, context)?, });
                        decode_parts.push(quote! { _n if *_n == #name => Self::#variant_ident, });
                    }
                    Fields::Unnamed(fields)
                        if fields.unnamed.len() == 1 && begin.is_some() =>
                    {
                        let field =
                            fields.unnamed.first().ok_or_else(|| {
                                syn::Error::new(
                                    variant.span(),
                                    "Missing variant payload",
                                )
                            })?;
                        let field_ty = &field.ty;
                        let (encode_value, decode_value) = if binary {
                            (
                                quote! { mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(value))?; },
                                quote! {
                                   {
                                       let raw_bytes: ::std::borrow::Cow<'_, [u8]> = ctx.decode_transparent(val_id, |ctx, unwrap_id| {
                                           let unwrap_node = ctx.node(unwrap_id)?;
                                           match &unwrap_node.kind {
                                               #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                                   ctx.materialize_binary(payload)
                                                       .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))
                                               }
                                               other => #anyhow_path::bail!("Expected Binary node for variant payload, found {other:?}"),
                                           }
                                       })?;
                                       <#field_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                           .map_err(|error| #anyhow_path::anyhow!("Invalid binary variant payload: {error}"))?
                                   }
                                },
                            )
                        } else {
                            (
                                quote! { #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(value, mst, context)?; },
                                quote! { <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)? },
                            )
                        };
                        encode_parts.push(quote! {
                            Self::#variant_ident(value) => {
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#name, mst, context)?;
                                #payload_separator
                                #encode_value
                            }
                        });
                        decode_parts.push(quote! { _n if *_n == #name => {
                            Self::#variant_ident(#decode_value)
                        }, });
                    }
                    _ => {
                        return Err(syn::Error::new(
                            variant.span(),
                            "names supports unit variants or single-payload variants with container boundaries",
                        ));
                    }
                }
            }
            let encode_begin = begin.map(|id| quote! { mst.push_char(#crate_root::DcChar::from_u128(#id))?; });
            let encode_end = end.map(|id| quote! { mst.push_char(#crate_root::DcChar::from_u128(#id))?; });
            let decode_body = if begin.is_some() {
                quote! {
                    ctx.decode_transparent(node_id, |ctx, node_id| {
                        let node = ctx.node(node_id)?;
                        let children = match &node.kind {
                            #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children,
                            other => #anyhow_path::bail!("Expected Container for names enum, found {other:?}"),
                        };
                        let filtered_children: ::std::vec::Vec<#crate_root::NodeId> = children
                            .iter()
                            .copied()
                            .filter(|&id| {
                                if let Ok(n) = ctx.node(id) {
                                    !matches!(n.kind, #crate_root::navigator::DcSyntaxKind::Atom(ch) if ctx.token_fills_role(ch, #crate_root::DcRole::TypeAny) || ctx.token_fills_role(ch, #crate_root::DcRole::ListElementSeparator))
                                } else {
                                    true
                                }
                            })
                            .collect();
                        let name_id = filtered_children.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Missing variant name"))?;
                        let name = <#crate_root::DcMstring as #crate_root::DcMixedDecode>::decode_dc_node(ctx, name_id)?;
                        // Reason for fallback: Unit variants in named enums do not have a separate value node; fall back to name_id.
                        let val_id = filtered_children.get(1).copied().unwrap_or(name_id);
                        let value = match &name {
                            #(#decode_parts)*
                            _ => #anyhow_path::bail!("Unknown variant {:?} for {}", name, stringify!(#type_name)),
                        };
                        Ok(value)
                    })?
                }
            } else {
                quote! {
                    let name = <#crate_root::DcMstring as #crate_root::DcMixedDecode>::decode_dc_node(ctx, node_id)?;
                    let val_id = node_id;
                    let value = match &name {
                        #(#decode_parts)*
                        _ => #anyhow_path::bail!("Unknown variant {:?} for {}", name, stringify!(#type_name)),
                    };
                    value
                }
            };
            (
                quote! {
                    #encode_begin
                    #list_header
                    match self { #(#encode_parts)* }
                    #encode_end
                },
                decode_body,
            )
        }
        _ => {
            return Err(syn::Error::new(
                input.span(),
                "key_value requires a struct; names requires an enum",
            ));
        }
    };
    let field_impl = if key_value {
        Some(quote! {
            #[automatically_derived]
            impl #impl_generics #crate_root::DcMixedFields for #type_name #ty_generics #where_clause {
                fn dc_field_owner() -> &'static str { ::std::any::type_name::<Self>() }

                fn encode_dc_field_to(&self, field: &str, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                    self.encode_dc_map_field_to(field, mst, #crate_root::DcKvMapEncoding::Pairs)
                }

                fn encode_dc_map_field_to(&self, field: &str, mst: &mut #crate_root::DcWriter<'_>, encoding: #crate_root::DcKvMapEncoding) -> #anyhow_path::Result<()> {
                    let context = &#crate_root::SharedValueContext::default();
                    match field {
                        #(#field_encode_parts)*
                        _ => #anyhow_path::bail!("Unknown field {:?} for {}", field, stringify!(#type_name)),
                    }
                }
            }
        })
    } else {
        None
    };
    let enter_record = key_value.then(|| quote! { ctx.enter_record(); });
    let leave_record = key_value.then(|| quote! { ctx.leave_record(); });
    Ok(Some(quote! {
        #forgiving_default_impl
        #field_impl
        #[automatically_derived]
        impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
            fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
            }
            fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                let _ = context;
                #encode_body
                Ok(())
            }
        }
        #[automatically_derived]
        impl #impl_generics #crate_root::DcMixedDecode for #type_name #ty_generics #where_clause {
            fn decode_dc_node(
                ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                node_id: #crate_root::NodeId,
            ) -> #anyhow_path::Result<Self> {
                #enter_record
                let result = (|| Ok({ #decode_body }))();
                #leave_record
                result
            }
        }
    }))
}

fn expand_derive_dc_mixed(
    input: &DeriveInput,
) -> syn::Result<proc_macro2::TokenStream> {
    let crate_root = if std::env::var("CARGO_PKG_NAME").as_deref()
        == Ok("ctb-formats-dcstring")
    {
        quote!(crate)
    } else {
        quote!(::ctb_formats_dcstring)
    };
    let anyhow_path = quote!(::ctb_utilities::anyhow);

    if let Some(expanded) =
        expand_named_representation(input, &crate_root, &anyhow_path)?
    {
        return Ok(expanded);
    }

    if let Some(expanded) =
        expand_flattened_struct::expand_try_from_container(input, &crate_root, &anyhow_path)?
    {
        return Ok(expanded);
    }

    let forgiving_default_impl =
        expand_dc_forgiving_default(input, &crate_root)?;

    match &input.data {
        Data::Struct(data_struct) => {
            if let Some(expanded) = expand_flattened_struct::expand_binary_or_flattened_struct(
                input,
                data_struct,
                &crate_root,
                &anyhow_path,
                &forgiving_default_impl,
            )? {
                return Ok(expanded);
            }
            expand_compound_struct::expand_bounded_struct(
                input,
                data_struct,
                &crate_root,
                &anyhow_path,
                &forgiving_default_impl,
            )
        }
        Data::Enum(data_enum) => expand_enum::expand_derive_enum(
            input,
            data_enum,
            &crate_root,
            &anyhow_path,
            &forgiving_default_impl,
        ),
        Data::Union(_) => Err(syn::Error::new(
            input.span(),
            "Unions are not supported by #[derive(DcMixed)]",
        )),
    }
}

#[cfg(test)]
#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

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
    fn test_rejects_duplicate_and_ambiguous_derive_mappings() {
        // 1. Duplicate primary tag in compound struct
        let dup_tag: DeriveInput = syn::parse_quote! {
            #[dc(begin = 317, end = 318)]
            struct DupTag {
                #[dc(short = 326)]
                a: u64,
                #[dc(short = 326)]
                b: u64,
            }
        };
        expand_derive_dc_mixed(&dup_tag).unwrap_err();

        // 2. Alias colliding with primary tag in compound struct
        let dup_alias: DeriveInput = syn::parse_quote! {
            #[dc(begin = 317, end = 318)]
            struct DupAlias {
                #[dc(short = 326)]
                a: u64,
                #[dc(short = 327, alias = 326)]
                b: u64,
            }
        };
        expand_derive_dc_mixed(&dup_alias).unwrap_err();

        // 3. Flattened nested tag colliding with another field's tag in compound struct
        let dup_flattened_nested: DeriveInput = syn::parse_quote! {
            #[dc(begin = 317, end = 318)]
            struct DupFlattenedNested {
                #[dc(short = 326)]
                a: u64,
                #[dc(flatten, nested = 326)]
                b: Inner,
            }
        };
        expand_derive_dc_mixed(&dup_flattened_nested).unwrap_err();

        // 4. Multiple catchall flattened fields in compound struct
        let dup_catchall: DeriveInput = syn::parse_quote! {
            #[dc(begin = 317, end = 318)]
            struct DupCatchall {
                #[dc(flatten)]
                a: InnerA,
                #[dc(flatten)]
                b: InnerB,
            }
        };
        expand_derive_dc_mixed(&dup_catchall).unwrap_err();

        // 5. Duplicate tag or alias in #[dc(flatten)] struct
        let dup_in_flat: DeriveInput = syn::parse_quote! {
            #[dc(flatten)]
            struct DupInFlat {
                #[dc(short = 326)]
                a: u64,
                #[dc(short = 327, alias = 326)]
                b: u64,
            }
        };
        expand_derive_dc_mixed(&dup_in_flat).unwrap_err();

        // 6. Multiple catchall fields in #[dc(flatten)] struct
        let dup_flat_catchall: DeriveInput = syn::parse_quote! {
            #[dc(flatten)]
            struct DupFlatCatchall {
                #[dc(flatten)]
                a: InnerA,
                #[dc(flatten)]
                b: InnerB,
            }
        };
        expand_derive_dc_mixed(&dup_flat_catchall).unwrap_err();

        // 7. Duplicate flag or alias in #[dc(flags)] struct
        let dup_flag: DeriveInput = syn::parse_quote! {
            #[dc(begin = 388, end = 389, flags)]
            struct DupFlag {
                #[dc(short = 422)]
                read_only: bool,
                #[dc(short = 423, alias = 422)]
                reparse: bool,
            }
        };
        expand_derive_dc_mixed(&dup_flag).unwrap_err();

        // 8. Duplicate field tag or alias inside enum struct variant
        let dup_enum_field: DeriveInput = syn::parse_quote! {
            enum DupEnumField {
                #[dc(short = 331)]
                VariantA {
                    #[dc(short = 326)]
                    x: u64,
                    #[dc(short = 327, alias = 326)]
                    y: u64,
                },
            }
        };
        expand_derive_dc_mixed(&dup_enum_field).unwrap_err();

        // 9. Duplicate key in key_value struct and duplicate name in names enum
        let dup_kv: DeriveInput = syn::parse_quote! {
            #[dc(key_value)]
            struct DupKv {
                #[dc(key = "alpha")]
                a: u64,
                #[dc(key = "alpha")]
                b: u64,
            }
        };
        expand_derive_dc_mixed(&dup_kv).unwrap_err();

        let dup_names: DeriveInput = syn::parse_quote! {
            #[dc(names)]
            enum DupNames {
                #[dc(name = "first")]
                A,
                #[dc(name = "first")]
                B,
            }
        };
        expand_derive_dc_mixed(&dup_names).unwrap_err();
    }
}
