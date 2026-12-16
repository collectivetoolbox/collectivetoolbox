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

//! End-to-end opaque-box test suite for dynamic runtime equivalence overlays.

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use anyhow::{Context, Result, ensure};
use ctb_formats_checksum::sha256;
use ctb_formats_dcdata::dc::{
    DC_BEGIN_CHECKSUMMED_SECTION, DC_BEGIN_FORMAT_REPRESENTATION,
    DC_BEGIN_IDENTIFIER, DC_BEGIN_KV_MAP, DC_BEGIN_KV_PAIR,
    DC_BEGIN_LEGACY_KV_MAP, DC_BEGIN_LIST, DC_BEGIN_OPERATION_SESSION,
    DC_BEGIN_TYPE_DEF, DC_BOOLEAN_FALSE, DC_BOOLEAN_TRUE,
    DC_END_CHECKSUMMED_SECTION, DC_END_ENCAPSULATION_BINARY,
    DC_END_FORMAT_REPRESENTATION, DC_END_IDENTIFIER, DC_END_KV_MAP,
    DC_END_KV_PAIR, DC_END_LEGACY_KV_MAP, DC_END_LIST,
    DC_END_OPERATION_SESSION, DC_END_TYPE_DEF, DC_EQUIVALENT_REPRESENTATIONS,
    DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR, DC_LOG_MESSAGE,
    DC_OPERATION_STATUS_CODE, DC_OPTIONAL_ABSENT, DC_OPTIONAL_PRESENT,
    DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS, DC_SECTION_DIGEST,
    DC_SEQUENCE_IDENTIFIER, DC_START_ENCAPSULATION_BINARY, DC_TYPE_ANY,
};
use ctb_formats_dcdata::syntax::{
    CharTarget, DatasetRuleResolver, DcRole, Quantifier, SyntaxElement,
    SyntaxPattern, SyntaxRuleResolver, SyntaxTerm, default_syntax_resolver,
};
use ctb_formats_dcstring::dc_mixed_serde::encode_format_representation;
pub use ctb_formats_dcstring::*;

/// Type token wildcard `*` (Object or any subtype, short Dc 275).
const DC_TYPE_WILDCARD: DcChar = DcChar::from_short(275);

/// Helper to create a `DcMstring` document containing the specified sequence of `DcChar`s.
fn create_test_mstring(chars: &[DcChar]) -> DcMstring {
    let mut mst = DcMstring::new();
    for &ch in chars {
        mst.push_char(ch);
    }
    mst
}

/// Helper to build a canonical typed list: `310 [275] [item1] 312 [item2] ... 311`.
fn build_typed_list<T: DcMixedEncode + Clone>(
    items: &[T],
) -> Result<DcMstring> {
    let mut mst = DcMstring::new();
    items.to_vec().encode_dc_mixed(&mut mst)?;
    Ok(mst)
}

mod dynamic_runtime_equivalence_overlay_tests {
    use super::*;
    use ctb_formats_dcdata::dc::{
        DC_BEGIN_LITERAL, DC_BEGIN_NUMBER, DC_END_LITERAL, DC_END_NUMBER,
        DC_TYPE_STRING,
    };
    use ctb_formats_dcstring::DcMixed;

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct OverlaySampleRecord {
        #[dc(short = 400)]
        title: String,
        #[dc(short = 406)]
        count: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    enum OverlaySampleStatus {
        #[dc(short = 327)]
        Active(u64),
        #[dc(short = 359)]
        Inactive,
    }

    /// Verifies list container openers, closers, and separators (`310`..`312`)
    /// dynamically substituted via runtime equivalence overlay.
    #[crate::ctb_test]
    fn test_list_openers_closers_and_separators_equivalence_overlay()
    -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let mut registry = SyntaxRuntimeResolver::default();

        let synth_list_open = DcChar::from_short(3910).to_u128();
        let synth_list_close = DcChar::from_short(3911).to_u128();
        let synth_list_sep = DcChar::from_short(3912).to_u128();

        registry.register_equivalence(synth_list_open, DC_BEGIN_LIST.to_u128());
        registry.register_equivalence(synth_list_close, DC_END_LIST.to_u128());
        registry.register_equivalence(
            synth_list_sep,
            DC_LIST_ELEMENT_SEPARATOR.to_u128(),
        );

        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_u128(synth_list_open));
        doc.push_char(DC_TYPE_ANY);
        10u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_u128(synth_list_sep));
        20u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_u128(synth_list_sep));
        30u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_u128(synth_list_close));

        // 1. Decodes successfully using the overlay resolver on DcMstr
        let list: Vec<u64> = doc.decode_with_resolver(&registry, &policy)?;
        ensure!(
            list == [10, 20, 30],
            "List must decode elements [10, 20, 30]"
        );

        // 2. Decodes successfully using the overlay resolver on DcStr
        let dc_string = doc.to_dc_string()?;
        let list_str: Vec<u64> =
            dc_string.decode_with_resolver(&registry, &policy)?;
        ensure!(list_str == [10, 20, 30], "DcStr must decode elements");

        // 3. Without the overlay resolver, decoding fails strict validation
        ensure!(
            doc.decode::<Vec<u64>>(&policy).is_err(),
            "Decoding synthetic list without overlay resolver must fail"
        );

        Ok(())
    }

    /// Verifies key-value map openers, closers, and pairs (`559`..`560`,
    /// `514`..`515`) dynamically substituted via runtime equivalence overlay.
    #[crate::ctb_test]
    fn test_map_openers_closers_and_pairs_equivalence_overlay() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let mut registry = SyntaxRuntimeResolver::default();

        let synth_map_open = DcChar::from_short(3959).to_u128();
        let synth_map_close = DcChar::from_short(3960).to_u128();
        let synth_pair_open = DcChar::from_short(3914).to_u128();
        let synth_pair_close = DcChar::from_short(3915).to_u128();

        registry
            .register_equivalence(synth_map_open, DC_BEGIN_KV_MAP.to_u128());
        registry.register_equivalence(synth_map_close, DC_END_KV_MAP.to_u128());
        registry
            .register_equivalence(synth_pair_open, DC_BEGIN_KV_PAIR.to_u128());
        registry
            .register_equivalence(synth_pair_close, DC_END_KV_PAIR.to_u128());

        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_u128(synth_map_open));
        doc.push_char(DC_TYPE_WILDCARD);
        doc.push_char(DC_TYPE_WILDCARD);

        // Pair 1: 1 -> 100
        doc.push_char(DcChar::from_u128(synth_pair_open));
        1u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        100u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_u128(synth_pair_close));

        // Pair 2: 2 -> 200
        doc.push_char(DcChar::from_u128(synth_pair_open));
        2u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        200u64.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_u128(synth_pair_close));

        doc.push_char(DcChar::from_u128(synth_map_close));

        // 1. Decode into BTreeMap using overlay resolver
        let map: std::collections::BTreeMap<u64, u64> =
            doc.decode_with_resolver(&registry, &policy)?;
        ensure!(map.len() == 2, "Decoded map must contain 2 entries");
        ensure!(map.get(&1) == Some(&100), "Map key 1 must map to 100");
        ensure!(map.get(&2) == Some(&200), "Map key 2 must map to 200");

        // 2. Direct navigator extraction using extract_kv_map_node_pairs_with_resolver
        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena_with_resolver(
            &mut arena, &policy, &registry,
        )?;
        let root = *arena.roots().first().context("Missing arena root")?;
        let (_opener, pairs) =
            arena.extract_kv_map_node_pairs_with_resolver(root, &registry)?;
        ensure!(pairs.len() == 2, "Must extract 2 pair nodes from arena");

        Ok(())
    }

    /// Verifies literals, identifiers, numbers, and booleans
    /// (`260`..`261`, `270`..`271`, `6`..`7`, `517`..`518`) dynamically
    /// substituted via runtime equivalence overlay.
    #[crate::ctb_test]
    fn test_primitives_literals_identifiers_numbers_and_booleans_overlay()
    -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let mut registry = SyntaxRuntimeResolver::default();

        let synth_lit_open = DcChar::from_short(3962).to_u128();
        let synth_lit_close = DcChar::from_short(3963).to_u128();
        let synth_ident_open = DcChar::from_short(3970).to_u128();
        let synth_ident_close = DcChar::from_short(3971).to_u128();
        let synth_num_open = DcChar::from_short(3906).to_u128();
        let synth_num_close = DcChar::from_short(3907).to_u128();
        let synth_bool_true = DcChar::from_short(3917).to_u128();
        let synth_bool_false = DcChar::from_short(3918).to_u128();

        registry
            .register_equivalence(synth_lit_open, DC_BEGIN_LITERAL.to_u128());
        registry
            .register_equivalence(synth_lit_close, DC_END_LITERAL.to_u128());
        registry.register_equivalence(
            synth_ident_open,
            DC_BEGIN_IDENTIFIER.to_u128(),
        );
        registry.register_equivalence(
            synth_ident_close,
            DC_END_IDENTIFIER.to_u128(),
        );
        registry
            .register_equivalence(synth_num_open, DC_BEGIN_NUMBER.to_u128());
        registry.register_equivalence(synth_num_close, DC_END_NUMBER.to_u128());
        registry
            .register_equivalence(synth_bool_true, DC_BOOLEAN_TRUE.to_u128());
        registry
            .register_equivalence(synth_bool_false, DC_BOOLEAN_FALSE.to_u128());

        // 1. Literal string decoding
        let mut lit_doc = DcMstring::new();
        lit_doc.push_char(DcChar::from_u128(synth_lit_open));
        lit_doc.push_char(DC_BEGIN_TYPE_DEF);
        lit_doc.push_char(DC_TYPE_STRING);
        lit_doc.push_char(DC_END_TYPE_DEF);
        lit_doc.push_str("overlay_text");
        lit_doc.push_char(DcChar::from_u128(synth_lit_close));

        let decoded_str: String =
            lit_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(
            decoded_str == "overlay_text",
            "Decoded literal string mismatch"
        );

        // 2. Identifier decoding
        let mut ident_doc = DcMstring::new();
        ident_doc.push_char(DcChar::from_u128(synth_ident_open));
        ident_doc.push_str("sample_identifier");
        ident_doc.push_char(DcChar::from_u128(synth_ident_close));

        let decoded_ident: String =
            ident_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(
            decoded_ident == "sample_identifier",
            "Decoded identifier mismatch"
        );

        // 3. Number decoding (u64)
        let base_chars =
            ctb_formats_dcstring::dc_number::i128_to_dc_number_chars(4242)?;
        let mut num_doc = DcMstring::new();
        num_doc.push_char(DcChar::from_u128(synth_num_open));
        let middle_slice = base_chars
            .get(1..base_chars.len().saturating_sub(1))
            .context("Middle number digits")?;
        for &ch in middle_slice {
            num_doc.push_char(ch);
        }
        num_doc.push_char(DcChar::from_u128(synth_num_close));

        let decoded_num: u64 =
            num_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(decoded_num == 4242, "Decoded number mismatch");

        // 4. Boolean decoding (bool)
        let mut true_doc = DcMstring::new();
        true_doc.push_char(DcChar::from_u128(synth_bool_true));
        let decoded_true: bool =
            true_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(decoded_true, "Expected decoded true");

        let mut false_doc = DcMstring::new();
        false_doc.push_char(DcChar::from_u128(synth_bool_false));
        let decoded_false: bool =
            false_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(!decoded_false, "Expected decoded false");

        Ok(())
    }

    /// Verifies that runtime-registered `<equiv>` container openers, field tags,
    /// and enum variant tags deserialize identically to their canonical targets
    /// for `#[derive(DcMixed)]` types without code recompilation.
    #[crate::ctb_test]
    fn test_derive_dc_mixed_structs_and_enums_equivalence_overlay() -> Result<()>
    {
        let policy = DcProjectionPolicy::strict();
        let mut registry = SyntaxRuntimeResolver::default();

        let synth_rec_open = DcChar::from_short(3801).to_u128();
        let synth_rec_close = DcChar::from_short(3802).to_u128();
        let synth_field_title = DcChar::from_short(3803).to_u128();
        let synth_field_count = DcChar::from_short(3804).to_u128();
        let synth_variant_active = DcChar::from_short(3805).to_u128();
        let synth_variant_inactive = DcChar::from_short(3806).to_u128();

        registry.register_equivalence(
            synth_rec_open,
            DcChar::from_short(401).to_u128(),
        );
        registry.register_equivalence(
            synth_rec_close,
            DcChar::from_short(402).to_u128(),
        );
        registry.register_equivalence(
            synth_field_title,
            DcChar::from_short(400).to_u128(),
        );
        registry.register_equivalence(
            synth_field_count,
            DcChar::from_short(406).to_u128(),
        );
        registry.register_equivalence(
            synth_variant_active,
            DcChar::from_short(327).to_u128(),
        );
        registry.register_equivalence(
            synth_variant_inactive,
            DcChar::from_short(359).to_u128(),
        );

        // 1. Struct with overlay container opener/closer and field tags
        let mut struct_doc = DcMstring::new();
        struct_doc.push_char(DcChar::from_u128(synth_rec_open));
        struct_doc.push_char(DcChar::from_u128(synth_field_title));
        "hello_overlay".encode_dc_mixed(&mut struct_doc)?;
        struct_doc.push_char(DcChar::from_u128(synth_field_count));
        777u64.encode_dc_mixed(&mut struct_doc)?;
        struct_doc.push_char(DcChar::from_u128(synth_rec_close));

        let decoded_struct: OverlaySampleRecord =
            struct_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(decoded_struct.title == "hello_overlay", "Title mismatch");
        ensure!(decoded_struct.count == 777, "Count mismatch");

        // 2. Enum variants with overlay variant tags
        let mut active_doc = DcMstring::new();
        active_doc.push_char(DcChar::from_u128(synth_variant_active));
        1234u64.encode_dc_mixed(&mut active_doc)?;

        let decoded_active: OverlaySampleStatus =
            active_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(
            decoded_active == OverlaySampleStatus::Active(1234),
            "Active variant mismatch"
        );

        let mut inactive_doc = DcMstring::new();
        inactive_doc.push_char(DcChar::from_u128(synth_variant_inactive));

        let decoded_inactive: OverlaySampleStatus =
            inactive_doc.decode_with_resolver(&registry, &policy)?;
        ensure!(
            decoded_inactive == OverlaySampleStatus::Inactive,
            "Inactive variant mismatch"
        );

        // 3. Inspection with overlay resolver
        let inspection =
            struct_doc.inspect_with_resolver::<OverlaySampleRecord>(&registry);
        let fields = inspection.fields();
        ensure!(
            fields.iter().any(|f| f.field() == "title"),
            "Inspection must find title field"
        );
        ensure!(
            fields.iter().any(|f| f.field() == "count"),
            "Inspection must find count field"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_dynamic_custom_container_header_and_trailing_rule() -> Result<()> {
        use ctb_formats_dcdata::syntax::ast::{
            DcSyntaxRule, Quantifier, SyntaxElement, SyntaxPattern, SyntaxTerm,
        };

        let mut registry = SyntaxRuntimeResolver::default();
        let custom_open = CharTarget::Dc(9800);
        let custom_close = CharTarget::Dc(9801);
        let custom_close_u128 = custom_close.to_u128();
        // Register rule: : ~ [type] [number] 9801 [type]
        // Header: [type], Body: [number], Closer: 9801, Trailing: [type]
        let rule = DcSyntaxRule {
            pattern: SyntaxPattern::Sequence(vec![
                SyntaxElement {
                    term: SyntaxTerm::SelfChar,
                    quantifier: Quantifier::ExactOne,
                },
                SyntaxElement {
                    term: SyntaxTerm::NamedConstruct {
                        name: "type".to_owned(),
                        subtype: None,
                        capture_var: None,
                    },
                    quantifier: Quantifier::ExactOne,
                },
                SyntaxElement {
                    term: SyntaxTerm::NamedConstruct {
                        name: "number".to_owned(),
                        subtype: None,
                        capture_var: None,
                    },
                    quantifier: Quantifier::ExactOne,
                },
                SyntaxElement {
                    term: SyntaxTerm::CharRef(custom_close.clone()),
                    quantifier: Quantifier::ExactOne,
                },
                SyntaxElement {
                    term: SyntaxTerm::NamedConstruct {
                        name: "type".to_owned(),
                        subtype: None,
                        capture_var: None,
                    },
                    quantifier: Quantifier::ExactOne,
                },
            ]),
            action: None,
            raw: String::new(),
        };
        registry.register_closing_pair(custom_open.clone(), custom_close_u128);
        registry.register_rule(custom_open.clone(), rule);

        let headers = &registry.container_header_elements(&custom_open);
        ensure!(
            headers.len() == 1,
            "Expected 1 header element, found {}",
            headers.len()
        );
        ensure!(
            matches!(&headers[0].term, SyntaxTerm::NamedConstruct { name, .. } if name == "type"),
            "Header should be type construct"
        );

        let trailing = &registry.trailing_after_closer(&custom_open);
        ensure!(
            trailing.len() == 1,
            "Expected 1 trailing element, found {}",
            trailing.len()
        );
        ensure!(
            matches!(&trailing[0].term, SyntaxTerm::NamedConstruct { name, .. } if name == "type"),
            "Trailing should be type construct"
        );

        // Also test equivalent opener inherits the custom headers and trailing:
        let equiv_open = CharTarget::Dc(9802);
        registry
            .register_equivalence(equiv_open.to_u128(), custom_open.to_u128());
        let equiv_headers = &registry.container_header_elements(&equiv_open);
        ensure!(
            equiv_headers.len() == 1,
            "Equiv opener must inherit custom header"
        );
        let equiv_trailing = &registry.trailing_after_closer(&equiv_open);
        ensure!(
            equiv_trailing.len() == 1,
            "Equiv opener must inherit custom trailing"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_source_edit_and_dctext_equivalence_overlay() -> Result<()> {
        let mut registry = SyntaxRuntimeResolver::default();
        let synth_local = DcChar::from_short(9810).to_u128();
        let canon_local = ctb_formats_dcdata::dc::DC_LOCAL_NODE.to_u128();
        registry.register_equivalence(synth_local, canon_local);

        // 1. Test dctext serialization with custom LocalNode role
        let gids = vec![
            synth_local,
            DC_BEGIN_NUMBER.to_u128(),
            DcChar::from_format(199).to_u128(),
            DcChar::from_short(127 + 5).to_u128(),
            DC_END_NUMBER.to_u128(),
        ]; // @L5@
        let dctext_bytes = converters::dctext::dclist_to_dctext_with_resolver(
            &gids, &registry,
        );
        let dctext_str = std::str::from_utf8(&dctext_bytes)?;
        ensure!(dctext_str == "@L5@", "Expected @L5@, found {dctext_str}");

        // 2. Test source preservation with custom resolver
        let mut old_doc = DcMstring::new();
        old_doc.push_char(DC_BEGIN_KV_MAP);
        old_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_ANY);
        old_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_ANY);
        old_doc.push_char(DC_BEGIN_KV_PAIR);
        "key1".encode_dc_mixed(&mut old_doc)?;
        old_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        "val1".encode_dc_mixed(&mut old_doc)?;
        old_doc.push_char(DC_END_KV_PAIR);
        old_doc.push_char(DC_END_KV_MAP);

        let mut new_doc = DcMstring::new();
        new_doc.push_char(DC_BEGIN_KV_MAP);
        new_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_ANY);
        new_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_ANY);
        new_doc.push_char(DC_BEGIN_KV_PAIR);
        "key1".encode_dc_mixed(&mut new_doc)?;
        new_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        "new_val".encode_dc_mixed(&mut new_doc)?;
        new_doc.push_char(DC_END_KV_PAIR);
        new_doc.push_char(DC_END_KV_MAP);

        let preserved =
            ctb_formats_dcstring::source_edit::preserve_source_with_resolver(
                &old_doc, &new_doc, &registry,
            )?;
        ensure!(
            !preserved.as_bytes().is_empty(),
            "Preserved output must not be empty"
        );

        Ok(())
    }

    /// Verifies that literal, identifier, and assignment payloads preserve all
    /// Document Characters (`DcChar`s, including short Dcs, long Dcs, format Dcs,
    /// escaped closers `255 261` / `255 271`, escaped escape `255 255`, and `<equiv>`
    /// aliases) losslessly in `DcMstring` / `DcString` without Plane 14 substitution.
    #[crate::ctb_test]
    fn test_lossless_dc_native_literals_and_identifiers() -> Result<()> {
        let policy = DcProjectionPolicy::strict();

        // 1. Build a DcMstring containing Unicode scalars, short Dcs, escaped 255,
        //    escaped 261, a format Dc, and a long Dc:
        let expected_chars = vec![
            DcChar::from_char('A'),
            DcChar::from_short(517),
            DcChar::from_short(260),
            DcChar::from_short(261),
            DcChar::from_short(255),
            DcChar::from_format(494),
            DcChar::from_long(123_456_789),
            DcChar::from_char('Ω'),
        ];
        let payload_mstr: DcMstring = expected_chars.iter().copied().collect();
        let payload_dc_str = payload_mstr.to_dc_string()?;

        // Roundtrip as DcMstring and DcString through DcMixedEncode / DcMixedDecode:
        ctb_formats_dcstring::assert_dc_document_roundtrip(&payload_mstr)?;
        ctb_formats_dcstring::assert_dc_document_roundtrip(&payload_dc_str)?;

        let encoded_lit = payload_mstr.to_dc_mixed()?;
        let mut arena = DcSyntaxArena::new();
        let root_id = DcDocumentNavigator::parse_arena(
            encoded_lit.as_bytes(),
            &mut arena,
            &policy,
        )?;
        let (_type_header, decoded) = arena
            .decode_literal_with_resolver(
                root_id,
                ctb_formats_dcdata::syntax::default_syntax_resolver().as_ref(),
            )
            .context("Expected Literal node")?;
        ensure!(
            decoded == payload_mstr,
            "Arena Literal node must preserve exact DcMstring"
        );
        let actual_chars: Vec<DcChar> =
            decoded.to_dc_string()?.chars().collect();
        ensure!(
            actual_chars == expected_chars,
            "Decoded DcChar sequence mismatch"
        );

        // Decoding non-Unicode Dcs into a Rust Unicode String must fail cleanly:
        ensure!(
            encoded_lit.decode::<String>(&policy).is_err(),
            "String::decode must reject literals containing non-Unicode Dcs"
        );

        // Single-token <equiv> alias of a Unicode scalar is preserved in DcMstring without
        // lossy canonicalization, and rejected by pure-UTF-8 String::decode:
        let mut registry = SyntaxRuntimeResolver::default();
        let alias_dc = DcChar::from_short(9850);
        registry.register_equivalence(
            alias_dc.to_u128(),
            u128::from(u32::from('Z')),
        );
        let alias_payload: DcMstring =
            [DcChar::from_char('A'), alias_dc, DcChar::from_char('B')]
                .into_iter()
                .collect();
        let encoded_alias_lit = alias_payload.to_dc_mixed()?;
        let preserved_mstr: DcMstring =
            encoded_alias_lit.decode_with_resolver(&registry, &policy)?;
        ensure!(
            preserved_mstr == alias_payload,
            "DcMstring decode must preserve original alias DcChar without lossy canonicalization"
        );
        ensure!(
            encoded_alias_lit
                .decode_with_resolver::<String>(&registry, &policy)
                .is_err(),
            "String decode must reject non-Unicode DcChar even if it has a runtime equivalence"
        );

        // 2. Constrained [string:...] rule over unescaped literal payload containing
        //    escaped closer (261), escaped escape (255), short Dc (517), and long Dc:
        let mut nav = DcDocumentNavigator::from_mstr(&encoded_lit);
        let resolver = default_syntax_resolver();
        let mut eval_ctx = SyntaxEvalContext::new(&**resolver, None);
        let constrained_term = SyntaxTerm::NamedConstruct {
            name: "string".to_owned(),
            subtype: Some(
                ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
                    "string",
                    "u0041 517 260 261 255 f494 [^0] u03a9",
                )?,
            ),
            capture_var: None,
        };
        ensure!(
            nav.eval_term_single(&constrained_term, &mut eval_ctx)?,
            "Constrained [string:...] must match unescaped DcChar sequence losslessly"
        );

        // 3. Lossless Dc-native identifier (270..271) and lexical assignment / bound reference (540):
        let ident_chars = vec![
            DcChar::from_char('v'),
            DcChar::from_short(517),
            DcChar::from_short(271),
            DcChar::from_short(255),
            DcChar::from_long(987_654_321),
        ];
        let ident_mstr: DcMstring = ident_chars.into_iter().collect();
        let mut single_ident_doc = DcMstring::new();
        ctb_formats_dcstring::encode_dc_identifier(
            &mut single_ident_doc,
            &ident_mstr,
        )?;
        let decoded_ident: DcMstring = single_ident_doc.decode(&policy)?;
        ensure!(
            decoded_ident == ident_mstr,
            "Identifier DcMstring roundtrip mismatch"
        );

        let mut assign_doc = DcMstring::new();
        ctb_formats_dcstring::encode_dc_identifier(
            &mut assign_doc,
            &ident_mstr,
        )?;
        assign_doc.push_char(ctb_formats_dcdata::dc::DC_ASSIGN);
        777u64.encode_dc_mixed(&mut assign_doc)?;
        assign_doc.push_char(ctb_formats_dcdata::dc::DC_REFERENCE_BOUND_VALUE);
        ctb_formats_dcstring::encode_dc_identifier(
            &mut assign_doc,
            &ident_mstr,
        )?;

        let mut assign_nav = DcDocumentNavigator::from_mstr(&assign_doc);
        let mut assign_arena = DcSyntaxArena::new();
        assign_nav.parse_document_into_arena(&mut assign_arena, &policy)?;
        let ref_root = *assign_arena
            .roots()
            .get(1)
            .context("Missing bound reference root")?;
        let mut proj_ctx = ctb_formats_dcstring::DcProjectionContext::new(
            &assign_arena,
            &policy,
        );
        let resolved_val: u64 =
            ctb_formats_dcstring::DcMixedDecode::decode_dc_node(
                &mut proj_ctx,
                ref_root,
            )?;
        ensure!(
            resolved_val == 777,
            "Bound reference (540) with non-Unicode Dc identifier must resolve to assigned value 777"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_retained_diagnostics_and_custom_resolver_boundaries() -> Result<()>
    {
        // 1. decode_frame_with_arena retains projection diagnostics (unknown_field,
        //    missing_required_field, malformed_field) in arena.diagnostics():
        let forgiving = DcProjectionPolicy::forgiving();
        let mut incomplete_doc = DcMstring::new();
        incomplete_doc.push_char(DcChar::from_short(401));
        // Unknown field 407:
        incomplete_doc.push_char(DcChar::from_short(407));
        "extra".encode_dc_mixed(&mut incomplete_doc)?;
        // Required field title (400), but count (406) omitted:
        incomplete_doc.push_char(DcChar::from_short(400));
        "hello".encode_dc_mixed(&mut incomplete_doc)?;
        incomplete_doc.push_char(DcChar::from_short(402));

        let mut nav = DcDocumentNavigator::from_mstr(&incomplete_doc);
        let stub = nav
            .next_sibling_stub(&forgiving)?
            .context("Missing frame stub")?;
        let mut arena = DcSyntaxArena::new();
        let rec: OverlaySampleRecord =
            nav.decode_frame_with_arena(&stub, &mut arena, None, &forgiving)?;
        ensure!(rec.title == "hello", "Expected title == hello");
        ensure!(rec.count == 0, "Expected defaulted count == 0");
        ensure!(
            arena
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("Unknown Dc tag")),
            "decode_frame_with_arena must retain unknown_field diagnostic in arena.diagnostics()"
        );
        ensure!(
            arena
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("Missing required field")),
            "decode_frame_with_arena must retain missing_required_field diagnostic in arena.diagnostics()"
        );

        // 2. Malformed field under strict policy records diagnostic without duplication in DcInspection:
        let mut malformed_doc = DcMstring::new();
        malformed_doc.push_char(DcChar::from_short(401));
        malformed_doc.push_char(DcChar::from_short(400));
        "hello".encode_dc_mixed(&mut malformed_doc)?;
        malformed_doc.push_char(DcChar::from_short(406));
        "not_a_number".encode_dc_mixed(&mut malformed_doc)?;
        malformed_doc.push_char(DcChar::from_short(402));

        let strict_insp = malformed_doc
            .inspect_with_policy::<OverlaySampleRecord>(
                &DcProjectionPolicy::strict(),
            );
        ensure!(
            strict_insp.value().is_none(),
            "Strict inspection of malformed field must report error"
        );
        ensure!(
            strict_insp.diagnostics().len() == 1,
            "Expected exactly 1 diagnostic without duplicates, found {}: {:?}",
            strict_insp.diagnostics().len(),
            strict_insp.diagnostics()
        );

        // 3. DcInspection::inspect_with_resolver + replace_field threads custom resolver:
        let mut registry = SyntaxRuntimeResolver::default();
        let synth_rec_open = DcChar::from_short(3801).to_u128();
        let synth_rec_close = DcChar::from_short(3802).to_u128();
        let synth_field_title = DcChar::from_short(3803).to_u128();
        let synth_field_count = DcChar::from_short(3804).to_u128();
        registry.register_equivalence(
            synth_rec_open,
            DcChar::from_short(401).to_u128(),
        );
        registry.register_equivalence(
            synth_rec_close,
            DcChar::from_short(402).to_u128(),
        );
        registry.register_equivalence(
            synth_field_title,
            DcChar::from_short(400).to_u128(),
        );
        registry.register_equivalence(
            synth_field_count,
            DcChar::from_short(406).to_u128(),
        );

        let mut overlay_doc = DcMstring::new();
        overlay_doc.push_char(DcChar::from_u128(synth_rec_open));
        overlay_doc.push_char(DcChar::from_u128(synth_field_title));
        "before".encode_dc_mixed(&mut overlay_doc)?;
        overlay_doc.push_char(DcChar::from_u128(synth_field_count));
        10u64.encode_dc_mixed(&mut overlay_doc)?;
        overlay_doc.push_char(DcChar::from_u128(synth_rec_close));

        let overlay_insp =
            overlay_doc.inspect_with_resolver::<OverlaySampleRecord>(&registry);
        let updated_rec = OverlaySampleRecord {
            title: "after".to_owned(),
            count: 10,
        };
        let replaced_doc = overlay_insp.replace_field("title", &updated_rec)?;
        let replaced_rec: OverlaySampleRecord = replaced_doc
            .decode_with_resolver(&registry, &DcProjectionPolicy::strict())?;
        ensure!(replaced_rec.title == "after", "Replaced title mismatch");
        ensure!(replaced_rec.count == 10, "Replaced count mismatch");

        // 4. Textual binary encapsulation decoding via DcStr::decode_with_resolver uses custom resolver in Cursor::read_payload:
        let mut enc_registry = SyntaxRuntimeResolver::default();
        let synth_digit_zero = DcChar::from_short(3820);
        enc_registry.register_equivalence(
            synth_digit_zero.to_u128(),
            DcChar::from_short(127).to_u128(),
        );
        let mut bin_mstr = DcMstring::new();
        bin_mstr.push_binary(&[0, 0, 0]);
        let canon_dc_str = bin_mstr.to_dc_string()?;
        let mut alias_dc_str = ctb_formats_dcstring::DcString::new();
        for ch in canon_dc_str.chars() {
            if ch == DcChar::from_short(127) {
                alias_dc_str.push(synth_digit_zero);
            } else {
                alias_dc_str.push(ch);
            }
        }
        let decoded_bin: ctb_formats_dcstring::BinaryPayload = alias_dc_str
            .decode_with_resolver(
                &enc_registry,
                &DcProjectionPolicy::strict(),
            )?;
        ensure!(
            decoded_bin.0 == vec![0, 0, 0],
            "Expected 3 zero bytes from custom base64 digit in textual encapsulation"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_output_expansion_preserves_nested_quoting_and_closers() -> Result<()>
    {
        let strict = DcProjectionPolicy::strict();

        let mut say_payload = DcMstring::new();
        say_payload.push_char(DcChar::from_short(400));
        say_payload.push_char(DcChar::from_short(260));
        say_payload.push_char(DcChar::from_short(262));
        say_payload.push_char(DcChar::from_short(264));
        say_payload.push_char(DcChar::from_short(263));
        say_payload.push_char(DcChar::from_char('A'));
        say_payload.push_char(DcChar::from_short(402)); // unescaped 402 inside quoted literal
        say_payload.push_char(DcChar::from_short(255));
        say_payload.push_char(DcChar::from_short(261)); // escaped 261 inside quoted literal
        say_payload.push_char(DcChar::from_char('B'));
        say_payload.push_char(DcChar::from_short(261));
        say_payload.push_char(DcChar::from_short(406));
        42u64.encode_dc_mixed(&mut say_payload)?;
        say_payload.push_char(DcChar::from_short(402)); // quoted outer closer 402

        let say_payload_str = say_payload.to_dc_string()?;
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(401));
        doc.push_char(DcChar::from_short(256));
        doc.push_char(DcChar::from_short(258));
        say_payload_str.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_short(259));

        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        nav.validate_document(&strict)?;

        let mut list_say = DcMstring::new();
        list_say.push_char(DcChar::from_short(255));
        list_say.push_char(DcChar::from_short(311)); // escaped 311 atom
        list_say.push_char(DcChar::from_short(312));
        list_say.push_char(DcChar::from_short(517)); // true atom
        list_say.push_char(DcChar::from_short(311)); // quoted outer list closer

        let list_say_str = list_say.to_dc_string()?;
        let mut list_doc = DcMstring::new();
        list_doc.push_char(DcChar::from_short(310));
        list_doc.push_char(DcChar::from_short(275));
        list_doc.push_char(DcChar::from_short(256));
        list_doc.push_char(DcChar::from_short(258));
        list_say_str.encode_dc_mixed(&mut list_doc)?;
        list_doc.push_char(DcChar::from_short(259));

        let mut list_nav = DcDocumentNavigator::from_mstr(&list_doc);
        list_nav.validate_document(&strict)?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_raised_depth_limits_across_phases() -> Result<()> {
        // Build a 160-deep nested list structure (exceeds DEFAULT_MAX_PROJECTION_DEPTH = 128)
        let raised_depth = 160usize;
        let handle = std::thread::Builder::new()
            .name("dc-raised-depth-qualification".to_owned())
            .stack_size(2 * 1024 * 1024)
            .spawn(move || -> Result<()> {
                let mut doc = DcMstring::new();
                for _ in 0..raised_depth {
                    doc.push_char(DcChar::from_short(310));
                    doc.push_char(DcChar::from_short(275));
                }
                7u64.encode_dc_mixed(&mut doc)?;
                for _ in 0..raised_depth {
                    doc.push_char(DcChar::from_short(311));
                }

                // 1. Default strict policy (max_depth = 128) rejects:
                let default_strict = DcProjectionPolicy::strict();
                let mut nav_default = DcDocumentNavigator::from_mstr(&doc);
                ensure!(
                    nav_default.validate_document(&default_strict).is_err(),
                    "Default strict policy must reject 160-deep document"
                );

                // 2. Raised depth policy (max_depth = 200) succeeds across validation and arena construction:
                let raised_policy =
                    DcProjectionPolicy::strict().with_max_depth(200, DiagnosticAction::Error);
                let mut nav_raised = DcDocumentNavigator::from_mstr(&doc);
                nav_raised.validate_document(&raised_policy)?;

                let mut arena = DcSyntaxArena::new();
                let mut nav_arena = DcDocumentNavigator::from_mstr(&doc);
                nav_arena.parse_document_into_arena(&mut arena, &raised_policy)?;
                ensure!(!arena.roots().is_empty(), "Expected root node in raised-depth arena");

                // 3. Projection depth enforcement on deeply nested Vec<Vec<Vec<Vec<u64>>>>:
                let vec4 = vec![vec![vec![vec![99u64]]]];
                let vec4_doc = vec4.to_dc_mixed()?;
                let low_proj_policy =
                    DcProjectionPolicy::strict().with_max_depth(2, DiagnosticAction::Error);
                // Even if arena has all nodes, projection with max_depth=2 must reject 4-deep Vec:
                let mut vec4_arena = DcSyntaxArena::new();
                let mut vec4_nav = DcDocumentNavigator::from_mstr(&vec4_doc);
                vec4_nav.parse_document_into_arena(&mut vec4_arena, &raised_policy)?;
                let mut proj_ctx =
                    ctb_formats_dcstring::DcProjectionContext::new(&vec4_arena, &low_proj_policy);
                let root_id = *vec4_arena.roots().first().context("Missing vec4 root")?;
                ensure!(
                    <Vec<Vec<Vec<Vec<u64>>>> as ctb_formats_dcstring::DcMixedDecode>::decode_dc_node(
                        &mut proj_ctx,
                        root_id
                    )
                    .is_err(),
                    "Projection must enforce policy.max_depth across nested Vec decoding"
                );
                let decoded_vec4: Vec<Vec<Vec<Vec<u64>>>> = vec4_doc.decode(&raised_policy)?;
                ensure!(decoded_vec4 == vec4, "Raised-depth Vec4 projection mismatch");

                // 4. Inspection, source editing (`preserve_source_with_policy_and_resolver`), and output with raised depth:
                let mut rec_doc = DcMstring::new();
                rec_doc.push_char(DcChar::from_short(401));
                rec_doc.push_char(DcChar::from_short(400));
                "deep".encode_dc_mixed(&mut rec_doc)?;
                rec_doc.push_char(DcChar::from_short(406));
                1u64.encode_dc_mixed(&mut rec_doc)?;
                rec_doc.push_char(DcChar::from_short(402));

                let insp = rec_doc.inspect_with_policy::<OverlaySampleRecord>(&raised_policy);
                let updated = OverlaySampleRecord {
                    title: "edited_deep".to_owned(),
                    count: 2,
                };
                let edited = insp.replace_field("title", &updated)?;
                let edited_text = edited.to_dc_string_with_policy(&raised_policy)?;
                let roundtripped: OverlaySampleRecord = edited_text.decode(&raised_policy)?;
                ensure!(roundtripped.title == "edited_deep", "Edited title mismatch");
                ensure!(roundtripped.count == 1, "Unedited count field must be preserved");

                // Also verify preserve_source_with_policy_and_resolver on the 160-deep document:
                let mut doc2 = DcMstring::new();
                for _ in 0..raised_depth {
                    doc2.push_char(DcChar::from_short(310));
                    doc2.push_char(DcChar::from_short(275));
                }
                8u64.encode_dc_mixed(&mut doc2)?;
                for _ in 0..raised_depth {
                    doc2.push_char(DcChar::from_short(311));
                }
                let reconciled =
                    ctb_formats_dcstring::source_edit::preserve_source_with_policy_and_resolver(
                        &doc,
                        &doc2,
                        &raised_policy,
                        ctb_formats_dcdata::syntax::default_syntax_resolver().as_ref(),
                    )?;
                ensure!(reconciled == doc2, "Reconciled 160-deep document mismatch");

                Ok(())
            })?;
        handle.join().map_err(|_| {
            anyhow::anyhow!("Thread panicked during raised depth qualification")
        })?
    }
}
