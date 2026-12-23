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

//! Derive expansion for `#[derive(DcMixed)]` tagged enums.

use super::*;

pub(super) fn expand_derive_enum(
    input: &DeriveInput,
    data_enum: &syn::DataEnum,
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
    forgiving_default_impl: &proc_macro2::TokenStream,
) -> syn::Result<proc_macro2::TokenStream> {
    let type_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
            let container_attrs = parse_optional_container_attrs(input)?;
            let mut seen_ids = HashSet::new();
            if let Some(ref ca) = container_attrs {
                if let Some(b) = ca.begin {
                    seen_ids.insert(b);
                }
                if let Some(e) = ca.end {
                    seen_ids.insert(e);
                }
            }
            let mut encode_variants = Vec::new();
            let mut decode_variants = Vec::new();

            for variant in &data_enum.variants {
                let variant_ident = &variant.ident;
                let mut variant_tag = None;
                let mut variant_binary = false;

                for attr in &variant.attrs {
                    if !attr.path().is_ident("dc") {
                        continue;
                    }
                    attr.parse_args_with(|stream: syn::parse::ParseStream| {
                        while !stream.is_empty() {
                            if stream.peek(syn::LitInt) {
                                let lit: syn::LitInt = stream.parse()?;
                                let val: u32 = lit.base10_parse()?;
                                if val > MAX_SHORT_DC {
                                    return Err(syn::Error::new(lit.span(), format!("short Dc {val} exceeds maximum {MAX_SHORT_DC}")));
                                }
                                variant_tag = Some(SHORT_DC_REGION_START.saturating_add(u128::from(val)));
                            } else if stream.peek(syn::Ident) {
                                let ident: syn::Ident = stream.parse()?;
                                if ident == "binary" {
                                    variant_binary = true;
                                } else if stream.peek(syn::Token![=]) {
                                    stream.parse::<syn::Token![=]>()?;
                                    let key = ident.to_string();
                                    match key.as_str() {
                                        "short" | "long" | "unicode" => {
                                            let expr: Expr = stream.parse()?;
                                            variant_tag = Some(parse_dc_expr(&expr)?);
                                        }
                                        "format" => {
                                            let expr: Expr = stream.parse()?;
                                            if let Expr::Lit(ExprLit { lit: Lit::Int(lit_int), .. }) = &expr {
                                                let val: u32 = lit_int.base10_parse()?;
                                                variant_tag = Some(FORMAT_REGION_START.saturating_add(u128::from(val)));
                                            } else {
                                                variant_tag = Some(parse_dc_expr(&expr)?);
                                            }
                                        }
                                        other => return Err(syn::Error::new(ident.span(), format!("Unknown variant attribute key `{other}`"))),
                                    }
                                } else {
                                    variant_tag = Some(parse_shorthand_str(&ident.to_string(), ident.span())?);
                                }
                            } else {
                                return Err(stream.error("Expected shorthand or integer in variant #[dc(...)]"));
                            }

                            if stream.peek(syn::Token![,]) {
                                stream.parse::<syn::Token![,]>()?;
                            }
                        }
                        Ok(())
                    })?;
                }

                let tag_id = variant_tag.ok_or_else(|| {
                    syn::Error::new(
                        variant.span(),
                        format!(
                            "Variant `{}::{}` is missing #[dc(...)] attribute",
                            quote!(#type_name),
                            variant_ident
                        ),
                    )
                })?;

                if !seen_ids.insert(tag_id) {
                    return Err(syn::Error::new(
                        variant.span(),
                        format!(
                            "Duplicate Dc ID {tag_id:#X} on variant `{variant_ident}`"
                        ),
                    ));
                }

                match &variant.fields {
                    Fields::Unit => {
                        encode_variants.push(quote! {
                            Self::#variant_ident => {
                                mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                            }
                        });
                        decode_variants.push(quote! {
                            _t if ctx.tokens_equivalent(_t, #tag_id) => {
                                let remaining = match &variant_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Tagged { args, .. } => args.as_slice(),
                                    #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children.as_slice(),
                                    #crate_root::navigator::DcSyntaxKind::Atom(_) => match children.split_first() {
                                        Some((_, remaining)) => remaining,
                                        None => &[],
                                    },
                                    _ => &[],
                                };
                                ctx.handle_remaining_nodes(remaining)?;
                                Self::#variant_ident
                            },
                        });
                    }
                    Fields::Unnamed(unnamed) => {
                        if variant_binary {
                            if unnamed.unnamed.len() != 1 {
                                return Err(syn::Error::new(
                                    variant.span(),
                                    format!(
                                        "Variant `{variant_ident}` with `binary` attribute must have exactly one unnamed field"
                                    ),
                                ));
                            }
                            let Some(first_field) = unnamed.unnamed.first()
                            else {
                                return Err(syn::Error::new(
                                    variant.span(),
                                    format!(
                                        "Variant `{variant_ident}` with `binary` attribute must have exactly one unnamed field"
                                    ),
                                ));
                            };
                            let ty = &first_field.ty;
                            encode_variants.push(quote! {
                                Self::#variant_ident(f0) => {
                                    mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                    mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(f0))?;
                                }
                            });
                            decode_variants.push(quote! {
                                _t if ctx.tokens_equivalent(_t, #tag_id) => {
                                    let val_id = val_id.ok_or_else(|| #anyhow_path::anyhow!("Empty tagged construct for binary variant `{}` in enum {}", stringify!(#variant_ident), stringify!(#type_name)))?;
                                    let raw_bytes: ::std::borrow::Cow<'_, [u8]> = ctx.decode_transparent(val_id, |ctx, unwrap_id| {
                                        let unwrap_node = ctx.node(unwrap_id)?;
                                        match &unwrap_node.kind {
                                            #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                                ctx.materialize_binary(payload)
                                                    .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))
                                            }
                                            other => #anyhow_path::bail!("Expected Binary node for binary payload in variant {}, found {other:?}", stringify!(#variant_ident)),
                                        }
                                    })?;
                                    let val = <#ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary payload for variant `{}`: {e}", stringify!(#variant_ident)))?;
                                    Self::#variant_ident(val)
                                }
                            });
                        } else if unnamed.unnamed.len() == 1
                            && let Some(first_field) = unnamed.unnamed.first()
                        {
                            let first_ty = &first_field.ty;
                            encode_variants.push(quote! {
                                Self::#variant_ident(f0) => {
                                    mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(f0, mst, context)?;
                                }
                            });
                            decode_variants.push(quote! {
                                _t if ctx.tokens_equivalent(_t, #tag_id) => {
                                    let val_id = val_id.ok_or_else(|| #anyhow_path::anyhow!("Empty tagged construct for variant `{}` in enum {}", stringify!(#variant_ident), stringify!(#type_name)))?;
                                    let val = <#first_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                    Self::#variant_ident(val)
                                }
                            });
                        } else {
                            let field_names: Vec<_> =
                                (0..unnamed.unnamed.len())
                                    .map(|i| {
                                        syn::Ident::new(
                                            &format!("f{i}"),
                                            Span::call_site(),
                                        )
                                    })
                                    .collect();
                            encode_variants.push(quote! {
                                Self::#variant_ident(#(#field_names),*) => {
                                    mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                    #(
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#field_names, mst, context)?;
                                    )*
                                }
                            });
                            let field_decodes: Vec<_> = unnamed.unnamed.iter().enumerate().map(|(i, f)| {
                                let ty = &f.ty;
                                quote! {
                                    {
                                        let field_node_id = field_ids.get(#i).copied().ok_or_else(|| #anyhow_path::anyhow!("Missing tuple field {} for variant {}", #i, stringify!(#variant_ident)))?;
                                        <#ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, field_node_id)?
                                    }
                                }
                            }).collect();
                            decode_variants.push(quote! {
                                _t if ctx.tokens_equivalent(_t, #tag_id) => {
                                    let field_ids = match &variant_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Tagged { args, .. } => args.clone(),
                                        #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children.clone(),
                                        _ => ::std::vec::Vec::new(),
                                    };
                                    Self::#variant_ident(#(#field_decodes),*)
                                }
                            });
                        }
                    }
                    Fields::Named(named) => {
                        let mut field_names = Vec::new();
                        let mut encode_fields = Vec::new();
                        let mut v_field_inits = Vec::new();
                        let mut v_field_arms = Vec::new();
                        let mut v_field_build = Vec::new();
                        let mut variant_seen_ids = HashSet::new();
                        let mut v_has_catchall = false;

                        for f in &named.named {
                            let Some(f_ident) = f.ident.as_ref() else {
                                return Err(syn::Error::new(
                                    f.span(),
                                    "Expected named field",
                                ));
                            };
                            field_names.push(f_ident);
                            let f_ty = &f.ty;
                            let attr = parse_field_attrs(f)?;
                            if attr.via.is_some() {
                                return Err(syn::Error::new(
                                    f.span(),
                                    "via requires a tagged struct field",
                                ));
                            }

                            if attr.skip {
                                v_field_inits.push(quote! {
                                    let #f_ident: #f_ty = ::std::default::Default::default();
                                });
                                v_field_build.push(quote! { #f_ident });
                                continue;
                            }

                            if attr.extra {
                                if v_has_catchall {
                                    return Err(syn::Error::new(
                                        f.span(),
                                        format!(
                                            "Duplicate #[dc(extra)] field `{f_ident}` in variant `{variant_ident}`"
                                        ),
                                    ));
                                }
                                v_has_catchall = true;
                                encode_fields.push(quote! {
                                    for item in #f_ident {
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                                    }
                                });
                                v_field_inits.push(quote! {
                                    let mut #f_ident: #f_ty = ::std::vec::Vec::new();
                                });
                                v_field_arms.push(quote! {
                                    _ => {
                                        let elem = <<#f_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, ch_id)?;
                                        #f_ident.push(elem);
                                    }
                                });
                                v_field_build.push(quote! { #f_ident });
                                continue;
                            }

                            if attr.flatten && !attr.nested.is_empty() {
                                let mut all_field_tags = attr.nested.clone();
                                all_field_tags
                                    .extend(attr.aliases.iter().copied());
                                for &t in &all_field_tags {
                                    if !variant_seen_ids.insert(t) {
                                        return Err(syn::Error::new(
                                            f.span(),
                                            format!(
                                                "Duplicate Dc ID {t:#X} on field `{f_ident}` in variant `{variant_ident}`"
                                            ),
                                        ));
                                    }
                                }

                                if let Some(inner_ty) =
                                    extract_type_from_option(f_ty)
                                {
                                    encode_fields.push(quote! {
                                        if let ::std::option::Option::Some(item) = #f_ident {
                                            let before_len = mst.len();
                                            <#inner_ty as #crate_root::DcMixedFlattened>::encode_flattened_fields(item, mst, context)?;
                                            if mst.len() == before_len {
                                                <#inner_ty as #crate_root::DcMixedFlattened>::encode_empty_flattened_marker(item, mst, context)?;
                                            }
                                        }
                                    });
                                    v_field_inits.push(quote! {
                                        let mut #f_ident: ::std::option::Option<<#inner_ty as #crate_root::DcMixedFlattened>::State> = ::std::option::Option::None;
                                    });
                                    v_field_arms.push(quote! {
                                        _t if [#(#all_field_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                            let state = #f_ident.get_or_insert_with(::std::default::Default::default);
                                            <#inner_ty as #crate_root::DcMixedFlattened>::decode_flattened_field(state, ch_tag, ctx, child_val_id, ch_id)?;
                                        }
                                    });
                                    v_field_build.push(quote! {
                                        #f_ident: match #f_ident {
                                            ::std::option::Option::Some(state) => #crate_root::dc_mixed_serde::finish_flattened_field::<#inner_ty>(state, ctx, stringify!(#f_ident))?,
                                            ::std::option::Option::None => ::std::option::Option::None,
                                        }
                                    });
                                } else {
                                    encode_fields.push(quote! {
                                        <#f_ty as #crate_root::DcMixedFlattened>::encode_flattened_fields(#f_ident, mst, context)?;
                                    });
                                    v_field_inits.push(quote! {
                                        let mut #f_ident: <#f_ty as #crate_root::DcMixedFlattened>::State = ::std::default::Default::default();
                                    });
                                    v_field_arms.push(quote! {
                                        _t if [#(#all_field_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                            <#f_ty as #crate_root::DcMixedFlattened>::decode_flattened_field(&mut #f_ident, ch_tag, ctx, child_val_id, ch_id)?;
                                        }
                                    });
                                    v_field_build.push(quote! {
                                        #f_ident: match #crate_root::dc_mixed_serde::finish_flattened_field::<#f_ty>(#f_ident, ctx, stringify!(#f_ident))? {
                                            Some(value) => value,
                                            None => <#f_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default(),
                                        }
                                    });
                                }
                                continue;
                            }

                            let f_tag = attr.tag.or(attr.nested.first().copied()).or(attr.begin).ok_or_else(|| {
                                syn::Error::new(
                                    f.span(),
                                    format!("Field `{f_ident}` in variant `{variant_ident}` must have #[dc(...)] or #[dc(skip, reason = \"...\")]"),
                                )
                            })?;

                            let is_vec =
                                quote!(#f_ty).to_string().starts_with("Vec");
                            let val_expr = generate_field_value_decoder(
                                &crate_root,
                                &anyhow_path,
                                f_ident,
                                f_ty,
                                &attr,
                                &quote!(child_val_id),
                            )?;
                            let mut all_field_tags = vec![f_tag];
                            if !attr.nested.is_empty() {
                                all_field_tags.clone_from(&attr.nested);
                            }
                            all_field_tags.extend(attr.aliases.iter().copied());
                            for &t in &all_field_tags {
                                if !variant_seen_ids.insert(t) {
                                    return Err(syn::Error::new(
                                        f.span(),
                                        format!(
                                            "Duplicate Dc ID {t:#X} on field `{f_ident}` in variant `{variant_ident}`"
                                        ),
                                    ));
                                }
                            }
                            if is_vec
                                && attr.begin.is_none()
                                && !attr.binary
                                && !attr.checksum
                            {
                                v_field_inits.push(quote! {
                                    let mut #f_ident: #f_ty = ::std::vec::Vec::new();
                                });
                                v_field_arms.push(quote! {
                                    _t if [#(#all_field_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                        let elem = #val_expr;
                                        #f_ident.push(elem);
                                    }
                                });
                                v_field_build.push(quote! { #f_ident });
                            } else {
                                v_field_inits.push(quote! {
                                    let mut #f_ident: ::std::option::Option<#f_ty> = ::std::option::Option::None;
                                });
                                v_field_arms.push(quote! {
                                    _t if [#(#all_field_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                        let val = #val_expr;
                                        if #f_ident.is_none() {
                                            #f_ident = ::std::option::Option::Some(val);
                                        }
                                    }
                                });
                                if extract_type_from_option(f_ty).is_some() {
                                    // Reason for fallback: Missing optional enum fields default to None.
                                    v_field_build.push(quote! { #f_ident: #f_ident.unwrap_or(None) });
                                } else if attr.default {
                                    // Reason for fallback: Missing defaulted enum fields fall back to their Default::default() value.
                                    v_field_build.push(quote! { #f_ident: #f_ident.unwrap_or_default() });
                                } else {
                                    v_field_build.push(quote! {
                                        #f_ident: match #f_ident {
                                            ::std::option::Option::Some(v) => v,
                                            ::std::option::Option::None => {
                                                ctx.handle_unconsumed_or_incomplete(&[], &[stringify!(#f_ident)])?;
                                                <#f_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default()
                                            }
                                        }
                                    });
                                }
                            }

                            let encode_field = if let (
                                Some(b_tag),
                                Some(e_tag),
                            ) = (attr.begin, attr.end)
                            {
                                quote! {
                                    mst.push_char(#crate_root::DcChar::from_u128(#b_tag))?;
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#f_ident, mst, context)?;
                                    mst.push_char(#crate_root::DcChar::from_u128(#e_tag))?;
                                }
                            } else if attr.checksum {
                                if let Some(_inner_ty) =
                                    extract_type_from_option(f_ty)
                                {
                                    let opt_marker = if attr.omit_default {
                                        quote! {}
                                    } else {
                                        quote! { mst.push_char(#crate_root::dc::DC_OPTIONAL_PRESENT)?; }
                                    };
                                    quote! {
                                        if let Some(ref val) = #f_ident {
                                            mst.push_char(#crate_root::DcChar::from_u128(#f_tag))?;
                                            #opt_marker
                                            mst.push_checksum(#crate_root::DcChar::from_format(245), ::std::convert::AsRef::<[u8]>::as_ref(val))?;
                                        }
                                    }
                                } else {
                                    quote! {
                                        mst.push_char(#crate_root::DcChar::from_u128(#f_tag))?;
                                        mst.push_checksum(#crate_root::DcChar::from_format(245), ::std::convert::AsRef::<[u8]>::as_ref(#f_ident))?;
                                    }
                                }
                            } else if attr.binary {
                                if let Some(_inner_ty) =
                                    extract_type_from_option(f_ty)
                                {
                                    let opt_marker = if attr.omit_default {
                                        quote! {}
                                    } else {
                                        quote! { mst.push_char(#crate_root::dc::DC_OPTIONAL_PRESENT)?; }
                                    };
                                    quote! {
                                        if let Some(ref val) = #f_ident {
                                            mst.push_char(#crate_root::DcChar::from_u128(#f_tag))?;
                                            #opt_marker
                                            mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(val))?;
                                        }
                                    }
                                } else {
                                    quote! {
                                        mst.push_char(#crate_root::DcChar::from_u128(#f_tag))?;
                                        mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(#f_ident))?;
                                    }
                                }
                            } else if !attr.nested.is_empty() {
                                if is_vec {
                                    quote! {
                                        for item in #f_ident {
                                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                                        }
                                    }
                                } else if let Some(_inner_ty) =
                                    extract_type_from_option(f_ty)
                                {
                                    quote! {
                                        if let ::std::option::Option::Some(ref item) = #f_ident {
                                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                                        }
                                    }
                                } else {
                                    quote! {
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#f_ident, mst, context)?;
                                    }
                                }
                            } else if extract_type_from_option(f_ty).is_some()
                                && attr.omit_default
                            {
                                quote! {
                                    if let ::std::option::Option::Some(ref val) = #f_ident {
                                        mst.push_char(#crate_root::DcChar::from_u128(#f_tag))?;
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(val, mst, context)?;
                                    }
                                }
                            } else {
                                quote! {
                                    mst.push_char(#crate_root::DcChar::from_u128(#f_tag))?;
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(#f_ident, mst, context)?;
                                }
                            };
                            encode_fields.push(encode_field);
                        }

                        encode_variants.push(quote! {
                            Self::#variant_ident { #(#field_names),* } => {
                                mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                #(#encode_fields)*
                            }
                        });

                        let v_unmatched_arm = if v_has_catchall {
                            None
                        } else {
                            Some(quote! { _ => return Ok(false), })
                        };

                        decode_variants.push(quote! {
                            _t if ctx.tokens_equivalent(_t, #tag_id) => {
                                #(#v_field_inits)*
                                let field_ids: &[#crate_root::NodeId] = match &variant_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Tagged { args, .. } => args.as_slice(),
                                    #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children.as_slice(),
                                    #crate_root::navigator::DcSyntaxKind::Atom(_) => if children.len() > 1 { &children[1..] } else { &[] },
                                    _ => &[],
                                };
                                for &raw_ch_id in field_ids {
                                    let raw_spec = ctx.extract_field_projection_spec(raw_ch_id)?;
                                    let mut empty_tagged = None;
                                    let (spec, field_result) = ctx.decode_field_candidates(raw_spec, |ctx, spec| {
                                        let ch_id = spec.source_node;
                                        let ch_node = ctx.node(ch_id)?;
                                        ctx.current_position = ch_node.span.start;
                                        if let #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } = &ch_node.kind {
                                            if args.is_empty() {
                                                empty_tagged = ::std::option::Option::Some(tag.to_u128());
                                                return Ok(false);
                                            }
                                        }
                                        let child_val_id = spec.value_node;
                                        let unwrap_id = ch_id;
                                        let ch_tag = ctx.canonical_token(#crate_root::DcChar::from_u128(spec.tag)).to_u128();
                                        match ch_tag {
                                            #(#v_field_arms)*
                                            #v_unmatched_arm
                                        }
                                        Ok(true)
                                    })?;
                                    if let ::std::option::Option::Some(empty_tag) = empty_tagged {
                                        if !matches!(field_result, Ok(true)) {
                                            ctx.handle_unconsumed_or_incomplete(
                                                &[format!("Empty tagged field {:#X} in variant `{}` of enum {}", empty_tag, stringify!(#variant_ident), stringify!(#type_name))],
                                                &[],
                                            )?;
                                            continue;
                                        }
                                    }
                                    let ch_tag = ctx.canonical_token(#crate_root::DcChar::from_u128(spec.tag)).to_u128();
                                    match field_result {
                                        Ok(true) => {}
                                        Ok(false) => ctx.handle_unconsumed_or_incomplete(
                                            &[format!("Unknown Dc tag {:#X} in variant `{}` of enum {}", ch_tag, stringify!(#variant_ident), stringify!(#type_name))],
                                            &[],
                                        )?,
                                        Err(error) => ctx.handle_diagnostic(
                                            ctx.policy.malformed_field,
                                            format!("Malformed field {ch_tag:#X} in variant `{}` of enum {}: {error:#}", stringify!(#variant_ident), stringify!(#type_name)),
                                        )?,
                                    }
                                }
                                Self::#variant_ident {
                                    #(#v_field_build),*
                                }
                            }
                        });
                    }
                }
            }

            if let Some(attrs) = container_attrs {
                if let (Some(begin_dc), Some(end_dc)) = (attrs.begin, attrs.end)
                {
                    return Ok(quote! {
                        #forgiving_default_impl
                        #[automatically_derived]
                        impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                            fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                                self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                            }
                            fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                                let _ = context;
                                mst.push_char(#crate_root::DcChar::from_u128(#begin_dc))?;
                                match self {
                                    #(#encode_variants)*
                                }
                                mst.push_char(#crate_root::DcChar::from_u128(#end_dc))?;
                                Ok(())
                            }
                        }

                        #[automatically_derived]
                        impl #impl_generics #crate_root::DcMixedDecode for #type_name #ty_generics #where_clause {
                            fn decode_dc_node(
                                ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                                node_id: #crate_root::NodeId,
                            ) -> #anyhow_path::Result<Self> {
                                ctx.decode_transparent(node_id, |ctx, unwrap_id| {
                                    let node = ctx.node(unwrap_id)?;
                                    let children = match &node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Container { opener, children, .. } => {
                                            if !ctx.tokens_equivalent(opener.to_u128(), #begin_dc) {
                                                #anyhow_path::bail!(
                                                    "Expected opener {:#X} for enum {}, found {:#X}",
                                                    #begin_dc,
                                                    stringify!(#type_name),
                                                    opener.to_u128()
                                                );
                                            }
                                            children
                                        }
                                        other => #anyhow_path::bail!(
                                            "Expected Container for enum {}, found {other:?}",
                                            stringify!(#type_name)
                                        ),
                                    };
                                    let raw_variant_id = children.first().copied().ok_or_else(|| {
                                        #anyhow_path::anyhow!("Empty container for enum {}", stringify!(#type_name))
                                    })?;
                                    ctx.decode_transparent(raw_variant_id, |ctx, variant_id| {
                                        let variant_node = ctx.node(variant_id)?;
                                        let (tag, val_id) = match &variant_node.kind {
                                            #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } => {
                                                (tag.to_u128(), args.first().copied())
                                            }
                                            #crate_root::navigator::DcSyntaxKind::Container { opener, .. } => {
                                                (opener.to_u128(), ::std::option::Option::Some(variant_id))
                                            }
                                            #crate_root::navigator::DcSyntaxKind::Atom(ch) => {
                                                let ch_tag = ch.to_u128();
                                                (ch_tag, ::std::option::Option::Some(variant_id))
                                            }
                                            other => #anyhow_path::bail!(
                                                "Unexpected node {other:?} for variant in enum {}",
                                                stringify!(#type_name)
                                            ),
                                        };
                                        let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(tag)).to_u128();
                                        let res = match tag {
                                            #(#decode_variants)*
                                            other => {
                                                #anyhow_path::bail!(
                                                    "Unexpected Dc tag {:#X} for enum {}",
                                                    other,
                                                    stringify!(#type_name)
                                                );
                                            }
                                        };
                                        Ok(res)
                                    })
                                })
                            }
                        }
                    });
                }
            }

            Ok(quote! {
                #forgiving_default_impl
                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                    fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                        self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                    }
                    fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                        let _ = context;
                        match self {
                            #(#encode_variants)*
                        }
                        Ok(())
                    }
                }

                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedDecode for #type_name #ty_generics #where_clause {
                    fn decode_dc_node(
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        node_id: #crate_root::NodeId,
                    ) -> #anyhow_path::Result<Self> {
                        ctx.decode_transparent(node_id, |ctx, unwrap_id| {
                            let variant_node = ctx.node(unwrap_id)?;
                            let children = variant_node.children();
                            let (tag, val_id) = match &variant_node.kind {
                                #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } => {
                                    (tag.to_u128(), args.first().copied())
                                }
                                #crate_root::navigator::DcSyntaxKind::Container { opener, .. } => {
                                    (opener.to_u128(), ::std::option::Option::Some(unwrap_id))
                                }
                                #crate_root::navigator::DcSyntaxKind::Atom(ch) => {
                                    (ch.to_u128(), ::std::option::Option::Some(unwrap_id))
                                }
                                other => #anyhow_path::bail!(
                                    "Unexpected node {other:?} for enum {}",
                                    stringify!(#type_name)
                                ),
                            };
                            let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(tag)).to_u128();
                            let res = match tag {
                                #(#decode_variants)*
                                other => {
                                    #anyhow_path::bail!(
                                        "Unexpected Dc tag {:#X} for enum {}",
                                        other,
                                        stringify!(#type_name)
                                    );
                                }
                            };
                            Ok(res)
                        })
                    }
                }
            })
}
