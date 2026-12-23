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

//! Derive expansion for bounded `#[dc(begin = ..., end = ...)]` and `flags` compound structs.

use super::*;

pub(super) fn expand_bounded_struct(
    input: &DeriveInput,
    data_struct: &syn::DataStruct,
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
    forgiving_default_impl: &proc_macro2::TokenStream,
) -> syn::Result<proc_macro2::TokenStream> {
    let type_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    let struct_attrs = parse_struct_attrs(input)?;
    let Fields::Named(named) = &data_struct.fields else {
        return Err(syn::Error::new(
            input.span(),
            "#[derive(DcMixed)] currently only supports structs with named fields",
        ));
    };
    let fields = &named.named;
            let begin_dc = struct_attrs.begin.ok_or_else(|| {
                syn::Error::new(
                    input.span(),
                    "Compound struct missing begin Dc",
                )
            })?;
            let end_dc = struct_attrs.end.ok_or_else(|| {
                syn::Error::new(input.span(), "Compound struct missing end Dc")
            })?;

            if struct_attrs.flags {
                let mut encode_flag_fields = Vec::new();
                let mut decode_flag_arms = Vec::new();
                let mut check_any_flags = Vec::new();
                let mut seen_ids = HashSet::new();
                seen_ids.insert(begin_dc);
                seen_ids.insert(end_dc);

                for field in fields {
                    let Some(field_ident) = field.ident.as_ref() else {
                        return Err(syn::Error::new(
                            field.span(),
                            "Expected named field in flag struct",
                        ));
                    };
                    let attr = parse_field_attrs(field)?;
                    if attr.via.is_some() {
                        return Err(syn::Error::new(
                            field.span(),
                            "via is not supported on flag records",
                        ));
                    }
                    if attr.skip {
                        continue;
                    }
                    let id = attr.tag.ok_or_else(|| {
                        syn::Error::new(
                            field.span(),
                            format!("Field `{field_ident}` in flag struct must have an assigned Dc tag"),
                        )
                    })?;
                    if !seen_ids.insert(id) {
                        return Err(syn::Error::new(
                            field.span(),
                            format!(
                                "Duplicate Dc ID {id:#X} on field `{field_ident}`"
                            ),
                        ));
                    }
                    for &alias in &attr.aliases {
                        if !seen_ids.insert(alias) {
                            return Err(syn::Error::new(
                                field.span(),
                                format!(
                                    "Duplicate Dc ID {alias:#X} on field `{field_ident}`"
                                ),
                            ));
                        }
                    }
                    let mut match_tags = vec![id];
                    if id >= SHORT_DC_REGION_START {
                        match_tags
                            .push(id.saturating_sub(SHORT_DC_REGION_START));
                    }
                    match_tags.extend(attr.aliases.iter().copied());

                    encode_flag_fields.push(quote! {
                        if self.#field_ident {
                            if !first {
                                mst.push_char(#crate_root::dc::DC_LIST_ELEMENT_SEPARATOR)?;
                            }
                            first = false;
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                        }
                    });

                    check_any_flags.push(quote! {
                        if self.#field_ident {
                            any_flags = true;
                        }
                    });

                    decode_flag_arms.push(quote! {
                        _t if [#(#match_tags),*].iter().any(|&expected| _t == expected || ctx.tokens_equivalent(_t, expected)) => {
                            self.#field_ident = true;
                            Ok(true)
                        }
                    });
                }

                return Ok(quote! {
                    #forgiving_default_impl
                    #[automatically_derived]
                    impl #impl_generics #crate_root::DcMixedFields for #type_name #ty_generics #where_clause {
                        fn dc_field_owner() -> &'static str { ::std::any::type_name::<Self>() }
                        fn encode_dc_field_to(&self, field: &str, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                            let _ = (field, mst);
                            #anyhow_path::bail!("Field encoding not supported for flag struct {}", stringify!(#type_name))
                        }
                    }

                    #[automatically_derived]
                    impl #impl_generics #type_name #ty_generics #where_clause {
                        /// Encodes the fields of this flag struct without boundary delimiters.
                        #[allow(dead_code)]
                        pub fn encode_fields(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                            self.encode_fields_with_context(mst, &#crate_root::SharedValueContext::default())
                        }

                        pub fn encode_fields_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, _context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                            let mut any_flags = false;
                            #(#check_any_flags)*
                            if any_flags {
                                mst.push_char(#crate_root::dc::DC_BEGIN_LIST)?;
                                mst.push_char(#crate_root::dc::DC_TYPE_ANY)?;
                                let mut first = true;
                                #(#encode_flag_fields)*
                                let _ = first;
                                mst.push_char(#crate_root::dc::DC_END_LIST)?;
                            }
                            Ok(())
                        }

                        /// Decodes a single flag corresponding to `tag`.
                        /// Returns true if the tag belonged to this struct and was consumed.
                        #[allow(dead_code)]
                        pub fn decode_field(
                            &mut self,
                            tag: impl Into<u128>,
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            node_id: #crate_root::NodeId,
                        ) -> #anyhow_path::Result<bool> {
                            let _ = node_id;
                            let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(tag.into())).to_u128();
                            match tag {
                                #(#decode_flag_arms)*
                                _ => Ok(false),
                            }
                        }
                    }

                    #[automatically_derived]
                    impl #impl_generics #crate_root::DcMixedFlattened for #type_name #ty_generics #where_clause {
                        type State = ::std::option::Option<Self>;

                        fn encode_flattened_fields(
                            &self,
                            mst: &mut #crate_root::DcWriter<'_>,
                            context: &#crate_root::SharedValueContext,
                        ) -> #anyhow_path::Result<()> {
                            self.encode_fields_with_context(mst, context)
                        }

                        fn decode_flattened_field(
                            state: &mut Self::State,
                            tag: u128,
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            val_id: #crate_root::NodeId,
                            _source_node: #crate_root::NodeId,
                        ) -> #anyhow_path::Result<bool> {
                            let instance = state.get_or_insert_with(<Self as ::std::default::Default>::default);
                            instance.decode_field(tag, ctx, val_id)
                        }

                        fn finish_flattened(
                            state: Self::State,
                            _ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        ) -> #anyhow_path::Result<Self> {
                            // Reason for fallback: when no fields belonging to the flattened struct are encountered in the Dc stream, state is None and we fall back to the default struct value.
                            Ok(state.unwrap_or_default())
                        }
                    }

                    #[automatically_derived]
                    impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                        fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                            self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                        }
                        fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                            let _ = context;
                            mst.push_char(#crate_root::DcChar::from_u128(#begin_dc))?;
                            self.encode_fields_with_context(mst, context)?;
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
                                let unwrap_node = ctx.node(unwrap_id)?;
                                let (opener, closer, children) = match &unwrap_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Container { opener, closer, children, .. } => (*opener, *closer, children),
                                    other => #anyhow_path::bail!("Expected Container for flag struct {}, found {other:?}", stringify!(#type_name)),
                                };
                                if !ctx.tokens_equivalent(opener.to_u128(), #begin_dc) || !ctx.tokens_equivalent(closer.to_u128(), #end_dc) {
                                    #anyhow_path::bail!("Container delimiters mismatch for flag struct {}: expected {:#X}..{:#X}, found {opener}..{closer}", stringify!(#type_name), #begin_dc, #end_dc);
                                }
                                let mut result = Self::default();
                                if children.is_empty() {
                                    return Ok(result);
                                }
                                if ctx.policy.is_strict() {
                                    if children.len() != 1 {
                                        #anyhow_path::bail!("Flag struct {} requires a single list container in strict mode", stringify!(#type_name));
                                    }
                                    let list_id = children[0];
                                    let list_node = ctx.node(list_id)?;
                                     let list_children = match &list_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Container { opener, children: lc, .. } if ctx.token_fills_role(*opener, #crate_root::syntax::DcRole::BeginList) => lc,
                                        _ => #anyhow_path::bail!("Flag struct {} missing list container (Dc 310)", stringify!(#type_name)),
                                    };
                                    let mut iter = list_children.iter().copied();
                                    let first_id = iter.next().ok_or_else(|| #anyhow_path::anyhow!("Empty list in flag struct {}", stringify!(#type_name)))?;
                                    let first_node = ctx.node(first_id)?;
                                    match &first_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Atom(ch) if ctx.token_fills_role(*ch, #crate_root::syntax::DcRole::TypeAny) => {}
                                        _ => #anyhow_path::bail!("Flag list container missing leading element separator (Dc 275)"),
                                    }
                                    let mut expecting_separator = false;
                                    for item_id in iter {
                                        let item_node = ctx.node(item_id)?;
                                        if expecting_separator {
                                            match &item_node.kind {
                                                #crate_root::navigator::DcSyntaxKind::Atom(ch) if ctx.token_fills_role(*ch, #crate_root::syntax::DcRole::ListElementSeparator) => {
                                                    expecting_separator = false;
                                                    continue;
                                                }
                                                _ => #anyhow_path::bail!("Missing list element separator (Dc 312) in flag struct {}", stringify!(#type_name)),
                                            }
                                        }
                                        let tag = match &item_node.kind {
                                            #crate_root::navigator::DcSyntaxKind::Atom(ch) => ch.to_u128(),
                                            #crate_root::navigator::DcSyntaxKind::Tagged { tag, .. } => tag.to_u128(),
                                            other => #anyhow_path::bail!("Unexpected syntax node in strict flag list: {other:?}"),
                                        };
                                        let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(tag)).to_u128();
                                        let matched = result.decode_field(tag, ctx, item_id)?;
                                        if !matched {
                                            ctx.handle_unconsumed_or_incomplete(
                                                &[format!("Unknown flag Dc {tag:#X} in strict flag struct {}", stringify!(#type_name))],
                                                &[],
                                            )?;
                                        }
                                        expecting_separator = true;
                                    }
                                    if !expecting_separator && list_children.len() > 1 {
                                        #anyhow_path::bail!("Trailing separator or malformed structure in strict flag list");
                                    }
                                } else {
                                    let flag_items = #crate_root::dc_mixed_serde::extract_flag_nodes(ctx, unwrap_id)?;
                                    for (tag, item_id) in flag_items {
                                        let matched = result.decode_field(tag, ctx, item_id)?;
                                        if !matched {
                                            ctx.handle_unconsumed_or_incomplete(
                                                &[format!("Unknown flag Dc {tag:#X} for {}", stringify!(#type_name))],
                                                &[],
                                            )?;
                                        }
                                    }
                                }
                                Ok(result)
                            })
                        }
                    }
                });
            }

            let mut seen_ids = HashSet::new();
            seen_ids.insert(begin_dc);
            seen_ids.insert(end_dc);

            let mut encode_fields = Vec::new();
            let mut field_inits = Vec::new();
            let mut decode_arms = Vec::new();
            let mut decode_field_arms = Vec::new();
            let mut field_validations = Vec::new();
            let mut construct_fields = Vec::new();
            let mut field_name_arms = Vec::new();
            let mut field_encode_arms = Vec::new();
            let mut has_catchall_decode_arm = false;
            let mut has_format_id_vec_decode_arm = false;

            let mut shared_decode_arms = Vec::new();
            let mut json_encode_fields = Vec::new();
            let mut json_decode_fields = Vec::new();
            let mut json_restore_fields = Vec::new();
            let mut shared_names = HashSet::new();

            let mut nested_field_groups: ::std::collections::BTreeMap<
                u128,
                Vec<(syn::Ident, syn::Type, Option<u128>)>,
            > = ::std::collections::BTreeMap::new();
            let mut paired_raw_idents = HashSet::new();
            for field in fields {
                if let Ok(attr) = parse_field_attrs(field) {
                    if let Some((ref raw_ident, _)) = attr.raw {
                        paired_raw_idents.insert(raw_ident.clone());
                    }
                }
            }

            for field in fields {
                let Some(field_ident) = field.ident.as_ref() else {
                    return Err(syn::Error::new(
                        field.span(),
                        "Expected named field",
                    ));
                };
                let field_ty = &field.ty;
                let attr = parse_field_attrs(field)?;
                let is_paired_raw = paired_raw_idents.contains(field_ident);

                if attr.skip {
                    construct_fields.push(quote! {
                        #field_ident: ::std::default::Default::default()
                    });
                    continue;
                }

                if attr.extra {
                    if has_catchall_decode_arm {
                        return Err(syn::Error::new(
                            field.span(),
                            format!(
                                "Duplicate catchall #[dc(extra)] or #[dc(flatten)] field `{field_ident}`"
                            ),
                        ));
                    }
                    has_catchall_decode_arm = true;
                    encode_fields.push(quote! {
                        for item in &self.#field_ident {
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                        }
                    });
                    field_inits.push(quote! {
                        let mut #field_ident: #field_ty = ::std::vec::Vec::new();
                    });
                    field_name_arms.push(
                        quote! { _ => Some(stringify!(#field_ident)), },
                    );
                    decode_arms.push(quote! {
                        _ => {
                            let elem = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, child_id)?;
                            #field_ident.push(elem);
                        }
                    });
                    decode_field_arms.push(quote! {
                        _ => {
                            let elem = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                            self.#field_ident.push(elem);
                            Ok(true)
                        }
                    });
                    field_validations.push(quote! {
                        let #field_ident = #field_ident;
                    });
                    construct_fields.push(quote! {
                        #field_ident
                    });
                    let encoding = encode_fields.last().ok_or_else(|| {
                        syn::Error::new(
                            field.span(),
                            "Missing extra field encoder",
                        )
                    })?;
                    field_encode_arms.push(quote! {
                        stringify!(#field_ident) => { #encoding Ok(()) },
                    });
                    continue;
                }

                if attr.flatten {
                    if !attr.nested.is_empty() {
                        let mut all_match_tags = attr.nested.clone();
                        all_match_tags.extend(attr.aliases.iter().copied());
                        for &t in &all_match_tags {
                            if !seen_ids.insert(t) {
                                return Err(syn::Error::new(
                                    field.span(),
                                    format!(
                                        "Duplicate Dc ID {t:#X} on field `{field_ident}`"
                                    ),
                                ));
                            }
                        }
                        field_name_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => ::std::option::Option::Some(stringify!(#field_ident)),
                        });

                        if let Some(inner_ty) =
                            extract_type_from_option(field_ty)
                        {
                            encode_fields.push(quote! {
                                if let ::std::option::Option::Some(ref item) = self.#field_ident {
                                    let before_len = mst.len();
                                    <#inner_ty as #crate_root::DcMixedFlattened>::encode_flattened_fields(item, mst, context)?;
                                    if mst.len() == before_len {
                                        <#inner_ty as #crate_root::DcMixedFlattened>::encode_empty_flattened_marker(item, mst, context)?;
                                    }
                                }
                            });
                            field_inits.push(quote! {
                                let mut #field_ident: ::std::option::Option<<#inner_ty as #crate_root::DcMixedFlattened>::State> = ::std::option::Option::None;
                            });
                            decode_arms.push(quote! {
                                _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                    let state = #field_ident.get_or_insert_with(::std::default::Default::default);
                                    <#inner_ty as #crate_root::DcMixedFlattened>::decode_flattened_field(state, tag, ctx, val_id, unwrap_id)?;
                                }
                            });
                            decode_field_arms.push(quote! {
                                _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                    let state = self.#field_ident.get_or_insert_with(<#inner_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default);
                                    state.decode_field(tag, ctx, val_id)
                                }
                            });
                            field_validations.push(quote! {
                                let #field_ident = match #field_ident {
                                    ::std::option::Option::Some(state) => #crate_root::dc_mixed_serde::finish_flattened_field::<#inner_ty>(state, ctx, stringify!(#field_ident))?,
                                    ::std::option::Option::None => ::std::option::Option::None,
                                };
                            });
                        } else {
                            encode_fields.push(quote! {
                                <#field_ty as #crate_root::DcMixedFlattened>::encode_flattened_fields(&self.#field_ident, mst, context)?;
                            });
                            field_inits.push(quote! {
                                let mut #field_ident: <#field_ty as #crate_root::DcMixedFlattened>::State = ::std::default::Default::default();
                            });
                            decode_arms.push(quote! {
                                _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                    <#field_ty as #crate_root::DcMixedFlattened>::decode_flattened_field(&mut #field_ident, tag, ctx, val_id, unwrap_id)?;
                                }
                            });
                            decode_field_arms.push(quote! {
                                _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                    self.#field_ident.decode_field(tag, ctx, val_id)
                                }
                            });
                            field_validations.push(quote! {
                                let #field_ident = match #crate_root::dc_mixed_serde::finish_flattened_field::<#field_ty>(#field_ident, ctx, stringify!(#field_ident))? {
                                    Some(value) => value,
                                    None => <#field_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default(),
                                };
                            });
                        }

                        construct_fields.push(quote! {
                            #field_ident
                        });
                        let encoding =
                            encode_fields.last().ok_or_else(|| {
                                syn::Error::new(
                                    field.span(),
                                    "Missing flattened field encoder",
                                )
                            })?;
                        field_encode_arms.push(quote! {
                            stringify!(#field_ident) => { #encoding Ok(()) },
                        });
                        continue;
                    }

                    let type_str = quote!(#field_ty).to_string();
                    let is_vec = type_str.starts_with("Vec <")
                        || type_str.starts_with("Vec<");
                    if is_vec {
                        encode_fields.push(quote! {
                            for item in &self.#field_ident {
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                            }
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: #field_ty = ::std::vec::Vec::new();
                        });
                        if type_str.contains("FormatId") {
                            if has_format_id_vec_decode_arm {
                                return Err(syn::Error::new(
                                    field.span(),
                                    format!(
                                        "Duplicate flattened Vec<FormatId> field `{field_ident}`"
                                    ),
                                ));
                            }
                            has_format_id_vec_decode_arm = true;
                            field_name_arms.push(quote! {
                                tag if (#FORMAT_REGION_START..=#FORMAT_REGION_END).contains(&tag) => Some(stringify!(#field_ident)),
                            });
                            decode_arms.push(quote! {
                                tag if (#FORMAT_REGION_START..=#FORMAT_REGION_END).contains(&tag) => {
                                    let elem = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                    #field_ident.push(elem);
                                }
                            });
                            decode_field_arms.push(quote! {
                                tag if (#FORMAT_REGION_START..=#FORMAT_REGION_END).contains(&tag) => {
                                    let elem = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                    self.#field_ident.push(elem);
                                    Ok(true)
                                }
                            });
                        } else {
                            if has_catchall_decode_arm {
                                return Err(syn::Error::new(
                                    field.span(),
                                    format!(
                                        "Duplicate catchall flattened field `{field_ident}`"
                                    ),
                                ));
                            }
                            has_catchall_decode_arm = true;
                            field_name_arms.push(
                                quote! { _ => Some(stringify!(#field_ident)), },
                            );
                            decode_arms.push(quote! {
                                _ => {
                                    let elem = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                    #field_ident.push(elem);
                                }
                            });
                            decode_field_arms.push(quote! {
                                _ => {
                                    let elem = <<#field_ty as ::std::iter::IntoIterator>::Item as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                    self.#field_ident.push(elem);
                                    Ok(true)
                                }
                            });
                        }
                        field_validations.push(quote! {
                            let #field_ident = #field_ident;
                        });
                    } else {
                        if has_catchall_decode_arm {
                            return Err(syn::Error::new(
                                field.span(),
                                format!(
                                    "Duplicate catchall flattened field `{field_ident}`"
                                ),
                            ));
                        }
                        has_catchall_decode_arm = true;
                        field_name_arms.push(
                            quote! { _ => Some(stringify!(#field_ident)), },
                        );
                        encode_fields.push(quote! {
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = ::std::option::Option::None;
                        });
                        decode_arms.push(quote! {
                            tag => {
                                let val = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                #field_ident = ::std::option::Option::Some(val);
                            }
                        });
                        decode_field_arms.push(quote! {
                            tag => {
                                let val = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)?;
                                self.#field_ident = val;
                                Ok(true)
                            }
                        });
                        field_validations.push(quote! {
                            let #field_ident = match #field_ident {
                                ::std::option::Option::Some(v) => v,
                                ::std::option::Option::None => {
                                    ctx.handle_unconsumed_or_incomplete(&[], &[stringify!(#field_ident)])?;
                                    <#field_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default()
                                }
                            };
                        });
                    }
                    construct_fields.push(quote! {
                        #field_ident
                    });
                    let encoding = encode_fields.last().ok_or_else(|| {
                        syn::Error::new(
                            field.span(),
                            "Missing flattened field encoder",
                        )
                    })?;
                    field_encode_arms.push(quote! {
                        stringify!(#field_ident) => { #encoding Ok(()) },
                    });
                    continue;
                }

                let Some(id) =
                    attr.tag.or(attr.nested.first().copied()).or(attr.begin)
                else {
                    return Err(syn::Error::new(
                        field.span(),
                        format!(
                            "Field `{field_ident}` requires a Dc tag, nested, or begin attribute"
                        ),
                    ));
                };
                if let Some(tag_id) = attr.tag {
                    if !seen_ids.insert(tag_id) {
                        return Err(syn::Error::new(
                            field.span(),
                            format!(
                                "Duplicate Dc ID {tag_id:#X} on field `{field_ident}`"
                            ),
                        ));
                    }
                } else if attr.nested.is_empty() {
                    if !seen_ids.insert(id) {
                        return Err(syn::Error::new(
                            field.span(),
                            format!(
                                "Duplicate Dc ID {id:#X} on field `{field_ident}`"
                            ),
                        ));
                    }
                }
                for nid in &attr.nested {
                    if attr.tag.is_none() && !seen_ids.insert(*nid) {
                        return Err(syn::Error::new(
                            field.span(),
                            format!(
                                "Duplicate Dc ID {nid:#X} on field `{field_ident}`"
                            ),
                        ));
                    }
                    nested_field_groups.entry(*nid).or_default().push((
                        field_ident.clone(),
                        field_ty.clone(),
                        attr.tag,
                    ));
                }
                for alias in &attr.aliases {
                    if !seen_ids.insert(*alias) {
                        return Err(syn::Error::new(
                            field.span(),
                            format!(
                                "Duplicate Dc ID {alias:#X} on field `{field_ident}`"
                            ),
                        ));
                    }
                }

                let mut all_match_tags = if let Some(tag_id) = attr.tag {
                    vec![tag_id]
                } else if !attr.nested.is_empty() {
                    attr.nested.clone()
                } else {
                    vec![id]
                };
                all_match_tags.extend(attr.aliases.iter().copied());
                let annotation_tags = all_match_tags.clone();
                field_name_arms.push(quote! {
                    _t if [#(#annotation_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => Some(stringify!(#field_ident)),
                });

                let type_str = quote!(#field_ty).to_string();
                let is_vec = type_str.starts_with("Vec <")
                    || type_str.starts_with("Vec<");

                if attr.via.is_some() {
                    encode_fields.push(generate_via_field_encoder(
                        &crate_root,
                        &anyhow_path,
                        field_ident,
                        field_ty,
                        &attr,
                    ));
                } else if let Some(format) = attr.representation {
                    if is_vec {
                        return Err(syn::Error::new(
                            field.span(),
                            "representation requires a single value, not a repeated Vec field",
                        ));
                    }
                    let encode = if let Some(_inner_ty) =
                        extract_type_from_option(field_ty)
                    {
                        quote! {
                            if let Some(value) = &self.#field_ident {
                                mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                                #crate_root::dc_mixed_serde::encode_format_representation_to(
                                    value, #crate_root::DcChar::from_u128(#format), mst, context)?;
                            }
                        }
                    } else {
                        let enc = quote! {
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                            #crate_root::dc_mixed_serde::encode_format_representation_to(
                                &self.#field_ident, #crate_root::DcChar::from_u128(#format), mst, context)?;
                        };
                        if attr.omit_default {
                            quote! {
                                if self.#field_ident != <#field_ty as Default>::default() { #enc }
                            }
                        } else {
                            enc
                        }
                    };
                    encode_fields.push(encode);
                } else if let Some(ref shared_name) = attr.shared {
                    if !shared_names.insert(shared_name.value()) {
                        return Err(syn::Error::new(
                            shared_name.span(),
                            "Duplicate shared field name",
                        ));
                    }
                    let optional = extract_type_from_option(field_ty).is_some();
                    // Reason for fallback: Non-Option shared fields use the bare field type directly.
                    let arc_ty =
                        extract_type_from_option(field_ty).unwrap_or(field_ty);
                    let value_ty = extract_type_from_container(arc_ty, "Arc")
                        .ok_or_else(|| {
                        syn::Error::new(field.span(), "Expected Arc")
                    })?;
                    let nested_ids = &attr.nested;
                    let encode_value = quote! {
                        if let Some(binding) = context.binding_for(item) {
                            #crate_root::shared::encode_shared_reference_to(mst, #shared_name, binding)?;
                        } else {
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                        }
                    };
                    let decoded_inline = quote! { <#arc_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id)? };
                    let decoded_reference =
                        quote! { ctx.resolve_shared::<#value_ty>(&binding)? };
                    let (
                        encode,
                        inline,
                        reference,
                        encode_json,
                        decode_json,
                        restore_json,
                    ) = if optional {
                        (
                            quote! { if let Some(item) = &self.#field_ident { #encode_value } },
                            quote! { Some(#decoded_inline) },
                            quote! { Some(#decoded_reference) },
                            quote! { if let Some(item) = &self.#field_ident { #crate_root::shared::shared_to_json(item, context)? } else { #crate_root::shared::serde_json::Value::Null } },
                            quote! { if field_value.is_null() { None } else { Some(#crate_root::shared::shared_from_json::<#value_ty>(field_value, context)?) } },
                            quote! { if let Some(item) = &#field_ident { #crate_root::shared::serde_json::to_value(item)? } else { #crate_root::shared::serde_json::Value::Null } },
                        )
                    } else {
                        (
                            quote! { let item = &self.#field_ident; #encode_value },
                            decoded_inline,
                            decoded_reference,
                            quote! { #crate_root::shared::shared_to_json(&self.#field_ident, context)? },
                            quote! { #crate_root::shared::shared_from_json::<#value_ty>(field_value, context)? },
                            quote! { #crate_root::shared::serde_json::to_value(&#field_ident)? },
                        )
                    };
                    encode_fields.push(encode);
                    decode_arms.push(quote! {
                        _t if [#(#nested_ids),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                            #anyhow_path::ensure!(#field_ident.is_none(), "Duplicate shared field {}", #shared_name);
                            #field_ident = Some(#inline);
                        }
                    });
                    decode_field_arms.push(quote! {
                        _t if [#(#nested_ids),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => { self.#field_ident = #inline; Ok(true) }
                    });
                    shared_decode_arms.push(quote! {
                        _f if *_f == #shared_name => {
                            #anyhow_path::ensure!(#field_ident.is_none(), "Duplicate shared field {}", #shared_name);
                            #field_ident = Some(#reference);
                            if let Ok(range) = ctx.node(child_id)?.span.to_usize_range() {
                                ctx.annotate_field(::std::any::type_name::<Self>(), stringify!(#field_ident), range);
                            }
                        }
                    });
                    let json_key = field_ident.to_string();
                    json_encode_fields.push(quote! { object.insert(#json_key.to_owned(), #encode_json); });
                    json_decode_fields.push(quote! {
                        let field_value = object.remove(#json_key).ok_or_else(|| #anyhow_path::anyhow!("Missing contextual field {}", #json_key))?;
                        let #field_ident: #field_ty = #decode_json;
                        object.insert(#json_key.to_owned(), #restore_json);
                    });
                    json_restore_fields
                        .push(quote! { decoded.#field_ident = #field_ident; });
                } else if let Some(ref eq_items) = attr.equivalents {
                    let mut eq_encoders = Vec::new();
                    for item in eq_items {
                        match item {
                            EquivalentItem::Number => {
                                eq_encoders.push(quote! {
                                    #crate_root::DcMixedNumber::encode_dc_number(&self.#field_ident, mst)?;
                                });
                            }
                            EquivalentItem::Dc => {
                                eq_encoders.push(quote! {
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                                });
                            }
                        }
                    }

                    let mut eq_encoders_with_sep = Vec::new();
                    for (idx, enc) in eq_encoders.into_iter().enumerate() {
                        if idx > 0 {
                            eq_encoders_with_sep.push(quote! {
                                mst.push_char(#crate_root::dc::DC_LIST_ELEMENT_SEPARATOR)?;
                            });
                        }
                        eq_encoders_with_sep.push(enc);
                    }

                    let encode_stmt = quote! {
                        mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                        mst.push_char(#crate_root::dc::DC_EQUIVALENT_REPRESENTATIONS)?;
                        mst.push_char(#crate_root::dc::DC_BEGIN_LIST)?;
                        mst.push_char(#crate_root::dc::DC_TYPE_ANY)?;
                        #(#eq_encoders_with_sep)*
                        mst.push_char(#crate_root::dc::DC_END_LIST)?;
                    };

                    if attr.omit_default {
                        encode_fields.push(quote! {
                            if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                #encode_stmt
                            }
                        });
                    } else {
                        encode_fields.push(encode_stmt);
                    }
                } else if attr.checksum {
                    if let Some(_inner_ty) = extract_type_from_option(field_ty)
                    {
                        let opt_marker = if attr.omit_default {
                            quote! {}
                        } else {
                            quote! { mst.push_char(#crate_root::dc::DC_OPTIONAL_PRESENT)?; }
                        };
                        encode_fields.push(quote! {
                            if let ::std::option::Option::Some(ref val) = self.#field_ident {
                                mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                                #opt_marker
                                mst.push_checksum(#crate_root::DcChar::from_format(245), ::std::convert::AsRef::<[u8]>::as_ref(val))?;
                            }
                        });
                    } else {
                        let encode_stmt = quote! {
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                            mst.push_checksum(#crate_root::DcChar::from_format(245), ::std::convert::AsRef::<[u8]>::as_ref(&self.#field_ident))?;
                        };
                        if attr.omit_default {
                            encode_fields.push(quote! {
                                if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                    #encode_stmt
                                }
                            });
                        } else {
                            encode_fields.push(encode_stmt);
                        }
                    }
                } else if attr.binary {
                    if let Some(_inner_ty) = extract_type_from_option(field_ty)
                    {
                        if is_paired_raw {
                            encode_fields.push(quote! {});
                        } else {
                            let opt_marker = if attr.omit_default {
                                quote! {}
                            } else {
                                quote! { mst.push_char(#crate_root::dc::DC_OPTIONAL_PRESENT)?; }
                            };
                            encode_fields.push(quote! {
                                if let ::std::option::Option::Some(ref val) = self.#field_ident {
                                    mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                                    #opt_marker
                                    mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(val))?;
                                }
                            });
                        }
                    } else {
                        let encode_stmt = quote! {
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                            mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(&self.#field_ident))?;
                        };
                        if is_paired_raw {
                            encode_fields.push(quote! {});
                        } else if attr.omit_default {
                            encode_fields.push(quote! {
                                if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                    #encode_stmt
                                }
                            });
                        } else {
                            encode_fields.push(encode_stmt);
                        }
                    }
                } else if let (Some(begin_id), Some(end_id)) =
                    (attr.begin, attr.end)
                {
                    if is_vec {
                        let encode_stmt = quote! {
                            mst.push_char(#crate_root::DcChar::from_u128(#begin_id))?;
                            for item in &self.#field_ident {
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                            }
                            mst.push_char(#crate_root::DcChar::from_u128(#end_id))?;
                        };
                        if attr.omit_default {
                            encode_fields.push(quote! {
                                if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                    #encode_stmt
                                }
                            });
                        } else {
                            encode_fields.push(encode_stmt);
                        }
                    } else if let Some(_inner_ty) =
                        extract_type_from_option(field_ty)
                    {
                        if let Some((ref raw_ident, raw_tag)) = attr.raw {
                            let encode_stmt = quote! {
                                match (&self.#field_ident, &self.#raw_ident) {
                                    (::std::option::Option::Some(sem), ::std::option::Option::Some(raw_val)) => {
                                        mst.push_char(#crate_root::DcChar::from_u128(#begin_id))?;
                                        let is_lossless = #crate_root::LosslessWithContext::is_lossless(raw_val, context);
                                        if is_lossless {
                                            mst.push_char(#crate_root::dc::DC_EQUIVALENT_REPRESENTATIONS)?;
                                        } else {
                                            mst.push_char(#crate_root::dc::DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS)?;
                                        }
                                        mst.push_char(#crate_root::dc::DC_BEGIN_LIST)?;
                                        mst.push_char(#crate_root::dc::DC_TYPE_ANY)?;
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(sem, mst, context)?;
                                        mst.push_char(#crate_root::dc::DC_LIST_ELEMENT_SEPARATOR)?;
                                        mst.push_char(#crate_root::DcChar::from_u128(#raw_tag))?;
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(raw_val, mst, context)?;
                                        mst.push_char(#crate_root::dc::DC_END_LIST)?;
                                        mst.push_char(#crate_root::DcChar::from_u128(#end_id))?;
                                    }
                                    (::std::option::Option::None, ::std::option::Option::Some(raw_val)) => {
                                        mst.push_char(#crate_root::DcChar::from_u128(#begin_id))?;
                                        mst.push_char(#crate_root::DcChar::from_u128(#raw_tag))?;
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(raw_val, mst, context)?;
                                        mst.push_char(#crate_root::DcChar::from_u128(#end_id))?;
                                    }
                                    (::std::option::Option::Some(sem), ::std::option::Option::None) => {
                                        mst.push_char(#crate_root::DcChar::from_u128(#begin_id))?;
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(sem, mst, context)?;
                                        mst.push_char(#crate_root::DcChar::from_u128(#end_id))?;
                                    }
                                    (::std::option::Option::None, ::std::option::Option::None) => {}
                                }
                            };
                            encode_fields.push(encode_stmt);
                        } else {
                            encode_fields.push(quote! {
                                if let ::std::option::Option::Some(ref item) = self.#field_ident {
                                    mst.push_char(#crate_root::DcChar::from_u128(#begin_id))?;
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                                    mst.push_char(#crate_root::DcChar::from_u128(#end_id))?;
                                }
                            });
                        }
                    } else {
                        let encode_stmt = quote! {
                            mst.push_char(#crate_root::DcChar::from_u128(#begin_id))?;
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                            mst.push_char(#crate_root::DcChar::from_u128(#end_id))?;
                        };
                        if attr.omit_default {
                            encode_fields.push(quote! {
                                if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                    #encode_stmt
                                }
                            });
                        } else {
                            encode_fields.push(encode_stmt);
                        }
                    }
                } else if !attr.nested.is_empty() {
                    if let Some(tag_id) = attr.tag {
                        if is_vec {
                            let encode_stmt = quote! {
                                for item in &self.#field_ident {
                                    mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                                }
                            };
                            if attr.omit_default {
                                encode_fields.push(quote! {
                                    if !self.#field_ident.is_empty() {
                                        #encode_stmt
                                    }
                                });
                            } else {
                                encode_fields.push(encode_stmt);
                            }
                        } else if let Some(_inner_ty) =
                            extract_type_from_option(field_ty)
                        {
                            encode_fields.push(quote! {
                                if let ::std::option::Option::Some(ref item) = self.#field_ident {
                                    mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                    #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                                }
                            });
                        } else {
                            let enc = quote! {
                                mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                            };
                            if attr.omit_default {
                                encode_fields.push(quote! {
                                    if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                        #enc
                                    }
                                });
                            } else {
                                encode_fields.push(enc);
                            }
                        }
                    } else if is_vec {
                        encode_fields.push(quote! {
                            for item in &self.#field_ident {
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                            }
                        });
                    } else if let Some(_inner_ty) =
                        extract_type_from_option(field_ty)
                    {
                        encode_fields.push(quote! {
                            if let ::std::option::Option::Some(ref item) = self.#field_ident {
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                            }
                        });
                    } else {
                        encode_fields.push(quote! {
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                        });
                    }
                } else if is_vec {
                    let encode_stmt = quote! {
                        for item in &self.#field_ident {
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(item, mst, context)?;
                        }
                    };
                    if attr.omit_default {
                        encode_fields.push(quote! {
                            if !self.#field_ident.is_empty() {
                                #encode_stmt
                            }
                        });
                    } else {
                        encode_fields.push(encode_stmt);
                    }
                } else if is_paired_raw {
                    encode_fields.push(quote! {});
                } else if extract_type_from_option(field_ty).is_some()
                    && attr.omit_default
                {
                    encode_fields.push(quote! {
                        if let ::std::option::Option::Some(ref val) = self.#field_ident {
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(val, mst, context)?;
                        }
                    });
                } else {
                    let encode_stmt = quote! {
                        mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                    };
                    if attr.omit_default {
                        encode_fields.push(quote! {
                            if &self.#field_ident != &<#field_ty as ::std::default::Default>::default() {
                                #encode_stmt
                            }
                        });
                    } else {
                        encode_fields.push(encode_stmt);
                    }
                }

                // Field decoding
                if let Some((ref raw_ident, raw_tag)) = attr.raw {
                    let Some(inner_ty) = extract_type_from_option(field_ty)
                    else {
                        return Err(syn::Error::new(
                            field_ident.span(),
                            "Paired raw field requires Option<T> field type",
                        ));
                    };
                    decode_arms.push(quote! {
                        _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                            let cnode = ctx.node(val_id)?;
                            let c_children = match &cnode.kind {
                                #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children.as_slice(),
                                other => #anyhow_path::bail!("Expected Container for paired field `{}`, found {other:?}", stringify!(#field_ident)),
                            };
                            let rep_list_id = {
                                let mut found = ::std::option::Option::None;
                                for &cid in c_children {
                                    if let ::std::result::Result::Ok(cn) = ctx.node(cid) {
                                        match &cn.kind {
                                            #crate_root::navigator::DcSyntaxKind::Tagged { args, .. }
                                                if cn.is_representation_set() =>
                                            {
                                                if let ::std::option::Option::Some(&first_arg) = args.first() {
                                                    found = ::std::option::Option::Some(first_arg);
                                                    break;
                                                }
                                            }
                                            #crate_root::navigator::DcSyntaxKind::Container { .. }
                                                if cn.is_representation_set() =>
                                            {
                                                found = ::std::option::Option::Some(cid);
                                                break;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                                found
                            };
                            let target_children = if let ::std::option::Option::Some(lid) = rep_list_id {
                                if let ::std::result::Result::Ok(ln) = ctx.node(lid) {
                                    if let #crate_root::navigator::DcSyntaxKind::Container { children, .. } = &ln.kind {
                                        if let [single_child] = children.as_slice() {
                                            if let ::std::result::Result::Ok(c0) = ctx.node(*single_child) {
                                                if c0.is_structural_container_with(ctx.resolver())
                                                    && let #crate_root::navigator::DcSyntaxKind::Container { children: inner_c, .. } = &c0.kind
                                                {
                                                    inner_c.as_slice()
                                                } else {
                                                    children.as_slice()
                                                }
                                            } else {
                                                children.as_slice()
                                            }
                                        } else {
                                            children.as_slice()
                                        }
                                    } else {
                                        ln.children()
                                    }
                                } else {
                                    c_children
                                }
                            } else {
                                c_children
                            };

                            for &ch_id in target_children {
                                let ch_node = ctx.node(ch_id)?;
                                match &ch_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Atom(_) if ch_node.is_representation_scaffolding() => {}
                                    #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } if ctx.tokens_equivalent(tag.to_u128(), #raw_tag) => {
                                        let arg_id = args.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Empty tagged construct for raw field `{}`", stringify!(#raw_ident)))?;
                                        let r = #crate_root::DcMixedDecode::decode_dc_node(ctx, arg_id)?;
                                        #raw_ident = ::std::option::Option::Some(::std::option::Option::Some(r));
                                    }
                                    _ => {
                                        let s = <#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, ch_id)?;
                                        #field_ident = ::std::option::Option::Some(::std::option::Option::Some(s));
                                    }
                                }
                            }
                        }
                    });
                    decode_field_arms.push(quote! {
                        _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                            let cnode = ctx.node(val_id)?;
                            let c_children = match &cnode.kind {
                                #crate_root::navigator::DcSyntaxKind::Container { children, .. } => children.as_slice(),
                                other => #anyhow_path::bail!("Expected Container for paired field `{}`, found {other:?}", stringify!(#field_ident)),
                            };
                            let rep_list_id = {
                                let mut found = ::std::option::Option::None;
                                for &cid in c_children {
                                    if let ::std::result::Result::Ok(cn) = ctx.node(cid) {
                                        match &cn.kind {
                                            #crate_root::navigator::DcSyntaxKind::Tagged { args, .. }
                                                if cn.is_representation_set() =>
                                            {
                                                if let ::std::option::Option::Some(&first_arg) = args.first() {
                                                    found = ::std::option::Option::Some(first_arg);
                                                    break;
                                                }
                                            }
                                            #crate_root::navigator::DcSyntaxKind::Container { .. }
                                                if cn.is_representation_set() =>
                                            {
                                                found = ::std::option::Option::Some(cid);
                                                break;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                                found
                            };
                            let target_children = if let ::std::option::Option::Some(lid) = rep_list_id {
                                if let ::std::result::Result::Ok(ln) = ctx.node(lid) {
                                    if let #crate_root::navigator::DcSyntaxKind::Container { children, .. } = &ln.kind {
                                        if let [single_child] = children.as_slice() {
                                            if let ::std::result::Result::Ok(c0) = ctx.node(*single_child) {
                                                if c0.is_structural_container_with(ctx.resolver())
                                                    && let #crate_root::navigator::DcSyntaxKind::Container { children: inner_c, .. } = &c0.kind
                                                {
                                                    inner_c.as_slice()
                                                } else {
                                                    children.as_slice()
                                                }
                                            } else {
                                                children.as_slice()
                                            }
                                        } else {
                                            children.as_slice()
                                        }
                                    } else {
                                        ln.children()
                                    }
                                } else {
                                    c_children
                                }
                            } else {
                                c_children
                            };

                            for &ch_id in target_children {
                                let ch_node = ctx.node(ch_id)?;
                                match &ch_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Atom(_) if ch_node.is_representation_scaffolding() => {}
                                    #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } if ctx.tokens_equivalent(tag.to_u128(), #raw_tag) => {
                                        let arg_id = args.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Empty tagged construct for raw field `{}`", stringify!(#raw_ident)))?;
                                        let r = #crate_root::DcMixedDecode::decode_dc_node(ctx, arg_id)?;
                                        self.#raw_ident = ::std::option::Option::Some(r);
                                    }
                                    _ => {
                                        let s = <#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, ch_id)?;
                                        self.#field_ident = ::std::option::Option::Some(s);
                                    }
                                }
                            }
                            Ok(true)
                        }
                    });
                } else if attr.shared.is_none() {
                    let val_decoder = generate_field_value_decoder(
                        &crate_root,
                        &anyhow_path,
                        field_ident,
                        field_ty,
                        &attr,
                        &quote!(val_id),
                    )?;
                    if is_vec
                        && attr.begin.is_none()
                        && !attr.binary
                        && !attr.checksum
                    {
                        decode_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                let elem = #val_decoder;
                                #field_ident.push(elem);
                            }
                        });
                        decode_field_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                let elem = #val_decoder;
                                self.#field_ident.push(elem);
                                Ok(true)
                            }
                        });
                    } else if is_vec
                        && attr.begin.is_some()
                        && attr.end.is_some()
                    {
                        decode_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                let list = #val_decoder;
                                #field_ident = list;
                            }
                        });
                        decode_field_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                let list = #val_decoder;
                                self.#field_ident = list;
                                Ok(true)
                            }
                        });
                    } else {
                        decode_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                let val = #val_decoder;
                                #field_ident = ::std::option::Option::Some(val);
                            }
                        });
                        decode_field_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                let val = #val_decoder;
                                self.#field_ident = val;
                                Ok(true)
                            }
                        });
                    }
                }

                // Decode temporary storage
                if is_vec && !attr.binary && !attr.checksum {
                    field_inits.push(quote! {
                        let mut #field_ident: #field_ty = ::std::vec::Vec::new();
                    });
                } else {
                    field_inits.push(quote! {
                        let mut #field_ident: ::std::option::Option<#field_ty> = ::std::option::Option::None;
                    });
                }

                // Field validation / construction
                if is_vec && !attr.binary && !attr.checksum {
                    field_validations.push(quote! {
                        let #field_ident = #field_ident;
                    });
                } else if attr.default {
                    field_validations.push(quote! {
                        let #field_ident = match #field_ident {
                            ::std::option::Option::Some(v) => v,
                            ::std::option::Option::None => ::std::default::Default::default(),
                        };
                    });
                } else if extract_type_from_option(field_ty).is_some() {
                    field_validations.push(quote! {
                        let #field_ident = match #field_ident {
                            ::std::option::Option::Some(v) => v,
                            ::std::option::Option::None => ::std::option::Option::None,
                        };
                    });
                } else {
                    field_validations.push(quote! {
                        let #field_ident = match #field_ident {
                            ::std::option::Option::Some(v) => v,
                            ::std::option::Option::None => {
                                ctx.handle_unconsumed_or_incomplete(&[], &[stringify!(#field_ident)])?;
                                <#field_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default()
                            }
                        };
                    });
                }

                construct_fields.push(quote! {
                    #field_ident
                });
                let encoding = encode_fields.last().ok_or_else(|| {
                    syn::Error::new(field.span(), "Missing field encoder")
                })?;
                field_encode_arms.push(quote! {
                    stringify!(#field_ident) => { #encoding Ok(()) },
                });
            }

            for (nid, group) in &nested_field_groups {
                if group.iter().any(|(_, _, tag)| tag.is_some()) {
                    let Some(first_entry) = group.first() else {
                        continue;
                    };
                    let first_field = &first_entry.0;
                    field_name_arms.push(quote! {
                        _t if ctx.tokens_equivalent(_t, #nid) => Some(stringify!(#first_field)),
                    });

                    let init_dispatches: Vec<_> = group.iter().map(|(f_ident, _, _)| {
                        quote! {
                            if !consumed {
                                let inst = #f_ident.get_or_insert_with(::std::default::Default::default);
                                if inst.decode_field(flag_tag, ctx, item_id)? {
                                    consumed = true;
                                }
                            }
                        }
                    }).collect();

                    decode_arms.push(quote! {
                        _t if ctx.tokens_equivalent(_t, #nid) => {
                            let flag_items = #crate_root::dc_mixed_serde::extract_flag_nodes(ctx, val_id)?;
                            for (flag_tag, item_id) in flag_items {
                                let mut consumed = false;
                                #(#init_dispatches)*
                                if !consumed {
                                    ctx.handle_unconsumed_or_incomplete(
                                        &[format!("Unknown flag Dc {flag_tag:#X} in nested {:#X} while decoding {}", #nid, stringify!(#type_name))],
                                        &[],
                                    )?;
                                }
                            }
                        }
                    });

                    let field_dispatches: Vec<_> = group.iter().map(|(f_ident, f_ty, _)| {
                        if extract_type_from_option(f_ty).is_some() {
                            quote! {
                                if !consumed {
                                    let inst = self.#f_ident.get_or_insert_with(::std::default::Default::default);
                                    if inst.decode_field(flag_tag, ctx, item_id)? {
                                        consumed = true;
                                    }
                                }
                            }
                        } else {
                            quote! {
                                if !consumed {
                                    if self.#f_ident.decode_field(flag_tag, ctx, item_id)? {
                                        consumed = true;
                                    }
                                }
                            }
                        }
                    }).collect();

                    decode_field_arms.push(quote! {
                        _t if ctx.tokens_equivalent(_t, #nid) => {
                            let flag_items = #crate_root::dc_mixed_serde::extract_flag_nodes(ctx, val_id)?;
                            for (flag_tag, item_id) in flag_items {
                                let mut consumed = false;
                                #(#field_dispatches)*
                                if !consumed {
                                    ctx.handle_unconsumed_or_incomplete(
                                        &[format!("Unknown flag Dc {flag_tag:#X} in nested {:#X} while decoding {}", #nid, stringify!(#type_name))],
                                        &[],
                                    )?;
                                }
                            }
                            Ok(true)
                        }
                    });
                }
            }

            let mut empty_marker_impl = quote! {};
            for field in fields {
                if let Some(field_ident) = field.ident.as_ref() {
                    if let Ok(attr) = parse_field_attrs(field) {
                        if let Some(tag_id) = attr.tag {
                            if !attr.nested.is_empty() {
                                empty_marker_impl = quote! {
                                    fn encode_empty_flattened_marker(
                                        &self,
                                        mst: &mut #crate_root::DcWriter<'_>,
                                        context: &#crate_root::SharedValueContext,
                                    ) -> #anyhow_path::Result<()> {
                                        mst.push_char(#crate_root::DcChar::from_u128(#tag_id))?;
                                        #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                                        Ok(())
                                    }
                                };
                                break;
                            }
                        }
                    }
                }
            }

            if !shared_decode_arms.is_empty() {
                seen_ids.insert(SHORT_DC_REGION_START.saturating_add(270));
            }
            let unmatched_decode_arm = if has_catchall_decode_arm {
                None
            } else if struct_attrs.ignore_unknown {
                Some(quote! { _ => return Ok(true), })
            } else {
                Some(quote! { _ => return Ok(false), })
            };

            let shared_decode = if shared_decode_arms.is_empty() {
                None
            } else {
                Some(quote! {
                    _t if ctx.token_fills_role(#crate_root::DcChar::from_u128(_t), #crate_root::syntax::DcRole::BeginIdentifier)
                        || ctx.token_fills_role(#crate_root::DcChar::from_u128(_t), #crate_root::syntax::DcRole::LangAssign)
                        || ctx.resolver().resolve_infix_rule(_t).is_some() => {
                        let (field, binding) = #crate_root::shared::decode_shared_reference(ctx, val_id)?;
                        match &field {
                            #(#shared_decode_arms)*
                            _ => #anyhow_path::bail!("Unknown shared field {:?}", field),
                        }
                    }
                })
            };
            let shared_json_impl = if json_encode_fields.is_empty() {
                None
            } else {
                Some(quote! {
                    impl #impl_generics #crate_root::SharedJson for #type_name #ty_generics #where_clause {
                        fn encode_json_with_context(&self, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<#crate_root::shared::serde_json::Value> {
                            let mut value = #crate_root::shared::serde_json::to_value(self)?;
                            let object = value.as_object_mut().ok_or_else(|| #anyhow_path::anyhow!("Expected JSON object"))?;
                            #(#json_encode_fields)*
                            Ok(value)
                        }
                        fn decode_json_with_context(mut value: #crate_root::shared::serde_json::Value, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<Self> {
                            let object = value.as_object_mut().ok_or_else(|| #anyhow_path::anyhow!("Expected JSON object"))?;
                            #(#json_decode_fields)*
                            let mut decoded: Self = #crate_root::shared::serde_json::from_value(value)?;
                            #(#json_restore_fields)*
                            Ok(decoded)
                        }
                    }
                })
            };

            Ok(quote! {
                #forgiving_default_impl
                #shared_json_impl
                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedFields for #type_name #ty_generics #where_clause {
                    fn dc_field_owner() -> &'static str { ::std::any::type_name::<Self>() }

                    fn encode_dc_field_to(&self, field: &str, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                        let context = &#crate_root::SharedValueContext::default();
                        let _ = context;
                        match field {
                            #(#field_encode_arms)*
                            _ => #anyhow_path::bail!("Unknown field {:?} for {}", field, stringify!(#type_name)),
                        }
                    }
                }
                #[automatically_derived]
                impl #impl_generics #type_name #ty_generics #where_clause {
                    /// Encodes the fields of this struct without boundary delimiters.
                    #[allow(dead_code)]
                    pub fn encode_fields(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                        self.encode_fields_with_context(mst, &#crate_root::SharedValueContext::default())
                    }
                    pub fn encode_fields_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                        #(#encode_fields)*
                        Ok(())
                    }

                    /// Decodes a single field corresponding to `tag` from `reader`.
                    /// Returns true if the tag belonged to this struct and was consumed.
                    #[allow(dead_code)]
                    pub fn decode_field(
                        &mut self,
                        tag: impl Into<u128>,
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        node_id: #crate_root::NodeId,
                    ) -> #anyhow_path::Result<bool> {
                        let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(tag.into())).to_u128();
                        let val_id = node_id;
                        let unwrap_id = node_id;
                        match tag {
                            #(#decode_field_arms)*
                            _ => Ok(false),
                        }
                    }
                }

                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                    fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                        self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                    }
                    fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                        let _ = context;
                        mst.push_char(#crate_root::DcChar::from_u128(#begin_dc))?;
                        self.encode_fields_with_context(mst, context)?;
                        mst.push_char(#crate_root::DcChar::from_u128(#end_dc))?;
                        Ok(())
                    }
                }

                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedFlattened for #type_name #ty_generics #where_clause {
                    type State = ::std::vec::Vec<#crate_root::dc_mixed_serde::FieldProjectionSpec>;

                    fn encode_flattened_fields(
                        &self,
                        mst: &mut #crate_root::DcWriter<'_>,
                        context: &#crate_root::SharedValueContext,
                    ) -> #anyhow_path::Result<()> {
                        self.encode_fields_with_context(mst, context)
                    }

                    #empty_marker_impl

                    fn decode_flattened_field(
                        state: &mut Self::State,
                        tag: u128,
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        val_id: #crate_root::NodeId,
                        source_node: #crate_root::NodeId,
                    ) -> #anyhow_path::Result<bool> {
                        let _ = ctx;
                        state.push(#crate_root::dc_mixed_serde::FieldProjectionSpec {
                            tag, value_node: val_id, source_node,
                        });
                        Ok(true)
                    }

                    fn finish_flattened(
                        state: Self::State,
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                    ) -> #anyhow_path::Result<Self> {
                        Self::decode_dc_projected_fields(ctx, &state)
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
                                            "Expected opener {:#X} for {}, found {:#X}",
                                            #begin_dc,
                                            stringify!(#type_name),
                                            opener.to_u128()
                                        );
                                    }
                                    children
                                }
                                other => #anyhow_path::bail!(
                                    "Expected Container for struct {}, found {other:?}",
                                    stringify!(#type_name)
                                ),
                            };
                            let mut fields = ::std::vec::Vec::new();
                            for &raw_child_id in children {
                                fields.push(ctx.extract_field_projection_spec(raw_child_id)?);
                            }
                            Self::decode_dc_projected_fields(ctx, &fields)
                        })
                    }
                }

                #[automatically_derived]
                impl #impl_generics #type_name #ty_generics #where_clause {
                    fn decode_dc_projected_fields(
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        __dc_projected_fields: &[#crate_root::dc_mixed_serde::FieldProjectionSpec],
                    ) -> #anyhow_path::Result<Self> {
                        ctx.enter_record();
                        let result = (|| {
                            #(#field_inits)*
                            for &raw_spec in __dc_projected_fields {
                                let (__dc_field_spec, field_res) = ctx.decode_field_candidates(raw_spec, |ctx, __dc_field_spec| {
                                    let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(__dc_field_spec.tag)).to_u128();
                                    let val_id = __dc_field_spec.value_node;
                                    let child_id = __dc_field_spec.source_node;
                                    let unwrap_id = child_id;
                                    ctx.current_position = ctx.node(child_id)?.span.start;
                                    match tag {
                                        #shared_decode
                                        #(#decode_arms)*
                                        #unmatched_decode_arm
                                    }
                                    Ok(true)
                                })?;
                                let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(__dc_field_spec.tag)).to_u128();
                                let val_id = __dc_field_spec.value_node;
                                let child_id = __dc_field_spec.source_node;
                                ctx.current_position = ctx.node(child_id)?.span.start;
                                let field_name = match tag {
                                    #(#field_name_arms)*
                                    _ => None,
                                };
                                match field_res {
                                    ::std::result::Result::Ok(true) => {
                                        if let Some(field_name) = field_name {
                                            let start = ctx.node(child_id)?.span.start;
                                            let end = ctx.node(val_id)?.span.end;
                                            if let (Ok(s), Ok(e)) = (usize::try_from(start), usize::try_from(end)) {
                                                ctx.annotate_field(::std::any::type_name::<Self>(), field_name, s..e);
                                            }
                                        }
                                    }
                                    ::std::result::Result::Ok(false) => {
                                        ctx.handle_unconsumed_or_incomplete(
                                            &[format!(
                                                "Unknown Dc tag {:#X} while decoding struct {}",
                                                tag,
                                                stringify!(#type_name)
                                            )],
                                            &[],
                                        )?;
                                    }
                                    ::std::result::Result::Err(err) => {
                                        // Reason for fallback: Malformed field diagnostic message displays <unknown> if field name could not be resolved from tag.
                                        ctx.handle_diagnostic(
                                            ctx.policy.malformed_field,
                                            format!(
                                                "Malformed field `{}` while decoding struct {}: {err}",
                                                field_name.unwrap_or("<unknown>"),
                                                stringify!(#type_name)
                                            ),
                                        )?;
                                    }
                                }
                            }
                            if let Some(__dc_field_spec) = __dc_projected_fields.last() {
                                if let Ok(last_node) = ctx.node(__dc_field_spec.value_node) {
                                    ctx.current_position = last_node.span.end;
                                }
                            }
                            #(#field_validations)*
                            Ok(Self {
                                #(#construct_fields),*
                            })
                        })();
                        ctx.leave_record();
                        result
                    }
                }
            })
}
