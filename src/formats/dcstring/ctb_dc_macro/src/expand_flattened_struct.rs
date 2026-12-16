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

//! Derive expansion for `try_from`/`try_into`, `#[dc(binary)]`, and `#[dc(flatten)]` structs.

use super::*;

pub(super) fn expand_try_from_container(
    input: &DeriveInput,
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
) -> syn::Result<Option<proc_macro2::TokenStream>> {
    let type_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
    let container_attrs = parse_optional_container_attrs(input)?;
    if let Some(ref cattrs) = container_attrs {
        if cattrs.try_from.is_some() || cattrs.try_into.is_some() {
            let (Some(try_from_ty), Some(try_into_ty)) =
                (&cattrs.try_from, &cattrs.try_into)
            else {
                return Err(syn::Error::new(
                    input.span(),
                    "Both `try_from` and `try_into` must be specified together in `#[dc(try_from = ..., try_into = ...)]`",
                ));
            };

            let flattened_impl = if cattrs.flatten {
                quote! {
                    #[automatically_derived]
                    impl #impl_generics #type_name #ty_generics #where_clause {
                        #[allow(dead_code)]
                        pub fn decode_field(
                            &mut self,
                            tag: impl Into<u128>,
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            node_id: #crate_root::NodeId,
                        ) -> #anyhow_path::Result<bool> {
                            let mut repr: #try_from_ty = match ::std::convert::TryFrom::try_from(&*self) {
                                ::std::result::Result::Ok(repr) => repr,
                                ::std::result::Result::Err(_) => <#try_from_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default(),
                            };
                            let matched = repr.decode_field(tag, ctx, node_id)?;
                            if matched {
                                if let ::std::result::Result::Ok(updated) = <Self as ::std::convert::TryFrom<#try_from_ty>>::try_from(repr) {
                                    *self = updated;
                                }
                            }
                            Ok(matched)
                        }
                    }

                    #[automatically_derived]
                    impl #impl_generics #crate_root::DcMixedFlattened for #type_name #ty_generics #where_clause {
                        type State = <#try_from_ty as #crate_root::DcMixedFlattened>::State;

                        fn encode_flattened_fields(
                            &self,
                            mst: &mut #crate_root::DcWriter<'_>,
                            context: &#crate_root::SharedValueContext,
                        ) -> #anyhow_path::Result<()> {
                            let repr: #try_into_ty = ::std::convert::TryFrom::try_from(self)
                                .map_err(|e| #anyhow_path::anyhow!("Failed to convert for encoding: {e}"))?;
                            <#try_into_ty as #crate_root::DcMixedFlattened>::encode_flattened_fields(&repr, mst, context)
                        }

                        fn encode_empty_flattened_marker(
                            &self,
                            mst: &mut #crate_root::DcWriter<'_>,
                            context: &#crate_root::SharedValueContext,
                        ) -> #anyhow_path::Result<()> {
                            let repr: #try_into_ty = ::std::convert::TryFrom::try_from(self)
                                .map_err(|e| #anyhow_path::anyhow!("Failed to convert for encoding: {e}"))?;
                            <#try_into_ty as #crate_root::DcMixedFlattened>::encode_empty_flattened_marker(&repr, mst, context)
                        }

                        fn decode_flattened_field(
                            state: &mut Self::State,
                            tag: u128,
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            val_id: #crate_root::NodeId,
                            source_node: #crate_root::NodeId,
                        ) -> #anyhow_path::Result<bool> {
                            <#try_from_ty as #crate_root::DcMixedFlattened>::decode_flattened_field(state, tag, ctx, val_id, source_node)
                        }

                        fn finish_flattened(
                            state: Self::State,
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        ) -> #anyhow_path::Result<Self> {
                            let repr = <#try_from_ty as #crate_root::DcMixedFlattened>::finish_flattened(state, ctx)?;
                            <Self as ::std::convert::TryFrom<#try_from_ty>>::try_from(repr)
                                .map_err(|e| #anyhow_path::anyhow!("Failed to convert decoded representation: {e}"))
                        }
                    }
                }
            } else {
                quote! {}
            };

            return Ok(Some(quote! {
                #[automatically_derived]
                impl #impl_generics #crate_root::DcForgivingDefault for #type_name #ty_generics #where_clause {
                    fn dc_forgiving_default() -> Self {
                        let default_repr = <#try_from_ty as #crate_root::DcForgivingDefault>::dc_forgiving_default();
                        match <Self as ::std::convert::TryFrom<#try_from_ty>>::try_from(default_repr) {
                            ::std::result::Result::Ok(val) => val,
                            ::std::result::Result::Err(_) => ::std::default::Default::default(),
                        }
                    }
                }

                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                    fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                        self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                    }

                    fn encode_dc_mixed_to_with_context(
                        &self,
                        mst: &mut #crate_root::DcWriter<'_>,
                        context: &#crate_root::SharedValueContext,
                    ) -> #anyhow_path::Result<()> {
                        let repr: #try_into_ty = ::std::convert::TryFrom::try_from(self)
                            .map_err(|e| #anyhow_path::anyhow!("Failed to convert for encoding: {e}"))?;
                        <#try_into_ty as #crate_root::DcMixedEncode>::encode_dc_mixed_to_with_context(&repr, mst, context)
                    }
                }

                #[automatically_derived]
                impl #impl_generics #crate_root::DcMixedDecode for #type_name #ty_generics #where_clause {
                    fn decode_dc_document(
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        roots: &[#crate_root::NodeId],
                    ) -> #anyhow_path::Result<(Self, usize)> {
                        let (repr, consumed) = <#try_from_ty as #crate_root::DcMixedDecode>::decode_dc_document(ctx, roots)?;
                        let value = <Self as ::std::convert::TryFrom<#try_from_ty>>::try_from(repr)
                            .map_err(|e| #anyhow_path::anyhow!("Failed to convert decoded representation: {e}"))?;
                        Ok((value, consumed))
                    }

                    fn decode_dc_node(
                        ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                        node_id: #crate_root::NodeId,
                    ) -> #anyhow_path::Result<Self> {
                        let repr = <#try_from_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, node_id)?;
                        <Self as ::std::convert::TryFrom<#try_from_ty>>::try_from(repr)
                            .map_err(|e| #anyhow_path::anyhow!("Failed to convert decoded representation: {e}"))
                    }
                }

                #flattened_impl
            }));
        }
    }
    Ok(None)
}

pub(super) fn expand_binary_or_flattened_struct(
    input: &DeriveInput,
    data_struct: &syn::DataStruct,
    crate_root: &proc_macro2::TokenStream,
    anyhow_path: &proc_macro2::TokenStream,
    forgiving_default_impl: &proc_macro2::TokenStream,
) -> syn::Result<Option<proc_macro2::TokenStream>> {
    let type_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();
            let struct_attrs = parse_struct_attrs(input)?;

            if struct_attrs.binary {
                return Ok(Some(quote! {
                    #forgiving_default_impl
                    #[automatically_derived]
                    impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                        fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                            self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                        }
                        fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, _context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                            mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(self))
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
                                let raw_bytes: ::std::borrow::Cow<'_, [u8]> = match &unwrap_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                        ctx.materialize_binary(payload)
                                            .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))?
                                    }
                                    #crate_root::navigator::DcSyntaxKind::Tagged { args, .. } => {
                                        let arg_id = args.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Empty tagged construct for {}", stringify!(#type_name)))?;
                                        let inner_node = ctx.node(arg_id)?;
                                        match &inner_node.kind {
                                            #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                                ctx.materialize_binary(payload)
                                                    .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))?
                                            }
                                            other => #anyhow_path::bail!("Expected Binary node inside tagged construct for {}, found {other:?}", stringify!(#type_name)),
                                        }
                                    }
                                    other => #anyhow_path::bail!("Expected Binary node for {}, found {other:?}", stringify!(#type_name)),
                                };
                                <Self as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                    .map_err(|error| #anyhow_path::anyhow!("Invalid binary payload for {}: {error}", stringify!(#type_name)))
                            })
                        }
                    }
                }));
            }

            let fields = match &data_struct.fields {
                Fields::Named(named) => &named.named,
                _ => {
                    return Err(syn::Error::new(
                        input.span(),
                        "#[derive(DcMixed)] currently only supports structs with named fields",
                    ));
                }
            };

            if struct_attrs.flatten {
                let mut encode_stmts = Vec::new();
                let mut decode_arms = Vec::new();
                let mut decode_field_arms = Vec::new();
                let mut field_inits = Vec::new();
                let mut field_validations = Vec::new();
                let mut construct_fields = Vec::new();
                let mut has_catchall = false;
                let mut seen_ids = HashSet::new();

                for field in fields {
                    let Some(field_ident) = field.ident.as_ref() else {
                        return Err(syn::Error::new(
                            field.span(),
                            "Expected named field in flattened struct",
                        ));
                    };
                    let field_ty = &field.ty;
                    let attr = parse_field_attrs(field)?;

                    if attr.skip {
                        construct_fields.push(quote! {
                            #field_ident: ::std::default::Default::default()
                        });
                        continue;
                    }

                    construct_fields.push(quote! {
                        #field_ident
                    });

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

                            if let Some(inner_ty) =
                                extract_type_from_option(field_ty)
                            {
                                encode_stmts.push(quote! {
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
                                encode_stmts.push(quote! {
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
                            continue;
                        }
                        if has_catchall {
                            return Err(syn::Error::new(
                                field.span(),
                                format!(
                                    "Duplicate catchall flattened field `{field_ident}` in flattened struct"
                                ),
                            ));
                        }
                        has_catchall = true;
                        encode_stmts.push(quote! {
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                        });
                        decode_arms.push(quote! {
                            _ => {
                                if #field_ident.is_none() {
                                    if let Ok(v) = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                        #field_ident = Some(v);
                                    }
                                }
                            }
                        });
                        decode_field_arms.push(quote! {
                            _ => {
                                if let Ok(v) = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                    self.#field_ident = v;
                                    Ok(true)
                                } else {
                                    Ok(false)
                                }
                            }
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = None;
                        });
                    } else if attr.via.is_some() {
                        let id = attr.tag.ok_or_else(|| {
                            syn::Error::new(
                                field.span(),
                                "via field requires an assigned Dc tag",
                            )
                        })?;
                        let mut all_match_tags = vec![id];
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
                        let encode = generate_via_field_encoder(
                            &crate_root,
                            &anyhow_path,
                            field_ident,
                            field_ty,
                            &attr,
                        );
                        let decode = generate_field_value_decoder(
                            &crate_root,
                            &anyhow_path,
                            field_ident,
                            field_ty,
                            &attr,
                            &quote!(val_id),
                        )?;
                        encode_stmts.push(encode);
                        decode_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => { #field_ident = Some(#decode); }
                        });
                        decode_field_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => { self.#field_ident = #decode; Ok(true) }
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = None;
                        });
                    } else if attr.binary {
                        let id = attr.tag;
                        if let Some(id) = id {
                            let mut all_match_tags = vec![id];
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
                            encode_stmts.push(quote! {
                                mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                                mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(&self.#field_ident))?;
                            });
                            decode_arms.push(quote! {
                                _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                    let unwrap_id = ctx.unwrap_transparent(val_id)?;
                                    let unwrap_node = ctx.node(unwrap_id)?;
                                    let raw_bytes: ::std::borrow::Cow<'_, [u8]> = match &unwrap_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                            ctx.materialize_binary(payload)
                                                .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))?
                                        }
                                        other => #anyhow_path::bail!("Expected Binary node for field `{}`, found {other:?}", stringify!(#field_ident)),
                                    };
                                    let val = <#field_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary payload for field `{}`: {e}", stringify!(#field_ident)))?;
                                    #field_ident = Some(val);
                                }
                            });
                            decode_field_arms.push(quote! {
                                _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                    let unwrap_id = ctx.unwrap_transparent(val_id)?;
                                    let unwrap_node = ctx.node(unwrap_id)?;
                                    let raw_bytes: ::std::borrow::Cow<'_, [u8]> = match &unwrap_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                            ctx.materialize_binary(payload)
                                                .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))?
                                        }
                                        other => #anyhow_path::bail!("Expected Binary node for field `{}`, found {other:?}", stringify!(#field_ident)),
                                    };
                                    let val = <#field_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary payload for field `{}`: {e}", stringify!(#field_ident)))?;
                                    self.#field_ident = val;
                                    Ok(true)
                                }
                            });
                        } else {
                            encode_stmts.push(quote! {
                                mst.push_binary_with_sha256(::std::convert::AsRef::<[u8]>::as_ref(&self.#field_ident))?;
                            });
                            decode_arms.push(quote! {
                                _t if ctx.token_fills_role(#crate_root::DcChar::from_u128(_t), #crate_root::syntax::DcRole::StartEncapsulationBinary) => {
                                    let unwrap_id = ctx.unwrap_transparent(val_id)?;
                                    let unwrap_node = ctx.node(unwrap_id)?;
                                    let raw_bytes: ::std::borrow::Cow<'_, [u8]> = match &unwrap_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                            ctx.materialize_binary(payload)
                                                .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))?
                                        }
                                        other => #anyhow_path::bail!("Expected Binary node for field `{}`, found {other:?}", stringify!(#field_ident)),
                                    };
                                    let val = <#field_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary payload for field `{}`: {e}", stringify!(#field_ident)))?;
                                    #field_ident = Some(val);
                                }
                            });
                            decode_field_arms.push(quote! {
                                _t if ctx.token_fills_role(#crate_root::DcChar::from_u128(_t), #crate_root::syntax::DcRole::StartEncapsulationBinary) => {
                                    let unwrap_id = ctx.unwrap_transparent(val_id)?;
                                    let unwrap_node = ctx.node(unwrap_id)?;
                                    let raw_bytes: ::std::borrow::Cow<'_, [u8]> = match &unwrap_node.kind {
                                        #crate_root::navigator::DcSyntaxKind::Binary { payload, .. } => {
                                            ctx.materialize_binary(payload)
                                                .map_err(|e| #anyhow_path::anyhow!("Failed to materialize binary payload: {e}"))?
                                        }
                                        other => #anyhow_path::bail!("Expected Binary node for field `{}`, found {other:?}", stringify!(#field_ident)),
                                    };
                                    let val = <#field_ty as ::std::convert::TryFrom<&[u8]>>::try_from(raw_bytes.as_ref())
                                        .map_err(|e| #anyhow_path::anyhow!("Invalid binary payload for field `{}`: {e}", stringify!(#field_ident)))?;
                                    self.#field_ident = val;
                                    Ok(true)
                                }
                            });
                        }
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = None;
                        });
                    } else if let Some(inner_ty) =
                        extract_type_from_option(field_ty)
                    {
                        let id = attr.tag.ok_or_else(|| {
                            syn::Error::new(
                                field.span(),
                                format!("Optional field `{field_ident}` in flattened struct must have an assigned Dc tag"),
                            )
                        })?;
                        let mut all_match_tags = vec![id];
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
                        encode_stmts.push(quote! {
                            if let ::std::option::Option::Some(ref val) = self.#field_ident {
                                mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                                #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(val, mst, context)?;
                            }
                        });
                        decode_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                match <#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                    ::std::result::Result::Ok(val) => {
                                        #field_ident = Some(Some(val));
                                    }
                                    ::std::result::Result::Err(err) => {
                                        ctx.handle_diagnostic(
                                            ctx.policy.malformed_field,
                                            format!("Malformed field `{}` while decoding flattened struct {}: {err}", stringify!(#field_ident), stringify!(#type_name)),
                                        )?;
                                    }
                                }
                            }
                        });
                        decode_field_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                match <#inner_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                    ::std::result::Result::Ok(val) => {
                                        self.#field_ident = Some(val);
                                        Ok(true)
                                    }
                                    ::std::result::Result::Err(err) => {
                                        ctx.handle_diagnostic(
                                            ctx.policy.malformed_field,
                                            format!("Malformed field `{}` while decoding flattened struct {}: {err}", stringify!(#field_ident), stringify!(#type_name)),
                                        )?;
                                        Ok(true)
                                    }
                                }
                            }
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = None;
                        });
                    } else if let Some(id) = attr.tag {
                        let mut all_match_tags = vec![id];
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
                        encode_stmts.push(quote! {
                            mst.push_char(#crate_root::DcChar::from_u128(#id))?;
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                        });
                        decode_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                match <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                    ::std::result::Result::Ok(val) => {
                                        #field_ident = Some(val);
                                    }
                                    ::std::result::Result::Err(err) => {
                                        ctx.handle_diagnostic(
                                            ctx.policy.malformed_field,
                                            format!("Malformed field `{}` while decoding flattened struct {}: {err}", stringify!(#field_ident), stringify!(#type_name)),
                                        )?;
                                    }
                                }
                            }
                        });
                        decode_field_arms.push(quote! {
                            _t if [#(#all_match_tags),*].iter().any(|&expected| ctx.tokens_equivalent(_t, expected)) => {
                                match <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                    ::std::result::Result::Ok(val) => {
                                        self.#field_ident = val;
                                        Ok(true)
                                    }
                                    ::std::result::Result::Err(err) => {
                                        ctx.handle_diagnostic(
                                            ctx.policy.malformed_field,
                                            format!("Malformed field `{}` while decoding flattened struct {}: {err}", stringify!(#field_ident), stringify!(#type_name)),
                                        )?;
                                        Ok(true)
                                    }
                                }
                            }
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = None;
                        });
                    } else {
                        if has_catchall {
                            return Err(syn::Error::new(
                                field.span(),
                                format!(
                                    "Duplicate catchall untagged field `{field_ident}` in flattened struct"
                                ),
                            ));
                        }
                        has_catchall = true;
                        encode_stmts.push(quote! {
                            #crate_root::DcMixedEncode::encode_dc_mixed_to_with_context(&self.#field_ident, mst, context)?;
                        });
                        decode_arms.push(quote! {
                            _ => {
                                if #field_ident.is_none() {
                                    if let Ok(v) = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                        #field_ident = Some(v);
                                    }
                                }
                            }
                        });
                        decode_field_arms.push(quote! {
                            _ => {
                                if let Ok(v) = <#field_ty as #crate_root::DcMixedDecode>::decode_dc_node(ctx, val_id) {
                                    self.#field_ident = v;
                                    Ok(true)
                                } else {
                                    Ok(false)
                                }
                            }
                        });
                        field_inits.push(quote! {
                            let mut #field_ident: ::std::option::Option<#field_ty> = None;
                        });
                    }

                    if extract_type_from_option(field_ty).is_some() {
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
                }

                let unrecognized_arm = if has_catchall {
                    None
                } else {
                    Some(quote! {
                        _ => return Ok(false),
                    })
                };

                return Ok(Some(quote! {
                    #forgiving_default_impl

                    #[automatically_derived]
                    impl #impl_generics #type_name #ty_generics #where_clause {
                        fn decode_dc_fields(
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            child_ids: &[#crate_root::NodeId],
                        ) -> #anyhow_path::Result<Self> {
                            let mut fields = ::std::vec::Vec::new();
                            for &cid in child_ids {
                                let cnode = ctx.node(cid)?;
                                let (tag, val_id) = match &cnode.kind {
                                    #crate_root::navigator::DcSyntaxKind::Tagged { tag, args } => {
                                        let ::std::option::Option::Some(&first_arg) = args.first() else {
                                            ctx.handle_unconsumed_or_incomplete(
                                                &[format!("Empty tagged field {:#X} in flattened struct {}", tag.to_u128(), stringify!(#type_name))],
                                                &[],
                                            )?;
                                            continue;
                                        };
                                        let arg_id = if args.len() > 1 { cid } else { first_arg };
                                        (tag.to_u128(), arg_id)
                                    }
                                    #crate_root::navigator::DcSyntaxKind::Container { opener, .. } => (opener.to_u128(), cid),
                                    #crate_root::navigator::DcSyntaxKind::Atom(ch) => (ch.to_u128(), cid),
                                    _ => (0, cid),
                                };
                                fields.push(#crate_root::dc_mixed_serde::FieldProjectionSpec {
                                    tag, value_node: val_id, source_node: cid,
                                });
                            }
                            Self::decode_dc_projected_fields(ctx, &fields)
                        }

                        fn decode_dc_projected_fields(
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            __dc_projected_fields: &[#crate_root::dc_mixed_serde::FieldProjectionSpec],
                        ) -> #anyhow_path::Result<Self> {
                            #(#field_inits)*
                            for &__dc_field_spec in __dc_projected_fields {
                                let tag = ctx.canonical_token(#crate_root::DcChar::from_u128(__dc_field_spec.tag)).to_u128();
                                let val_id = __dc_field_spec.value_node;
                                let unwrap_id = __dc_field_spec.source_node;
                                ctx.current_position = ctx.node(__dc_field_spec.source_node)?.span.start;
                                let field_result: #anyhow_path::Result<bool> = (|| {
                                    match tag {
                                        #(#decode_arms)*
                                        #unrecognized_arm
                                    }
                                    Ok(true)
                                })();
                                match field_result {
                                    Ok(true) => {}
                                    Ok(false) => ctx.handle_unconsumed_or_incomplete(
                                        &[format!("Unrecognized tag {tag:#X} in flattened struct {}", stringify!(#type_name))],
                                        &[],
                                    )?,
                                    Err(error) => ctx.handle_diagnostic(
                                        ctx.policy.malformed_field,
                                        format!("Malformed field {tag:#X} in flattened struct {}: {error:#}", stringify!(#type_name)),
                                    )?,
                                }
                            }
                            #(#field_validations)*
                            Ok(Self { #(#construct_fields),* })
                        }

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
                    impl #impl_generics #crate_root::DcMixedFlattened for #type_name #ty_generics #where_clause {
                        type State = ::std::vec::Vec<#crate_root::dc_mixed_serde::FieldProjectionSpec>;

                        fn encode_flattened_fields(
                            &self,
                            mst: &mut #crate_root::DcWriter<'_>,
                            context: &#crate_root::SharedValueContext,
                        ) -> #anyhow_path::Result<()> {
                            self.encode_dc_mixed_to_with_context(mst, context)
                        }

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
                    impl #impl_generics #crate_root::DcMixedEncode for #type_name #ty_generics #where_clause {
                        fn encode_dc_mixed_to(&self, mst: &mut #crate_root::DcWriter<'_>) -> #anyhow_path::Result<()> {
                            self.encode_dc_mixed_to_with_context(mst, &#crate_root::SharedValueContext::default())
                        }
                        fn encode_dc_mixed_to_with_context(&self, mst: &mut #crate_root::DcWriter<'_>, context: &#crate_root::SharedValueContext) -> #anyhow_path::Result<()> {
                            #(#encode_stmts)*
                            Ok(())
                        }
                    }

                    #[automatically_derived]
                    impl #impl_generics #crate_root::DcMixedDecode for #type_name #ty_generics #where_clause {
                        fn decode_dc_document(
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            roots: &[#crate_root::NodeId],
                        ) -> #anyhow_path::Result<(Self, usize)> {
                            let root = roots.first().copied().ok_or_else(|| #anyhow_path::anyhow!("Empty flattened document"))?;
                            let local = ctx.node(ctx.unwrap_transparent(root)?)?;
                            if roots.len() > 1 && !local.is_structural_container_with(ctx.resolver()) {
                                return Ok((Self::decode_dc_fields(ctx, roots)?, roots.len()));
                            }
                            Ok((Self::decode_dc_node(ctx, root)?, 1))
                        }

                        fn decode_dc_node(
                            ctx: &mut #crate_root::DcProjectionContext<'_, '_>,
                            node_id: #crate_root::NodeId,
                        ) -> #anyhow_path::Result<Self> {
                            ctx.decode_transparent(node_id, |ctx, unwrap_id| {
                                let unwrap_node = ctx.node(unwrap_id)?;
                                let child_ids: ::std::vec::Vec<#crate_root::NodeId> = match &unwrap_node.kind {
                                    #crate_root::navigator::DcSyntaxKind::Container { children, .. }
                                        if unwrap_node.is_structural_container_with(ctx.resolver()) => children.clone(),
                                    _ => ::std::vec![unwrap_id],
                                };
                                Self::decode_dc_fields(ctx, &child_ids)
                            })
                        }
                    }
                }));
            }
    Ok(None)
}
