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

//! Comprehensive Opaque-Box E2E Test Suite for Document Character (`Dc`) Syntax Parser,
//! `DcSyntaxArena` Deserialization, and `#[derive(DcMixed)]` Refactoring.
//!
//! Tiers covered:
//! - Tier 1: Feature Coverage (Stage 1 data-driven syntax, container framing, format delimiters, strict validation)
//! - Tier 2: Boundary & Corner Cases (empty containers, unclosed delimiters, nested equivalents, depth limits)
//! - Tier 3: Cross-Feature Combinations (key-value maps in checksummed sections, format in optionals, shared contexts)
//! - Tier 5: Adversarial Hardening (tamper detection, truncated byte streams, forward-compatible tags)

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

// ============================================================================
// TIER 1: FEATURE COVERAGE
// ============================================================================

mod tier1_feature_coverage {
    use super::*;
    use ctb_formats_dcdata::syntax::SyntaxRuleResolver;

    /// Verifies sacred container framing: nested containers (`511..512` within `310..311`)
    /// step cleanly without delimiter bleed or premature closing.
    #[crate::ctb_test]
    fn test_tier1_sacred_container_framing_no_bleed() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let fmt_char = DcChar::from_format(228); // f228: FileName format

        let mut doc = DcMstring::new();
        doc.push_char(DC_BEGIN_LIST);
        doc.push_char(DC_TYPE_WILDCARD);

        // Format representation for FileName: 511 [f228] "test.txt" 512
        encode_format_representation(
            &"test.txt".to_string(),
            fmt_char,
            &mut doc,
            &Default::default(),
        )?;

        doc.push_char(DC_END_LIST);

        let mut nav = DcDocumentNavigator::from_mstr(&doc);

        // 1. Root level should observe the outer list stub
        let list_stub = nav
            .next_sibling_stub(&policy)?
            .context("Expected outer list stub")?;
        ensure!(
            list_stub.head_dc == DC_BEGIN_LIST,
            "Outer stub head must be DC_BEGIN_LIST"
        );
        ensure!(
            list_stub.closer_dc == Some(DC_END_LIST),
            "Outer stub closer must be DC_END_LIST"
        );
        ensure!(
            !list_stub.is_unclosed(),
            "Outer list should not be unclosed"
        );

        // 2. Drill into outer list
        nav.enter_frame(&list_stub)?;
        ensure!(nav.depth() == 1, "Nesting depth must be 1 inside list");

        // First stub inside list is type declaration
        let type_stub = nav
            .next_sibling_stub(&policy)?
            .context("Expected type declaration stub")?;
        ensure!(
            type_stub.head_dc == DC_TYPE_WILDCARD,
            "First stub inside list must be type declaration"
        );

        // Child level should observe the inner format representation stub
        let fmt_stub = nav
            .next_sibling_stub(&policy)?
            .context("Expected inner format representation stub")?;
        ensure!(
            fmt_stub.head_dc == DC_BEGIN_FORMAT_REPRESENTATION,
            "Inner stub head must be DC_BEGIN_FORMAT_REPRESENTATION"
        );
        ensure!(
            fmt_stub.closer_dc == Some(DC_END_FORMAT_REPRESENTATION),
            "Inner stub closer must be DC_END_FORMAT_REPRESENTATION"
        );
        ensure!(
            !fmt_stub.is_unclosed(),
            "Inner format representation should not be unclosed"
        );

        // 3. Drill into inner format representation
        nav.enter_frame(&fmt_stub)?;
        ensure!(
            nav.depth() == 2,
            "Nesting depth must be 2 inside format representation"
        );

        // Step inside format representation consumes payload
        let _ = nav.next_sibling_stub(&policy)?;

        // 4. Unwind both frames cleanly
        nav.exit_frame()?;
        ensure!(nav.depth() == 1, "Nesting depth must return to 1");

        // No further siblings inside list
        ensure!(
            nav.next_sibling_stub(&policy)?.is_none(),
            "No more siblings expected inside list"
        );

        nav.exit_frame()?;
        ensure!(nav.depth() == 0, "Nesting depth must return to root");

        // Document level complete
        ensure!(
            nav.next_sibling_stub(&policy)?.is_none(),
            "No more siblings expected at document root"
        );

        Ok(())
    }

    /// Verifies that format rules specify only internal payload syntax, never the
    /// enclosing `511..512` container delimiters. In particular, format evaluation
    /// must NEVER eagerly consume a trailing `Dc 512` (`DC_END_FORMAT_REPRESENTATION`).
    #[crate::ctb_test]
    fn test_tier1_format_delimiters_no_eager_512_consumption() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let fmt_char = DcChar::from_format(228);

        // Two adjacent format representations inside a list
        let mut doc = DcMstring::new();
        doc.push_char(DC_BEGIN_LIST);
        doc.push_char(DC_TYPE_WILDCARD);

        encode_format_representation(
            &"first.txt".to_string(),
            fmt_char,
            &mut doc,
            &Default::default(),
        )?;
        doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        encode_format_representation(
            &"second.txt".to_string(),
            fmt_char,
            &mut doc,
            &Default::default(),
        )?;

        doc.push_char(DC_END_LIST);

        // Strict document validation must succeed: both 511..512 containers match without
        // eager 512 consumption corrupting the second container's boundary.
        validate_dc_mixed_strict(&doc)
            .context("Two adjacent format representations in list must pass strict validation")?;

        // Stepping with navigator verifies both distinct stubs are produced
        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let list_stub = nav
            .next_sibling_stub(&policy)?
            .context("Outer list must be present")?;
        nav.enter_frame(&list_stub)?;

        let _type_stub = nav.next_sibling_stub(&policy)?; // skip type wildcard

        let first_fmt = nav
            .next_sibling_stub(&policy)?
            .context("First format stub must be present")?;
        ensure!(
            first_fmt.head_dc == DC_BEGIN_FORMAT_REPRESENTATION,
            "First child must be format representation"
        );

        let sep = nav
            .next_sibling_stub(&policy)?
            .context("Separator stub must be present")?;
        ensure!(
            sep.head_dc == DC_LIST_ELEMENT_SEPARATOR,
            "Separator stub must be DC_LIST_ELEMENT_SEPARATOR"
        );

        let second_fmt = nav
            .next_sibling_stub(&policy)?
            .context("Second format stub must be present")?;
        ensure!(
            second_fmt.head_dc == DC_BEGIN_FORMAT_REPRESENTATION,
            "Second child must be format representation"
        );

        ensure!(
            nav.next_sibling_stub(&policy)?.is_none(),
            "No more stubs expected in list"
        );

        nav.exit_frame()?;
        Ok(())
    }

    /// Verifies data-driven prefix pattern evaluation via `DatasetRuleResolver`
    /// rather than hardcoded arity functions (`prefix_rule_fixed_arity`).
    #[crate::ctb_test]
    fn test_tier1_data_driven_prefix_operator_evaluation() -> Result<()> {
        let resolver = default_syntax_resolver();
        let sdc_val = |id: u32| DcChar::from_short(id).to_u128();

        // Verify dataset resolver loaded valid syntax rules for core constructs
        ensure!(
            resolver.matches_named_type_starter("value", sdc_val(517)), // Dc 517: Boolean true
            "Resolver must identify Dc 517 as a value starter"
        );
        ensure!(
            resolver.matches_named_type_starter("value", sdc_val(518)), // Dc 518: Boolean false
            "Resolver must identify Dc 518 as a value starter"
        );
        ensure!(
            resolver.matches_named_type_starter("value", sdc_val(310)), // Dc 310: List opener
            "Resolver must identify Dc 310 as a value starter"
        );
        ensure!(
            resolver.matches_named_type_starter("value", sdc_val(511)), // Dc 511: Format opener
            "Resolver must identify Dc 511 as a value starter"
        );

        // Opener and closer mapping is completely data-driven
        ensure!(
            resolver.closer_for_opener(&CharTarget::Dc(310))
                == Some(sdc_val(311)),
            "Resolver must map 310 to closer 311"
        );
        ensure!(
            resolver.closer_for_opener(&CharTarget::Dc(511))
                == Some(sdc_val(512)),
            "Resolver must map 511 to closer 512"
        );
        ensure!(
            resolver.closer_for_opener(&CharTarget::Dc(543))
                == Some(sdc_val(544)),
            "Resolver must map 543 to closer 544"
        );
        ensure!(
            resolver.closer_for_opener(&CharTarget::Dc(559))
                == Some(sdc_val(560)),
            "Resolver must map 559 to closer 560"
        );

        Ok(())
    }

    /// Verifies strict document validation succeeds for well-formed documents.
    #[crate::ctb_test]
    fn test_tier1_document_validation_strict_valid() -> Result<()> {
        let doc = build_typed_list(&[true, false])?;
        validate_dc_mixed_strict(&doc)
            .context("Valid boolean list must pass strict validation")?;

        Ok(())
    }

    /// Verifies strict document validation rejects invalid framing and misplaced tokens.
    #[crate::ctb_test]
    fn test_tier1_document_validation_strict_rejection() -> Result<()> {
        // Mismatched closer: opened with 310, closed with 512
        let mismatched = create_test_mstring(&[
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            DC_BOOLEAN_TRUE,
            DC_END_FORMAT_REPRESENTATION,
        ]);
        ensure!(
            validate_dc_mixed_strict(&mismatched).is_err(),
            "Mismatched closer must be rejected by strict validation"
        );

        // Stray closer without opener
        let stray_closer = create_test_mstring(&[DC_END_LIST]);
        ensure!(
            validate_dc_mixed_strict(&stray_closer).is_err(),
            "Stray closer without opener must be rejected by strict validation"
        );

        Ok(())
    }
}

// ============================================================================
// TIER 2: BOUNDARY & CORNER CASES
// ============================================================================

mod tier2_boundary_corner_cases {
    use super::*;

    /// Verifies that empty containers parse cleanly with zero children
    /// and correct inner spans (`inner_span.start == inner_span.end`).
    #[crate::ctb_test]
    fn test_tier2_empty_containers() -> Result<()> {
        let policy = DcProjectionPolicy::forgiving();
        for (opener, closer, name) in [
            (
                DC_BEGIN_FORMAT_REPRESENTATION,
                DC_END_FORMAT_REPRESENTATION,
                "empty format representation",
            ),
            (
                DC_BEGIN_LEGACY_KV_MAP,
                DC_END_LEGACY_KV_MAP,
                "empty legacy kv map",
            ),
            (DC_BEGIN_KV_MAP, DC_END_KV_MAP, "empty kv map"),
        ] {
            let doc = create_test_mstring(&[opener, closer]);
            ensure!(validate_dc_mixed_strict(&doc).is_err());
            let mut nav = DcDocumentNavigator::from_mstr(&doc);

            let stub = nav
                .next_sibling_stub(&policy)?
                .with_context(|| format!("{name} stub must exist"))?;

            ensure!(
                stub.head_dc == opener,
                "{name}: head_dc must match opener"
            );
            ensure!(
                stub.closer_dc == Some(closer),
                "{name}: closer_dc must match closer"
            );
            ensure!(
                !stub.is_unclosed(),
                "{name}: stub must not be marked unclosed"
            );

            if let Some(inner) = stub.inner_span {
                ensure!(
                    inner.start == inner.end,
                    "{name}: inner span of empty container must have start == end, got {inner:?}"
                );
            } else {
                anyhow::bail!("{name}: expected inner_span to be Some");
            }
        }
        Ok(())
    }

    /// Verifies that unclosed containers are detected and flagged by `is_unclosed()`,
    /// error under strict navigation, and are strictly rejected by `validate_dc_mixed_strict`.
    #[crate::ctb_test]
    fn test_tier2_unclosed_container_delimiters() -> Result<()> {
        let unclosed_list = create_test_mstring(&[
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            DC_BOOLEAN_TRUE,
        ]);

        // Strict mode navigation must error or flag unclosed
        let strict_policy = DcProjectionPolicy::strict();
        let mut strict_nav = DcDocumentNavigator::from_mstr(&unclosed_list);
        let strict_res = strict_nav.next_sibling_stub(&strict_policy);
        ensure!(
            strict_res.is_err()
                || strict_res
                    .is_ok_and(|opt| opt.is_some_and(|s| s.is_unclosed())),
            "Strict navigation must reject or flag unclosed container"
        );

        // Forgiving mode navigation must recover the stub and mark is_unclosed() == true
        let forgiving_policy = DcProjectionPolicy::forgiving();
        let mut forgiving_nav = DcDocumentNavigator::from_mstr(&unclosed_list);
        let stub = forgiving_nav
            .next_sibling_stub(&forgiving_policy)?
            .context("Forgiving navigation must salvage unclosed stub")?;
        ensure!(
            stub.is_unclosed(),
            "Unclosed list must be flagged by stub.is_unclosed()"
        );

        // Strict document validation must reject unclosed container
        ensure!(
            validate_dc_mixed_strict(&unclosed_list).is_err(),
            "Unclosed list must fail strict document validation"
        );

        Ok(())
    }

    /// Verifies nested equivalent lists (`397` and `561`).
    #[crate::ctb_test]
    fn test_tier2_nested_equivalent_representations() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let doc = create_test_mstring(&[
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            DC_EQUIVALENT_REPRESENTATIONS,
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            DC_BOOLEAN_TRUE,
            DC_LIST_ELEMENT_SEPARATOR,
            DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS,
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            DC_BOOLEAN_FALSE,
            DC_END_LIST,
            DC_END_LIST,
            DC_END_LIST,
        ]);

        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let outer =
            nav.next_sibling_stub(&policy)?.context("Outer list stub")?;
        ensure!(outer.head_dc == DC_BEGIN_LIST, "Outer list stub head");
        ensure!(!outer.is_unclosed(), "Outer list must not be unclosed");

        let mut arena = DcSyntaxArena::new();
        let node_id = nav.expand_frame(&outer, &mut arena, &policy)?;

        let node = arena.get(node_id).context("Root node in arena")?;
        ensure!(
            matches!(node.kind, DcSyntaxKind::Container { opener, .. } if opener == DC_BEGIN_LIST),
            "Arena root must be container"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn implicit_representations_and_escaped_tokens_in_operands() -> Result<()> {
        let mut valid_slice = DcMstring::new();
        valid_slice.push_char(DcChar::from_short(374));
        valid_slice.push_char(DcChar::from_short(376));
        valid_slice.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        vec![0u64, 0u64].encode_dc_mixed(&mut valid_slice)?;
        valid_slice.push_char(DcChar::from_short(377));
        16u64.encode_dc_mixed(&mut valid_slice)?;
        validate_dc_mixed_strict(&valid_slice)?;

        let mut escaped_tag_in_slice = DcMstring::new();
        escaped_tag_in_slice.push_char(DcChar::from_short(374));
        escaped_tag_in_slice.push_char(DcChar::from_short(376));
        escaped_tag_in_slice.push_char(DcChar::from_short(255));
        escaped_tag_in_slice.push_char(DcChar::from_short(377));
        escaped_tag_in_slice.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        vec![0u64, 0u64].encode_dc_mixed(&mut escaped_tag_in_slice)?;
        escaped_tag_in_slice.push_char(DcChar::from_short(377));
        16u64.encode_dc_mixed(&mut escaped_tag_in_slice)?;
        ensure!(
            validate_dc_mixed_strict(&escaped_tag_in_slice).is_err(),
            "Escaped Dc 255 377 must not be silently deleted where a [number:positive] operand is required"
        );

        // Escaped delimiters (255 515 and 255 312) inside a 514..515 key-value pair
        let mut kv_doc = DcString::new();
        for short_id in
            [559u32, 275, 275, 514, 255, 515, 312, 255, 312, 515, 560]
        {
            kv_doc.push(DcChar::from_short(short_id));
        }
        let mut arena = DcSyntaxArena::new();
        let policy = DcProjectionPolicy::strict();
        let root_id = DcDocumentNavigator::parse_arena(
            kv_doc.as_bytes(),
            &mut arena,
            &policy,
        )?;
        let mut ctx = DcProjectionContext::new(&arena, &policy);
        let (_, entries) = ctx.extract_kv_map_entries(root_id)?;
        ensure!(
            entries.len() == 1,
            "Expected 1 kv entry, got {}",
            entries.len()
        );
        let (key_id, val_id, _, _) =
            entries.into_iter().next().context("Missing kv entry")??;
        let key_node = arena.get(key_id).context("Missing key node")?;
        let val_node = arena.get(val_id).context("Missing val node")?;
        ensure!(
            key_node.kind == DcSyntaxKind::Atom(DcChar::from_short(515))
                && key_node.is_escaped_atom(),
            "Expected escaped Atom(515) key, got {key_node:?}"
        );
        ensure!(
            val_node.kind == DcSyntaxKind::Atom(DcChar::from_short(312))
                && val_node.is_escaped_atom(),
            "Expected escaped Atom(312) value, got {val_node:?}"
        );

        // Deprecated 313..314 key-value map warns once under strict() and records 1 diagnostic
        let mut legacy_kv = DcString::new();
        for short_id in [313u32, 275, 275, 255, 314, 312, 255, 312, 314] {
            legacy_kv.push(DcChar::from_short(short_id));
        }
        let mut legacy_arena = DcSyntaxArena::new();
        let legacy_root = DcDocumentNavigator::parse_arena(
            legacy_kv.as_bytes(),
            &mut legacy_arena,
            &policy,
        )?;
        ensure!(
            legacy_arena.diagnostics().len() == 1,
            "Expected 1 deprecation diagnostic in arena, got {:?}",
            legacy_arena.diagnostics()
        );
        let mut legacy_ctx = DcProjectionContext::new(&legacy_arena, &policy);
        let (_, legacy_entries) =
            legacy_ctx.extract_kv_map_entries(legacy_root)?;
        ensure!(
            legacy_entries.len() == 1,
            "Expected 1 legacy kv entry, got {}",
            legacy_entries.len()
        );
        let (lkey_id, lval_id, _, _) = legacy_entries
            .into_iter()
            .next()
            .context("Missing legacy kv entry")??;
        ensure!(
            legacy_arena.get(lkey_id).is_some_and(|n| n.kind
                == DcSyntaxKind::Atom(DcChar::from_short(314))
                && n.is_escaped_atom()),
            "Expected escaped Atom(314) key in legacy kv map"
        );
        ensure!(
            legacy_arena.get(lval_id).is_some_and(|n| n.kind
                == DcSyntaxKind::Atom(DcChar::from_short(312))
                && n.is_escaped_atom()),
            "Expected escaped Atom(312) value in legacy kv map"
        );
        let mut reject_deprecated = DcProjectionPolicy::strict();
        reject_deprecated.deprecated_syntax = DiagnosticAction::Error;
        let mut err_arena = DcSyntaxArena::new();
        ensure!(
            DcDocumentNavigator::parse_arena(
                legacy_kv.as_bytes(),
                &mut err_arena,
                &reject_deprecated,
            )
            .is_err(),
            "Deprecated 313..314 must fail when deprecated_syntax is Error"
        );

        let mut resolution = DcMstring::new();
        resolution.push_char(DcChar::from_short(378));
        resolution.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        vec![
            std::time::Duration::from_nanos(1),
            std::time::Duration::from_nanos(1),
        ]
        .encode_dc_mixed(&mut resolution)?;
        validate_dc_mixed_strict(&resolution)?;
        let mut wrong_resolution = DcMstring::new();
        wrong_resolution.push_char(DcChar::from_short(378));
        wrong_resolution.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        vec![true, true].encode_dc_mixed(&mut wrong_resolution)?;
        ensure!(
            validate_dc_mixed_strict(&wrong_resolution).is_err(),
            "Representations bypassed datemagnitude operand type"
        );

        // Dc 388..389 (`:~ ([list:Semantic:fileflag] | [539:])? 389`) accepts 397/561 wrapping
        // both branches of the grouped alternation without explicit `| [397:] | [561:]` in CSV,
        // while still rejecting non-fileflag Dcs inside the list branch.
        let mut valid_flags = DcMstring::new();
        for short_id in [388u32, 397, 310, 275, 310, 275, 409, 311, 312, 539] {
            valid_flags.push_char(DcChar::from_short(short_id));
        }
        valid_flags.push_binary(&[1u8, 2u8]);
        valid_flags.push_char(DcChar::from_short(311));
        valid_flags.push_char(DcChar::from_short(389));
        validate_dc_mixed_strict(&valid_flags)?;

        let mut invalid_flags = DcMstring::new();
        for short_id in [388u32, 397, 310, 275, 310, 275, 403, 311, 311, 389] {
            invalid_flags.push_char(DcChar::from_short(short_id));
        }
        ensure!(
            validate_dc_mixed_strict(&invalid_flags).is_err(),
            "Dc 388 equivalent wrapper must reject non-fileflag Dc 403 inside [list:Semantic:fileflag]"
        );

        // [format] named type (`:[f0..f1114111]`) accepts the full allocated format region up to f1114111
        let mut max_format_repr = DcMstring::new();
        max_format_repr.push_char(DC_BEGIN_FORMAT_REPRESENTATION);
        max_format_repr.push_char(DcChar::from_format(1_114_111));
        max_format_repr.push_char(DC_BOOLEAN_TRUE);
        max_format_repr.push_char(DC_END_FORMAT_REPRESENTATION);
        validate_dc_mixed_strict(&max_format_repr)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn numeric_subtype_constraints_apply_to_raw_and_wrapped_operands()
    -> Result<()> {
        let mut raw = DcMstring::new();
        raw.push_char(DcChar::from_short(376));
        (-1i64).encode_dc_mixed(&mut raw)?;
        let mut wrapped = DcMstring::new();
        wrapped.push_char(DcChar::from_short(376));
        wrapped.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        vec![-1i64, -1i64].encode_dc_mixed(&mut wrapped)?;
        let raw_accepted = validate_dc_mixed_strict(&raw).is_ok();
        let wrapped_accepted = validate_dc_mixed_strict(&wrapped).is_ok();
        ensure!(
            !raw_accepted && !wrapped_accepted,
            "Numeric subtype validation is pending: negative Natural0 accepted (raw={raw_accepted}, wrapped={wrapped_accepted})"
        );
        Ok(())
    }

    /// Verifies that expansion depth limits (`MAX_SYNTAX_EXPANSION_DEPTH` = 32)
    /// prevent infinite recursion or stack exhaustion.
    #[crate::ctb_test]
    fn test_tier2_expansion_depth_limits() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        ensure!(
            MAX_SYNTAX_EXPANSION_DEPTH == 32,
            "MAX_SYNTAX_EXPANSION_DEPTH invariant must be 32"
        );

        let resolver = default_syntax_resolver();
        let mut ctx = SyntaxEvalContext::new(resolver.as_ref(), None);
        ctx.max_depth = 5;

        // Create a 6-deep nested list
        let mut chars = Vec::new();
        for _ in 0..6 {
            chars.push(DC_BEGIN_LIST);
            chars.push(DC_TYPE_WILDCARD);
        }
        for _ in 0..6 {
            chars.push(DC_END_LIST);
        }

        let doc = create_test_mstring(&chars);
        let mut nav = DcDocumentNavigator::from_mstr(&doc);

        // Drilling past max_depth must trigger an error or identify depth boundary
        let mut exceeded = false;
        for _ in 0..6 {
            if let Ok(Some(stub)) = nav.next_sibling_stub(&policy) {
                if nav.depth() >= ctx.max_depth {
                    exceeded = true;
                    break;
                }
                nav.enter_frame(&stub)?;
                let _ = nav.next_sibling_stub(&policy)?; // Skip type wildcard inside list
            } else {
                break;
            }
        }

        ensure!(exceeded, "Navigator nesting should identify depth boundary");
        Ok(())
    }
}

// ============================================================================
// TIER 3: CROSS-FEATURE COMBINATIONS
// ============================================================================

mod tier3_cross_feature_combinations {
    use super::*;

    /// Verifies key-value map (`559..560`) containing pairs (`514..515`)
    /// embedded inside a checksummed section (`543..544 + 545`).
    #[crate::ctb_test]
    fn test_tier3_kv_map_inside_checksummed_section() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let mut mst = DcMstring::new();

        // 1. Begin checksummed section (543)
        mst.push_char(DC_BEGIN_CHECKSUMMED_SECTION);

        let body_start = mst.len();

        // Sequence identifier (546) followed by an integer (e.g. 1u64)
        mst.push_char(DC_SEQUENCE_IDENTIFIER);
        1u64.encode_dc_mixed(&mut mst)?;

        // 2. Begin KV map (559)
        mst.push_char(DC_BEGIN_KV_MAP);
        mst.push_char(DC_TYPE_WILDCARD);
        mst.push_char(DC_TYPE_WILDCARD);

        // First KV pair: 514 [key] 312 [val] 515
        mst.push_char(DC_BEGIN_KV_PAIR);
        mst.push_char(DC_BOOLEAN_TRUE);
        mst.push_char(DC_LIST_ELEMENT_SEPARATOR);
        mst.push_char(DC_BOOLEAN_FALSE);
        mst.push_char(DC_END_KV_PAIR);

        // Close KV map (560)
        mst.push_char(DC_END_KV_MAP);
        let body_end = mst.len();

        // Close checksummed section (544)
        mst.push_char(DC_END_CHECKSUMMED_SECTION);

        // 3. Compute SHA-256 over body slice [body_start..body_end]
        let digest = {
            let mstr_bytes: &[u8] = mst.as_ref();
            let body_bytes = mstr_bytes
                .get(body_start..body_end)
                .context("Body byte slice")?;
            sha256(body_bytes)
        };

        // Append 545 digest
        mst.push_char(DC_SECTION_DIGEST);
        mst.push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;

        // Navigator must step into section and verify valid digest
        let mut nav = DcDocumentNavigator::from_mstr(&mst);
        let section_stub = nav
            .next_sibling_stub(&policy)?
            .context("Checksummed section stub")?;

        ensure!(
            section_stub.head_dc == DC_BEGIN_CHECKSUMMED_SECTION,
            "Stub head must be DC_BEGIN_CHECKSUMMED_SECTION"
        );
        ensure!(
            section_stub.closer_dc == Some(DC_END_CHECKSUMMED_SECTION),
            "Stub closer must be DC_END_CHECKSUMMED_SECTION"
        );

        if let DcFrameHeaderInfo::ChecksummedSection { digest_valid, .. } =
            section_stub.header_info
        {
            ensure!(
                digest_valid,
                "Trailing section digest must be verified as valid"
            );
        } else {
            anyhow::bail!("Expected ChecksummedSection header info");
        }

        // Enter section and step to KV map
        nav.enter_frame(&section_stub)?;

        let _seq = nav.next_sibling_stub(&policy)?; // Sequence identifier
        let kv_stub = nav.next_sibling_stub(&policy)?.context("KV map stub")?;
        ensure!(
            kv_stub.head_dc == DC_BEGIN_KV_MAP,
            "Child stub must be DC_BEGIN_KV_MAP"
        );

        nav.enter_frame(&kv_stub)?;
        ensure!(
            nav.next_sibling_stub(&policy)?
                .context("Key type header")?
                .head_dc
                == DC_TYPE_WILDCARD
        );
        ensure!(
            nav.next_sibling_stub(&policy)?
                .context("Value type header")?
                .head_dc
                == DC_TYPE_WILDCARD
        );
        let pair_stub =
            nav.next_sibling_stub(&policy)?.context("KV pair stub")?;
        ensure!(
            pair_stub.head_dc == DC_BEGIN_KV_PAIR,
            "Pair stub must be DC_BEGIN_KV_PAIR"
        );

        nav.exit_frame()?; // Exit KV map
        nav.exit_frame()?; // Exit Checksummed section

        Ok(())
    }

    /// Verifies format representation (`511..512`) embedded inside an optional wrapper
    /// (`315 OptionalPresent` and `316 OptionalAbsent`).
    #[crate::ctb_test]
    fn test_tier3_format_inside_optional() -> Result<()> {
        let fmt_char = DcChar::from_format(228);

        // Optional present containing format representation
        let mut present_doc = DcMstring::new();
        present_doc.push_char(DC_BEGIN_LIST);
        present_doc.push_char(DC_TYPE_WILDCARD);
        present_doc.push_char(DC_OPTIONAL_PRESENT);
        encode_format_representation(
            &"doc.txt".to_string(),
            fmt_char,
            &mut present_doc,
            &Default::default(),
        )?;
        present_doc.push_char(DC_END_LIST);

        validate_dc_mixed_strict(&present_doc).context(
            "Optional present containing format must pass strict validation",
        )?;

        // Optional absent
        let absent_doc = create_test_mstring(&[
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            DC_OPTIONAL_ABSENT,
            DC_END_LIST,
        ]);
        validate_dc_mixed_strict(&absent_doc)
            .context("Optional absent must pass strict validation")?;

        Ok(())
    }

    /// Verifies `DcSyntaxArena` allocation, retrieval, and clearing lifecycle.
    #[crate::ctb_test]
    fn test_tier3_arena_lifecycle_and_reuse() -> Result<()> {
        let mut arena = DcSyntaxArena::new();
        ensure!(arena.nodes().is_empty(), "New arena must have zero nodes");
        ensure!(arena.roots().is_empty(), "New arena must have zero roots");

        let span1 = DcByteSpan::new(10, 20);
        let id1 = arena.alloc(span1, DcSyntaxKind::Atom(DC_BOOLEAN_TRUE));
        arena.push_root(id1);

        let span2 = DcByteSpan::new(20, 30);
        let id2 = arena.alloc(span2, DcSyntaxKind::Atom(DC_BOOLEAN_FALSE));
        arena.push_root(id2);

        ensure!(arena.nodes().len() == 2, "Arena must hold 2 nodes");
        ensure!(arena.roots().len() == 2, "Arena must hold 2 roots");

        let node1 = arena.get(id1).context("Node 1 must exist")?;
        ensure!(node1.span == span1, "Node 1 span match");
        ensure!(
            matches!(node1.kind, DcSyntaxKind::Atom(ch) if ch == DC_BOOLEAN_TRUE),
            "Node 1 kind match"
        );

        // Clear must reset length while retaining capacity
        arena.clear();

        ensure!(
            arena.nodes().is_empty(),
            "Cleared arena must have zero nodes"
        );
        ensure!(
            arena.roots().is_empty(),
            "Cleared arena must have zero roots"
        );
        ensure!(
            arena.diagnostics().is_empty(),
            "Cleared arena must have zero diagnostics"
        );

        // Reallocating in cleared arena works seamlessly
        let id3 = arena.alloc(span1, DcSyntaxKind::Atom(DC_BOOLEAN_TRUE));
        ensure!(
            id3.0 == 0,
            "First allocation in cleared arena must reuse index 0"
        );

        Ok(())
    }
}

// ============================================================================
// TIER 5: ADVERSARIAL HARDENING
// ============================================================================

mod tier5_adversarial_hardening {
    use super::*;

    #[crate::ctb_test]
    fn test_section_digest_algorithms() -> Result<()> {
        for algorithm in [
            SupportedHashFormat::Sha256,
            SupportedHashFormat::XxHash64,
            SupportedHashFormat::Fnv1a_1024,
        ] {
            let mut mst = DcMstring::new();
            mst.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
            let start = mst.len();
            mst.push_char(DC_SEQUENCE_IDENTIFIER);
            1u64.encode_dc_mixed(&mut mst)?;
            mst.push_char(DC_BOOLEAN_TRUE);
            let mut hasher =
                ctb_formats_checksum::StreamingHasher::new(algorithm);
            hasher.update(
                mst.as_bytes()
                    .get(start..)
                    .context("Missing section body")?,
            );
            let digest = hasher.finalize();
            mst.push_char(DC_END_CHECKSUMMED_SECTION);
            mst.push_char(DC_SECTION_DIGEST);
            mst.push_checksum(
                algorithm
                    .to_format_id()
                    .dc_char()
                    .context("Missing hash format Dc")?,
                &digest,
            )?;
            let text = mst.to_dc_string()?;
            let mut file = tempfile::tempfile()?;
            std::io::Write::write_all(&mut file, mst.as_ref())?;
            for mut nav in [
                DcDocumentNavigator::from_mstr(&mst),
                DcDocumentNavigator::from_dc_str(&text),
                DcDocumentNavigator::from_dcmm_file(file, 0)?,
            ] {
                let stub = nav
                    .next_sibling_stub(&DcProjectionPolicy::strict())?
                    .context("Missing checksummed section")?;
                ensure!(matches!(
                    stub.header_info,
                    DcFrameHeaderInfo::ChecksummedSection {
                        digest_valid: true,
                        ..
                    }
                ));
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_section_digest_untyped_forgiving_recovery() -> Result<()> {
        let mut mst = DcMstring::new();
        mst.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        mst.push_char(DC_SEQUENCE_IDENTIFIER);
        1u64.encode_dc_mixed(&mut mst)?;
        mst.push_char(DC_END_CHECKSUMMED_SECTION);
        mst.push_char(DC_SECTION_DIGEST);
        mst.push_binary(&[0; 32]);
        mst.push_char(DC_BOOLEAN_TRUE);
        let mut strict = DcDocumentNavigator::from_mstr(&mst);
        ensure!(
            strict
                .next_sibling_stub(&DcProjectionPolicy::strict())
                .is_err()
        );
        let mut file = tempfile::tempfile()?;
        std::io::Write::write_all(&mut file, mst.as_ref())?;
        for mut nav in [
            DcDocumentNavigator::from_mstr(&mst),
            DcDocumentNavigator::from_dcmm_file(file, 0)?,
        ] {
            let policy = DcProjectionPolicy::forgiving_quiet();
            let stub = nav
                .next_sibling_stub(&policy)?
                .context("Missing recovered section")?;
            ensure!(matches!(
                stub.header_info,
                DcFrameHeaderInfo::ChecksummedSection {
                    digest_valid: false,
                    ..
                }
            ));
            ensure!(
                nav.next_sibling_stub(&policy)?
                    .context("Missing following sibling")?
                    .head_dc
                    == DC_BOOLEAN_TRUE
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_section_digest_length_rejected_before_materialization() -> Result<()>
    {
        let mut mst = DcMstring::new();
        mst.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        mst.push_char(DC_SEQUENCE_IDENTIFIER);
        1u64.encode_dc_mixed(&mut mst)?;
        mst.push_char(DC_END_CHECKSUMMED_SECTION);
        mst.push_char(DC_SECTION_DIGEST);
        mst.push_checksum(
            ctb_utilities::format_id::DC_SHA256,
            &vec![0; 65_536],
        )?;
        let mut file = tempfile::tempfile()?;
        std::io::Write::write_all(&mut file, mst.as_ref())?;
        for mut nav in [
            DcDocumentNavigator::from_mstr(&mst),
            DcDocumentNavigator::from_dcmm_file(file, 0)?,
        ] {
            let error = nav
                .next_sibling_stub(&DcProjectionPolicy::strict())
                .err()
                .context("Oversized section digest was accepted")?;
            ensure!(
                format!("{error:#}").contains("digest length"),
                "{error:#}"
            );
        }
        Ok(())
    }

    /// Tampering with 1 byte of the checksummed section body MUST cause
    /// digest validation to fail.
    #[crate::ctb_test]
    fn test_tier5_checksummed_section_tamper_detection() -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let mut mst = DcMstring::new();

        mst.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let body_start = mst.len();

        mst.push_char(DC_SEQUENCE_IDENTIFIER);
        1u64.encode_dc_mixed(&mut mst)?;
        mst.push_char(DC_BOOLEAN_TRUE);
        let body_end = mst.len();
        mst.push_char(DC_END_CHECKSUMMED_SECTION);

        let digest = {
            let mstr_bytes: &[u8] = mst.as_ref();
            let body_bytes =
                mstr_bytes.get(body_start..body_end).context("Body slice")?;
            sha256(body_bytes)
        };

        mst.push_char(DC_SECTION_DIGEST);
        mst.push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;

        // Authentic section must have digest_valid == true
        let mut auth_nav = DcDocumentNavigator::from_mstr(&mst);
        let auth_stub = auth_nav
            .next_sibling_stub(&policy)?
            .context("Stub for authentic section")?;
        ensure!(
            matches!(
                auth_stub.header_info,
                DcFrameHeaderInfo::ChecksummedSection {
                    digest_valid: true,
                    ..
                }
            ),
            "Authentic section must be marked digest_valid: true"
        );

        // Construct a tampered section containing DC_BOOLEAN_FALSE, but with the digest of the original body:
        let mut tampered_mst = DcMstring::new();
        tampered_mst.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        tampered_mst.push_char(DC_SEQUENCE_IDENTIFIER);
        1u64.encode_dc_mixed(&mut tampered_mst)?;
        tampered_mst.push_char(DC_BOOLEAN_FALSE);
        tampered_mst.push_char(DC_END_CHECKSUMMED_SECTION);

        tampered_mst.push_char(DC_SECTION_DIGEST);
        tampered_mst
            .push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;

        let mut nav = DcDocumentNavigator::from_mstr(&tampered_mst);
        ensure!(nav.next_sibling_stub(&policy).is_err());
        let mut nav = DcDocumentNavigator::from_mstr(&tampered_mst);
        let stub = nav
            .next_sibling_stub(&DcProjectionPolicy::forgiving())?
            .context("Stub for tampered section")?;

        if let DcFrameHeaderInfo::ChecksummedSection { digest_valid, .. } =
            stub.header_info
        {
            ensure!(
                !digest_valid,
                "Tampered checksummed section must NOT be marked digest_valid"
            );
        } else {
            anyhow::bail!("Expected ChecksummedSection header info");
        }

        // Corrupted section framing (e.g. missing closer) must fail strict validation
        let mut corrupted_framing = DcMstring::new();
        corrupted_framing.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        corrupted_framing.push_char(DC_SEQUENCE_IDENTIFIER);
        1u64.encode_dc_mixed(&mut corrupted_framing)?;
        corrupted_framing.push_char(DC_BOOLEAN_FALSE);
        // Missing DC_END_CHECKSUMMED_SECTION
        corrupted_framing.push_char(DC_SECTION_DIGEST);
        corrupted_framing
            .push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;

        ensure!(
            validate_dc_mixed_strict(&corrupted_framing).is_err(),
            "Corrupted section framing must be rejected by strict validation"
        );

        Ok(())
    }

    /// Verifies that a truncated token stream at EOF errors under strict mode
    /// and is gracefully salvaged under forgiving mode without panics or infinite loops.
    #[crate::ctb_test]
    fn test_tier5_truncated_token_stream_at_eof() -> Result<()> {
        let strict_policy = DcProjectionPolicy::strict();
        let forgiving_policy = DcProjectionPolicy::forgiving();

        let mut mst = DcMstring::new();
        mst.push_char(DC_BEGIN_LIST);
        mst.push_char(DC_TYPE_WILDCARD);
        // Truncate without closer

        // Strict navigation must error on unclosed container at EOF
        let mut strict_nav = DcDocumentNavigator::from_mstr(&mst);
        let strict_res = strict_nav.next_sibling_stub(&strict_policy);
        ensure!(
            strict_res.is_err(),
            "Strict navigation must error on unclosed container at EOF"
        );

        // Forgiving navigation must recover stub marked as unclosed
        let mut forgiving_nav = DcDocumentNavigator::from_mstr(&mst);
        let forgiving_res =
            forgiving_nav.next_sibling_stub(&forgiving_policy)?;
        ensure!(
            forgiving_res.is_some_and(|s| s.is_unclosed()),
            "Forgiving navigation must recover unclosed stub"
        );

        // Strict validation must fail
        ensure!(
            validate_dc_mixed_strict(&mst).is_err(),
            "Truncated stream must fail strict validation"
        );

        Ok(())
    }

    /// Injects forward-compatible / unknown tags into an open container
    /// and verifies policy enforcement.
    #[crate::ctb_test]
    fn test_tier5_unknown_forward_compatible_tags() -> Result<()> {
        let policy = DcProjectionPolicy::forgiving();
        let unknown_tag = DcChar::from_short(9999);
        let doc = create_test_mstring(&[
            DC_BEGIN_LIST,
            DC_TYPE_WILDCARD,
            unknown_tag,
            DC_BOOLEAN_TRUE,
            DC_END_LIST,
        ]);

        let mut nav = DcDocumentNavigator::from_mstr(&doc);

        // Navigator can step over unknown tags in forgiving mode without panic
        let list_stub = nav.next_sibling_stub(&policy)?.context("List stub")?;
        nav.enter_frame(&list_stub)?;

        let child1 = nav.next_sibling_stub(&policy)?;
        ensure!(child1.is_some(), "Navigator must read type tag as stub");

        let child2 = nav.next_sibling_stub(&policy)?;
        ensure!(child2.is_some(), "Navigator must read unknown tag as stub");

        let child3 = nav.next_sibling_stub(&policy)?;
        ensure!(child3.is_some(), "Navigator must advance to next child");

        nav.exit_frame()?;
        Ok(())
    }
}

// ============================================================================
// TIER 4: EXPRESSION EVALUATION & STREAM SPLICING
// ============================================================================

mod tier4_expression_evaluation_and_stream_splicing {
    use super::*;
    use ctb_formats_dcstring::BinaryPayload;
    use std::sync::Arc;

    /// Mock expression evaluator that resolves bound references (`540`) to a mock document.
    struct MockExpressionEvaluator {
        mock_doc: DcMstring,
    }

    impl DcExpressionEvaluator for MockExpressionEvaluator {
        fn eval_expression_for_requirement(
            &self,
            expr_tokens: &[DcChar],
            _requirement: &ValueRequirement<'_>,
            resolver: &dyn SyntaxRuleResolver,
        ) -> Result<Option<DcEvaluatedValue>> {
            if let Some(first) = expr_tokens.first() {
                if resolver.token_fills_role(
                    first.to_u128(),
                    DcRole::EvaluableExpressionStarter,
                ) {
                    return Ok(Some(DcEvaluatedValue::Document(
                        self.mock_doc.clone(),
                    )));
                }
            }
            Ok(None)
        }

        fn eval_stream_splice(
            &self,
            _call_tokens: &[DcChar],
            _resolver: &dyn SyntaxRuleResolver,
        ) -> Result<Option<Vec<DcChar>>> {
            Ok(None)
        }
    }

    /// Verifies that syntax requirements `[string]` and `[number:Natural0]` are satisfied
    /// by evaluable Dc expressions returning that type, and that subtype violations
    /// (e.g., negative numbers for `Natural0`) are rejected.
    #[crate::ctb_test]
    fn test_typed_expression_evaluation_and_subtype_constraints() -> Result<()>
    {
        let resolver = default_syntax_resolver();

        // 1. [string] satisfied by an expression returning a string
        let mut string_doc = DcMstring::new();
        "Hello from expression"
            .to_string()
            .encode_dc_mixed(&mut string_doc)?;

        let string_evaluator = Arc::new(MockExpressionEvaluator {
            mock_doc: string_doc,
        });

        // Document containing an expression (bound value reference Dc 540 + identifier "var")
        let mut expr_doc = DcMstring::new();
        expr_doc.push_char(DcChar::from_short(540));
        expr_doc.push_char(DC_BEGIN_IDENTIFIER);
        expr_doc.push_str("var");
        expr_doc.push_char(DC_END_IDENTIFIER);
        let mut nav = DcDocumentNavigator::from_mstr(&expr_doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ctx.evaluator = Some(string_evaluator);

        let string_term = SyntaxTerm::NamedConstruct {
            name: "string".to_string(),
            subtype: None,
            capture_var: None,
        };
        let string_matched = nav.eval_term_single(&string_term, &mut ctx)?;
        ensure!(
            string_matched,
            "[string] must be satisfied by expression evaluating to string"
        );

        // 2. [number:Natural0] satisfied by an expression returning a non-negative number
        let mut natural_doc = DcMstring::new();
        42u64.encode_dc_mixed(&mut natural_doc)?;

        let natural_evaluator = Arc::new(MockExpressionEvaluator {
            mock_doc: natural_doc,
        });

        let mut nav = DcDocumentNavigator::from_mstr(&expr_doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ctx.evaluator = Some(natural_evaluator);

        let natural_term = SyntaxTerm::NamedConstruct {
            name: "number".to_string(),
            subtype: Some(
                ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
                    "number", "Natural0",
                )?,
            ),
            capture_var: None,
        };
        let natural_matched = nav.eval_term_single(&natural_term, &mut ctx)?;
        ensure!(
            natural_matched,
            "[number:Natural0] must be satisfied by expression evaluating to non-negative number"
        );

        // 3. [number:Natural0] rejected when the expression returns a negative number
        let mut negative_doc = DcMstring::new();
        (-42i64).encode_dc_mixed(&mut negative_doc)?;

        let negative_evaluator = Arc::new(MockExpressionEvaluator {
            mock_doc: negative_doc,
        });

        let mut nav = DcDocumentNavigator::from_mstr(&expr_doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ctx.evaluator = Some(negative_evaluator);

        let negative_matched = nav.eval_term_single(&natural_term, &mut ctx)?;
        ensure!(
            !negative_matched,
            "[number:Natural0] must reject expression evaluating to negative number"
        );

        Ok(())
    }

    /// Verifies expression evaluation fallback for `[data]` and `[identifier]`.
    #[crate::ctb_test]
    fn test_expression_fallback_for_data_and_identifier() -> Result<()> {
        let resolver = default_syntax_resolver();

        // 1. [data] satisfied by an expression returning binary data (Dc 203)
        let mut data_doc = DcMstring::new();
        BinaryPayload::new(vec![0xAA, 0xBB, 0xCC])
            .encode_dc_mixed(&mut data_doc)?;

        let data_evaluator =
            Arc::new(MockExpressionEvaluator { mock_doc: data_doc });

        let mut expr_doc = DcMstring::new();
        expr_doc.push_char(DcChar::from_short(540));
        expr_doc.push_char(DC_BEGIN_IDENTIFIER);
        expr_doc.push_str("data_var");
        expr_doc.push_char(DC_END_IDENTIFIER);

        let mut nav = DcDocumentNavigator::from_mstr(&expr_doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ctx.evaluator = Some(data_evaluator);

        let data_term = SyntaxTerm::NamedConstruct {
            name: "data".to_string(),
            subtype: None,
            capture_var: None,
        };
        let data_matched = nav.eval_term_single(&data_term, &mut ctx)?;
        ensure!(
            data_matched,
            "[data] must be satisfied by expression evaluating to binary data"
        );

        // 2. [identifier] satisfied by an expression returning an identifier
        let mut id_doc = DcMstring::new();
        id_doc.push_char(DC_BEGIN_IDENTIFIER);
        id_doc.push_str("evaluated_id");
        id_doc.push_char(DC_END_IDENTIFIER);

        let id_evaluator =
            Arc::new(MockExpressionEvaluator { mock_doc: id_doc });

        let mut nav = DcDocumentNavigator::from_mstr(&expr_doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ctx.evaluator = Some(id_evaluator);

        let id_term = SyntaxTerm::NamedConstruct {
            name: "identifier".to_string(),
            subtype: None,
            capture_var: None,
        };
        let id_matched = nav.eval_term_single(&id_term, &mut ctx)?;
        ensure!(
            id_matched,
            "[identifier] must be satisfied by expression evaluating to identifier"
        );

        Ok(())
    }

    /// Verifies static type checking and compatibility for `ReferenceNamedObject` (`276 [type] [identifier]`).
    #[crate::ctb_test]
    fn test_reference_named_object_type_compatibility() -> Result<()> {
        let resolver = default_syntax_resolver();

        // 276 [type: 264 (string)] [id: "my_str"]
        let mut string_ref = DcMstring::new();
        string_ref.push_char(DcChar::from_short(276));
        string_ref.push_char(DcChar::from_short(264)); // f8 UTF-8 string format
        string_ref.push_char(DC_BEGIN_IDENTIFIER);
        string_ref.push_str("my_str");
        string_ref.push_char(DC_END_IDENTIFIER);

        // 276 [type: DC_TYPE_NUMBER (number)] [id: "my_num"]
        let mut number_ref = DcMstring::new();
        number_ref.push_char(DcChar::from_short(276));
        number_ref.push_char(ctb_formats_dcdata::dc::DC_TYPE_NUMBER);
        number_ref.push_char(DC_BEGIN_IDENTIFIER);
        number_ref.push_str("my_num");
        number_ref.push_char(DC_END_IDENTIFIER);

        let string_term = SyntaxTerm::NamedConstruct {
            name: "string".to_string(),
            subtype: None,
            capture_var: None,
        };
        let number_term = SyntaxTerm::NamedConstruct {
            name: "number".to_string(),
            subtype: None,
            capture_var: None,
        };

        // 1. String ref satisfies [string] requirement
        let mut nav = DcDocumentNavigator::from_mstr(&string_ref);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            nav.eval_term_single(&string_term, &mut ctx)?,
            "276 [string] must satisfy [string]"
        );

        // 2. String ref rejected for [number] requirement
        let mut nav = DcDocumentNavigator::from_mstr(&string_ref);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            !nav.eval_term_single(&number_term, &mut ctx)?,
            "276 [string] must reject [number]"
        );

        // 3. Number ref satisfies [number] requirement
        let mut nav = DcDocumentNavigator::from_mstr(&number_ref);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            nav.eval_term_single(&number_term, &mut ctx)?,
            "276 [number] must satisfy [number]"
        );

        // 4. Number ref rejected for [string] requirement
        let mut nav = DcDocumentNavigator::from_mstr(&number_ref);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            !nav.eval_term_single(&string_term, &mut ctx)?,
            "276 [number] must reject [string]"
        );

        // 5. Explicit type wrapped in 262..263 type def
        let mut wrapped_string_ref = DcMstring::new();
        wrapped_string_ref.push_char(DcChar::from_short(276));
        wrapped_string_ref.push_char(DC_BEGIN_TYPE_DEF);
        wrapped_string_ref.push_char(DcChar::from_short(264));
        wrapped_string_ref.push_char(DC_END_TYPE_DEF);
        wrapped_string_ref.push_char(DC_BEGIN_IDENTIFIER);
        wrapped_string_ref.push_str("wrapped_str");
        wrapped_string_ref.push_char(DC_END_IDENTIFIER);

        let mut nav = DcDocumentNavigator::from_mstr(&wrapped_string_ref);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            nav.eval_term_single(&string_term, &mut ctx)?,
            "276 [262 264 263] must satisfy [string]"
        );
        let mut nav = DcDocumentNavigator::from_mstr(&wrapped_string_ref);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            !nav.eval_term_single(&number_term, &mut ctx)?,
            "276 [262 264 263] must reject [number]"
        );

        Ok(())
    }

    /// Verifies `DefaultDcExpressionEvaluator` evaluates `EquivalentRepresentations` (397).
    #[crate::ctb_test]
    fn test_default_evaluator_equivalent_representations() -> Result<()> {
        let resolver = default_syntax_resolver();
        let evaluator = DefaultDcExpressionEvaluator;

        // Build 397 with two representations: [true] and [42]
        let mut equiv_doc = DcMstring::new();
        equiv_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        equiv_doc.push_char(DC_BEGIN_LIST);
        equiv_doc.push_char(DC_TYPE_ANY);
        equiv_doc.push_char(DC_BOOLEAN_TRUE);
        equiv_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        42u64.encode_dc_mixed(&mut equiv_doc)?;
        equiv_doc.push_char(DC_END_LIST);

        let tokens: Vec<DcChar> = equiv_doc.to_dc_string()?.chars().collect();

        // 1. Evaluate for [number:Natural0]
        let nat0_sub = ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
            "number", "Natural0",
        )?;
        let num_req = ValueRequirement::NamedConstruct {
            name: "number",
            subtype: Some(&nat0_sub),
        };
        let res = evaluator.eval_expression_for_requirement(
            &tokens,
            &num_req,
            &**resolver,
        )?;
        ensure!(
            res.is_some(),
            "Default evaluator must find matching candidate for [number:Natural0]"
        );

        // 2. Evaluate for [string] (no candidate in list)
        let str_req = ValueRequirement::NamedConstruct {
            name: "string",
            subtype: None,
        };
        let res = evaluator.eval_expression_for_requirement(
            &tokens,
            &str_req,
            &**resolver,
        )?;
        ensure!(
            res.is_none(),
            "Default evaluator must return None when no candidate satisfies [string]"
        );

        Ok(())
    }

    /// Verifies that a Group pattern wrapping [number:Natural0] properly checks subtype
    /// constraints on an `EquivalentRepresentations` set.
    #[crate::ctb_test]
    fn test_group_pattern_wrapping_constrained_number_in_equivalent_set()
    -> Result<()> {
        let resolver = default_syntax_resolver();

        // 397 with negative number -42 only
        let mut neg_equiv = DcMstring::new();
        neg_equiv.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        neg_equiv.push_char(DC_BEGIN_LIST);
        neg_equiv.push_char(DC_TYPE_ANY);
        (-42i64).encode_dc_mixed(&mut neg_equiv)?;
        neg_equiv.push_char(DC_END_LIST);

        // Group wrapping [number:Natural0]
        let group_term =
            SyntaxTerm::Group(SyntaxPattern::Sequence(vec![SyntaxElement {
                term: SyntaxTerm::NamedConstruct {
                    name: "number".to_string(),
                    subtype: Some(
                        ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
                            "number", "Natural0",
                        )?,
                    ),
                    capture_var: None,
                },
                quantifier: Quantifier::ExactOne,
            }]));

        let mut nav = DcDocumentNavigator::from_mstr(&neg_equiv);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        let matched = nav.eval_term_single(&group_term, &mut ctx)?;
        ensure!(
            !matched,
            "Group wrapping [number:Natural0] must reject equivalent set with negative number"
        );

        // 397 with non-negative number 42
        let mut pos_equiv = DcMstring::new();
        pos_equiv.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        pos_equiv.push_char(DC_BEGIN_LIST);
        pos_equiv.push_char(DC_TYPE_ANY);
        42u64.encode_dc_mixed(&mut pos_equiv)?;
        pos_equiv.push_char(DC_END_LIST);

        let mut nav = DcDocumentNavigator::from_mstr(&pos_equiv);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        let matched = nav.eval_term_single(&group_term, &mut ctx)?;
        ensure!(
            matched,
            "Group wrapping [number:Natural0] must accept equivalent set with non-negative number"
        );

        Ok(())
    }

    /// Output can close its enclosing block and ends with a line feed.
    #[crate::ctb_test]
    fn test_lang_say_output_closes_container_and_adds_line_feed() -> Result<()>
    {
        let policy = DcProjectionPolicy::strict();
        let resolver = default_syntax_resolver();

        // 286 (Begin italicized text)
        // 256 (void lang.say(String))
        // 258 (param opener)
        // 260 (literal opener)
        // 262 (type header opener)
        // 264 (f8 UTF-8 format)
        // 263 (type header closer)
        // 57 86 93 93 96 30 18 72 96 99 93 85 19 ("Hello, World!")
        // 287 (End italicized text)
        // 261 (literal closer)
        // 259 (param closer)
        let token_ids: [u32; 23] = [
            286, 256, 258, 260, 262, 264, 263, 57, 86, 93, 93, 96, 30, 18, 72,
            96, 99, 93, 85, 19, 287, 261, 259,
        ];
        let chars: Vec<DcChar> =
            token_ids.iter().map(|&id| DcChar::from_short(id)).collect();
        let doc = create_test_mstring(&chars);

        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let first = nav.read_next_token()?.context("Missing opening Dc 286")?;
        ensure!(
            first == DcChar::from_short(286),
            "Expected Dc 286, found {first}"
        );

        let evaluator = DefaultDcExpressionEvaluator;
        let spliced =
            nav.splice_stream_invocation(&evaluator, &**resolver, &policy)?;
        ensure!(spliced, "Output must enter the evaluated stream");
        let mut expected: Vec<DcChar> =
            chars.iter().skip(7).take(14).copied().collect();
        expected.push(DcChar::from('\n'));
        ensure!(
            nav.spliced_tokens() == expected,
            "Output must preserve its closer and append a final line feed"
        );
        let mut validation = DcDocumentNavigator::from_mstr(&doc);
        validation.validate_document(&policy)?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_historical_lang_say_emits_unescaped_output_and_line_feed()
    -> Result<()> {
        let revision = 8_589_958_834;
        let graph = ctb_formats_dcdata::seed_graph::SeedGraphIndex::load_at_most_recent_from_asset_bundle(revision)?;
        let resolver = DatasetRuleResolver::from_seed_graph(&graph)?;
        let say = DcChar::from_short(256);
        ensure!(
            resolver
                .resolve_wasm_definition_tokens(say.to_u128())
                .is_none(),
            "Historical snapshot unexpectedly contains a graph WASM definition"
        );

        let mut document = DcMstring::new();
        for token in [
            DcChar::from_short(641),
            DcChar::from_long(revision),
            say,
            DcChar::from_short(258),
            DcChar::from_short(260),
            DcChar::from_short(262),
            DcChar::from_short(264),
            DcChar::from_short(263),
            DcChar::from('A'),
            DcChar::from_short(255),
            DcChar::from_short(261),
            DcChar::from('B'),
            DcChar::from_short(261),
            DcChar::from_short(259),
        ] {
            document.push_char(token);
        }

        let mut navigator = DcDocumentNavigator::from_mstr_with_policy(
            &document,
            &DcProjectionPolicy::strict(),
        );
        ensure!(
            navigator.document_most_recent_node_id() == Some(revision),
            "Historical pin was not selected"
        );
        ensure!(
            navigator.read_next_token()? == Some(DcChar::from_short(641)),
            "Missing historical pin marker"
        );
        ensure!(
            navigator.read_next_token()? == Some(DcChar::from_long(revision)),
            "Unexpected historical pin"
        );
        for token in [
            DcChar::from('A'),
            DcChar::from_short(261),
            DcChar::from('B'),
            DcChar::from('\n'),
        ] {
            ensure!(
                navigator.read_next_token()? == Some(token),
                "Historical lang.say emitted an unexpected output token"
            );
        }
        ensure!(
            navigator.read_next_token()?.is_none(),
            "Historical lang.say emitted extra output"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_lang_say_line_feed_and_literal_error_cases() -> Result<()> {
        let historical =
            DatasetRuleResolver::load_at_most_recent(8_589_958_834)?;
        let current = default_syntax_resolver();
        for resolver in [current.as_ref(), &historical] {
            let evaluator = DefaultDcExpressionEvaluator;
            for (payload, expected) in [
                (Vec::new(), vec![DcChar::from('\n')]),
                (
                    vec![DcChar::from('A')],
                    vec![DcChar::from('A'), DcChar::from('\n')],
                ),
                (
                    vec![DcChar::from('A'), DcChar::from('\n')],
                    vec![DcChar::from('A'), DcChar::from('\n')],
                ),
                (
                    vec![DcChar::from('\r'), DcChar::from('\n')],
                    vec![DcChar::from('\r'), DcChar::from('\n')],
                ),
                (
                    vec![DcChar::from('\r')],
                    vec![DcChar::from('\r'), DcChar::from('\n')],
                ),
                (vec![DcChar::from_short(120)], vec![DcChar::from_short(120)]),
                (
                    vec![DcChar::from_short(255), DcChar::from_short(261)],
                    vec![
                        DcChar::from_short(255),
                        DcChar::from_short(261),
                        DcChar::from('\n'),
                    ],
                ),
            ] {
                let mut call = create_test_mstring(&[
                    DcChar::from_short(256),
                    DcChar::from_short(258),
                ]);
                let text = create_test_mstring(&payload);
                text.encode_dc_mixed(&mut call)?;
                call.push_char(DcChar::from_short(259));
                let tokens: Vec<DcChar> =
                    call.to_dc_string()?.chars().collect();
                let actual = evaluator
                    .eval_stream_splice(&tokens, resolver)?
                    .context("lang.say did not emit output")?;
                ensure!(
                    actual == expected,
                    "lang.say newline or escaping mismatch: {actual:?} != {expected:?}"
                );
                let result = evaluator
                    .eval_expression_for_requirement(
                        &tokens,
                        &ValueRequirement::NamedConstruct {
                            name: "value",
                            subtype: None,
                        },
                        resolver,
                    )?
                    .context("lang.say did not return its evaluated output")?;
                let DcEvaluatedValue::Document(result) = result else {
                    bail!(
                        "lang.say must produce the same document result as its output"
                    );
                };
                let result_tokens: Vec<DcChar> =
                    result.to_dc_string()?.chars().collect();
                ensure!(
                    result_tokens == actual,
                    "Value evaluation and stream emission must agree"
                );
                let missing_closer = tokens
                    .get(..tokens.len().saturating_sub(1))
                    .context("Missing call tokens")?;
                ensure!(
                    evaluator
                        .eval_stream_splice(missing_closer, resolver)
                        .is_err(),
                    "Missing parameter closer must produce an error"
                );
            }
            let non_string = create_test_mstring(&[
                DcChar::from_short(256),
                DcChar::from_short(258),
                DcChar::from_short(260),
                DC_BEGIN_TYPE_DEF,
                DcChar::from_short(280),
                DC_END_TYPE_DEF,
                DcChar::from('A'),
                DcChar::from_short(261),
                DcChar::from_short(259),
            ]);
            let tokens: Vec<DcChar> =
                non_string.to_dc_string()?.chars().collect();
            ensure!(
                evaluator.eval_stream_splice(&tokens, resolver).is_err(),
                "Non-string literal arguments must be rejected"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_lang_say_historical_hello_world_fixture_outputs() -> Result<()> {
        use ctb_formats_dcstring::converters::{ascii, dcal};

        let plain = ascii::ascii_to_dcmstring(include_bytes!(
            "../../dct_el/fixtures/examples/hello-world/hello-world.emd"
        ))?
        .0;
        let idiomatic = dcal::dcsh_to_dcmstring(include_bytes!(
            "../../dct_el/fixtures/examples/hello-world/idiomatic-hello-world.ems"
        ))?.0;
        let historical =
            DatasetRuleResolver::load_at_most_recent(8_589_958_834)?;
        let current = default_syntax_resolver();
        for resolver in [current.as_ref(), &historical] {
            for (document, expected) in [
                (&plain, include_bytes!(
                    "../../dct_el/fixtures/examples/hello-world/hello-world.out"
                ).as_slice()),
                (&idiomatic, include_bytes!(
                    "../../dct_el/fixtures/examples/hello-world/idiomatic-hello-world.out"
                ).as_slice()),
            ] {
                let mut navigator = DcDocumentNavigator::from_mstr(document);
                navigator.set_pinned_resolver(Some(Arc::new(resolver.clone())));
                let mut evaluated = DcMstring::new();
                while let Some(token) = navigator.read_next_token()? {
                    evaluated.push_char(token);
                }
                let actual = ascii::dcmstring_to_ascii_with_settings(
                    &evaluated,
                    &ascii::AsciiSettings {
                        normalization: Some(DcNormalizationMode::All),
                        ..Default::default()
                    },
                )?.0;
                ensure!(actual == expected,
                    "Historical hello-world output mismatch: {actual:?} != {expected:?}");
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    #[expect(
        clippy::panic_in_result_fn,
        reason = "Regression test assertions intentionally panic on mismatches; this function is not production code"
    )]
    fn test_gate3_routine_header_uses_generated_graph_history() -> Result<()> {
        use std::collections::BTreeSet;

        use ctb_formats_dcdata::graph_ledger::{
            decode_nodes_from_ctbnbdl_bytes, encode_nodes_to_ctbnbdl_bytes,
            partition_active_and_inactive_nodes, update_ledger_in_memory,
        };
        use ctb_formats_dcdata::seed_graph::SeedGraphIndex;

        let contains_long_graph_ref = |raw: &str| -> bool {
            raw.split(|ch: char| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        '<' | '>' | '@' | '(' | ')' | ',' | '[' | ']'
                    )
            })
            .any(|tok| {
                matches!(
                    ctb_formats_dcdata::DcShorthand::parse(tok),
                    Ok(ctb_formats_dcdata::DcShorthand::Long(_))
                )
            })
        };
        let strip_long_graph_refs =
            |source: &[ctb_formats_dcdata::dc_def::DcDefn]| {
                let mut cloned = source.to_vec();
                for defn in &mut cloned {
                    defn.decompositions
                        .retain(|item| !contains_long_graph_ref(item));
                    defn.cross_references
                        .retain(|item| !contains_long_graph_ref(item));
                    defn.implies.retain(|item| !contains_long_graph_ref(item));
                    defn.based_on.retain(|item| !contains_long_graph_ref(item));
                    defn.os_associations
                        .retain(|item| !contains_long_graph_ref(item));
                }
                cloned
            };
        let definitions = strip_long_graph_refs(
            ctb_formats_dcdata::lookup::get_all_dc_defns(),
        );
        let formats = strip_long_graph_refs(
            ctb_formats_dcdata::lookup::get_all_format_defns(),
        );
        let scripts: BTreeSet<String> = definitions
            .iter()
            .chain(formats.iter())
            .map(|definition| definition.script.clone())
            .filter(|script| !script.is_empty())
            .collect();
        let named_with_routine = |syntax: &str| -> Result<Vec<u8>> {
            let table = csv_tools::parse_csv_reader(
                &include_bytes!("../../dcdata/data-src/README-named-types.csv")
                    .to_vec(),
                csv_tools::CsvParseOptions {
                    has_header: true,
                    ..Default::default()
                },
            )?;
            let mut writer = csv::Writer::from_writer(Vec::new());
            writer.write_record(
                table.header().context("Missing named-type header")?,
            )?;
            let mut replaced = false;
            for row in table.rows_iter() {
                let mut row = row.to_vec();
                if row.first().is_some_and(|name| name == "Routine") {
                    *row.get_mut(1).context("Missing Routine syntax")? =
                        syntax.to_owned();
                    replaced = true;
                }
                writer.write_record(row)?;
            }
            ensure!(replaced, "Missing Routine named rule");
            Ok(writer.into_inner()?)
        };
        let named = named_with_routine(
            ":((260 262 [280:] 263 [^261]+ 261) | [2240:])",
        )?;
        let (original, _) = update_ledger_in_memory(
            Vec::new(),
            &definitions,
            &formats,
            &scripts,
            Some(&named),
        )?;
        let revision1 = original.last().context("Empty initial ledger")?.id;
        let initial = SeedGraphIndex::from_nodes(original.clone());
        let initial_resolver = DatasetRuleResolver::from_seed_graph(&initial)?;
        assert_eq!(
            initial_resolver.resolve_named_type("Routine"),
            default_syntax_resolver().resolve_named_type("Routine")
        );

        let routine = create_test_mstring(&[
            DcChar::from_short(260),
            DC_BEGIN_TYPE_DEF,
            DcChar::from_short(280),
            DC_END_TYPE_DEF,
            DcChar::from('A'),
            DcChar::from_short(261),
        ]);
        let pin = |body: &DcMstring, revision| -> Result<DcMstring> {
            let mut document = create_test_mstring(&[
                DcChar::from_short(641),
                DcChar::from_long(revision),
            ]);
            for token in body.to_dc_string()?.chars() {
                document.push_char(token);
            }
            Ok(document)
        };
        let observe = |document: &DcMstring,
                       resolver: &DatasetRuleResolver|
         -> Result<(bool, u64, Vec<String>)> {
            let mut navigator = DcDocumentNavigator::from_mstr(document);
            navigator.set_pinned_resolver(Some(Arc::new(resolver.clone())));
            assert_eq!(
                navigator.read_next_token()?,
                Some(DcChar::from_short(641))
            );
            let revision =
                navigator.read_next_token()?.context("Missing pin")?;
            assert!(
                (ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START
                ..=ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END)
                    .contains(&revision.to_u128())
            );
            let mut context = SyntaxEvalContext::new(resolver, None);
            let matched = navigator.eval_term_single(
                &SyntaxTerm::NamedConstruct {
                    name: "Routine".to_owned(),
                    subtype: None,
                    capture_var: None,
                },
                &mut context,
            )?;
            Ok((
                matched,
                navigator.position(),
                context
                    .diagnostics
                    .iter()
                    .map(|diagnostic| diagnostic.message.clone())
                    .collect(),
            ))
        };
        let document1 = pin(&routine, revision1)?;
        let before = observe(&document1, &initial_resolver)?;
        assert_eq!(before, (true, u64::try_from(document1.len())?, Vec::new()));
        let historical_revision = 8_589_958_834;
        let historical =
            DatasetRuleResolver::load_at_most_recent(historical_revision)?;
        let historical_document = pin(&routine, historical_revision)?;
        assert_eq!(
            observe(&historical_document, &historical)?,
            (true, u64::try_from(historical_document.len())?, Vec::new())
        );

        let updated_named =
            named_with_routine(":(u52)? 260 262 [280:] 263 [^261]+ 261")?;
        let (updated, statistics) = update_ledger_in_memory(
            original.clone(),
            &definitions,
            &formats,
            &scripts,
            Some(&updated_named),
        )?;
        assert_eq!(updated.get(..original.len()), Some(original.as_slice()));
        assert!(statistics.nodes_superseded > 0);
        let revision2 = updated.last().context("Empty updated ledger")?.id;
        assert!(revision2 > revision1);
        let (active, history) = partition_active_and_inactive_nodes(&updated);
        assert!(!history.is_empty());
        let active = decode_nodes_from_ctbnbdl_bytes(
            &encode_nodes_to_ctbnbdl_bytes(&active)?,
        )?;
        let history = decode_nodes_from_ctbnbdl_bytes(
            &encode_nodes_to_ctbnbdl_bytes(&history)?,
        )?;
        let resolve = |revision| {
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(revision2),
                active.clone(),
                Some(revision2),
                history.clone(),
                revision,
            )
        };
        let old = DatasetRuleResolver::from_seed_graph(&resolve(revision1)?)?;
        let new = DatasetRuleResolver::from_seed_graph(&resolve(revision2)?)?;
        assert_eq!(observe(&document1, &old)?, before);
        let document2 = pin(&routine, revision2)?;
        assert_eq!(
            observe(&document2, &new)?,
            (true, u64::try_from(document2.len())?, Vec::new())
        );

        let mut prefixed = DcMstring::new();
        prefixed.push_char(DcChar::from('R'));
        for token in routine.to_dc_string()?.chars() {
            prefixed.push_char(token);
        }
        assert!(!observe(&pin(&prefixed, revision1)?, &old)?.0);
        let prefixed_document = pin(&prefixed, revision2)?;
        assert_eq!(
            observe(&prefixed_document, &new)?,
            (true, u64::try_from(prefixed_document.len())?, Vec::new())
        );
        let malformed = create_test_mstring(&[
            DcChar::from_short(260),
            DC_BEGIN_TYPE_DEF,
            DcChar::from_short(264),
            DC_END_TYPE_DEF,
            DcChar::from('A'),
            DcChar::from_short(261),
        ]);
        assert!(!observe(&pin(&malformed, revision1)?, &old)?.0);
        assert!(!observe(&pin(&malformed, revision2)?, &new)?.0);
        assert!(
            resolve(revision2.checked_add(1).context("Revision overflow")?)
                .unwrap_err()
                .to_string()
                .contains("newer System graph snapshot")
        );

        let mut expected = DcMstring::new();
        expected.push_char(DC_BOOLEAN_TRUE);
        let encoded_value = i32::from_le_bytes(
            expected
                .as_bytes()
                .get(DCMM_HEADER_LEN..)
                .context("Missing encoded output token")?
                .try_into()?,
        );
        let mut executable = create_test_mstring(&[
            DcChar::from_short(260),
            DC_BEGIN_TYPE_DEF,
            DcChar::from_short(280),
            DcChar::from_u128(
                FormatId::I32.dc_id().context("Missing i32 type")?,
            ),
            DC_END_TYPE_DEF,
        ]);
        for (address, value) in [(64i32, encoded_value), (8, 64), (12, 4)] {
            executable.push_char(DcChar::from_short(712));
            address.encode_dc_mixed(&mut executable)?;
            executable.push_char(DcChar::from_short(712));
            value.encode_dc_mixed(&mut executable)?;
            executable.push_char(DcChar::from_short(701));
            for immediate in [0u32, 2, 0] {
                immediate.encode_dc_mixed(&mut executable)?;
            }
        }
        executable.push_char(DcChar::from_short(712));
        0i32.encode_dc_mixed(&mut executable)?;
        executable.push_char(DcChar::from_short(261));
        let execute = |document: &DcMstring,
                       resolver: Option<&DatasetRuleResolver>|
         -> Result<Vec<u8>> {
            let mut navigator = DcDocumentNavigator::from_mstr(document);
            if let Some(resolver) = resolver {
                navigator.set_pinned_resolver(Some(Arc::new(resolver.clone())));
            }
            assert_eq!(
                navigator.read_next_token()?,
                Some(DcChar::from_short(641))
            );
            navigator
                .read_next_token()?
                .context("Missing execution pin")?;
            let selected = navigator.effective_resolver();
            ensure!(navigator.diagnostics().is_empty(), "Pin discovery failed");
            let mut tokens = Vec::new();
            while let Some(token) = navigator.read_next_token()? {
                tokens.push(token);
            }
            let value = DefaultDcExpressionEvaluator
                .eval_expression_for_requirement(
                    &tokens,
                    &ValueRequirement::NamedConstruct {
                        name: "boolean",
                        subtype: None,
                    },
                    selected.as_ref(),
                )?
                .context("Routine was not executed")?;
            let DcEvaluatedValue::Document(output) = value else {
                bail!("Routine did not return document bytes");
            };
            let body = create_test_mstring(&tokens);
            let mut session = DcWasmSession::from_dc_wasm_with_resolver(
                &body,
                &DcMstring::new(),
                navigator.document_most_recent_node_id(),
                selected.as_ref(),
            )?;
            let WasmStepOutcome::Complete(replayed) = session.step()? else {
                bail!(
                    "Pure Routine emitted a frame or capability request instead of completing"
                );
            };
            ensure!(
                replayed.as_bytes() == output.as_bytes(),
                "Routine replay changed observable completion bytes"
            );
            Ok(output.as_bytes().to_vec())
        };
        let executable1 = pin(&executable, revision1)?;
        let execution_before = execute(&executable1, Some(&initial_resolver))?;
        assert_eq!(execution_before, expected.as_bytes());
        assert_eq!(execute(&executable1, Some(&old))?, execution_before);
        assert_eq!(
            execute(&pin(&executable, revision2)?, Some(&new))?,
            execution_before
        );
        let bundled_head = default_syntax_resolver()
            .seed_graph()
            .and_then(SeedGraphIndex::system_block_most_recent_node_id)
            .context("Missing bundled System revision")?;
        let wasm_historical_revision = bundled_head
            .checked_sub(1)
            .context("No previous bundled System revision")?;
        assert_eq!(
            execute(&pin(&executable, wasm_historical_revision)?, None)?,
            execution_before
        );

        let restricted_named =
            named_with_routine(":260 262 [280:] 263 648 [^261]+ 261")?;
        let (restricted_nodes, _) = update_ledger_in_memory(
            updated.clone(),
            &definitions,
            &formats,
            &scripts,
            Some(&restricted_named),
        )?;
        let restricted_revision = restricted_nodes
            .last()
            .context("Empty restricted ledger")?
            .id;
        let restricted = DatasetRuleResolver::from_seed_graph(
            &SeedGraphIndex::from_nodes(restricted_nodes),
        )?;
        let tokens: Vec<DcChar> = executable.to_dc_string()?.chars().collect();
        assert!(
            DefaultDcExpressionEvaluator
                .eval_expression_for_requirement(
                    &tokens,
                    &ValueRequirement::NamedConstruct {
                        name: "boolean",
                        subtype: None
                    },
                    &restricted,
                )?
                .is_none(),
            "Execution must not fall back to a Rust header check when the graph rejects a Routine"
        );
        assert!(
            ctb_formats_dcstring::DcWasmSession::from_dc_wasm_with_resolver(
                &executable,
                &DcMstring::new(),
                None,
                &restricted,
            )
            .is_err(),
            "Direct Dc-WASM compilation must reject a Routine that does not match the active graph grammar"
        );
        let mut revised_executable = create_test_mstring(
            tokens.get(..5).context("Missing Routine type header")?,
        );
        revised_executable.push_char(DcChar::from_short(648));
        for &token in tokens.get(5..).context("Missing Routine body")? {
            revised_executable.push_char(token);
        }
        assert_eq!(
            execute(
                &pin(&revised_executable, restricted_revision)?,
                Some(&restricted),
            )?,
            execution_before
        );

        let prefix_restricted_named =
            named_with_routine(":u52 260 262 [280:] 263 [^261]+ 261")?;
        let (prefix_restricted_nodes, _) = update_ledger_in_memory(
            updated,
            &definitions,
            &formats,
            &scripts,
            Some(&prefix_restricted_named),
        )?;
        let prefix_restricted_revision = prefix_restricted_nodes
            .last()
            .context("Empty prefix-restricted ledger")?
            .id;
        let prefix_restricted = DatasetRuleResolver::from_seed_graph(
            &SeedGraphIndex::from_nodes(prefix_restricted_nodes),
        )?;
        assert!(
            ctb_formats_dcstring::DcWasmSession::from_dc_wasm_with_resolver(
                &executable,
                &DcMstring::new(),
                None,
                &prefix_restricted,
            )
            .is_err(),
            "Direct Dc-WASM compilation must reject an unprefixed Routine when the active graph grammar requires a prefix"
        );
        let mut prefix_revised_executable = DcMstring::new();
        prefix_revised_executable
            .push_char(DcChar::from_u128(u128::from(b'R')));
        for &token in &tokens {
            prefix_revised_executable.push_char(token);
        }
        assert_eq!(
            execute(
                &pin(&prefix_revised_executable, prefix_restricted_revision)?,
                Some(&prefix_restricted),
            )?,
            execution_before
        );
        assert!(
            execute(&pin(&prefix_revised_executable, revision1)?, Some(&old),)
                .is_err(),
            "Historical pinned revision must reject a Routine using a later revision's header prefix"
        );
        assert!(
            ctb_formats_dcstring::DcWasmSession::from_dc_wasm_with_resolver(
                &pin(&prefix_revised_executable, wasm_historical_revision)?,
                &DcMstring::new(),
                None,
                &prefix_restricted,
            )
            .is_err(),
            "Embedded Dc 641 historical pin must override caller resolver and reject a later revision's Routine header prefix"
        );
        Ok(())
    }

    /// Evaluated output remains inside a container with an explicit closer.
    #[crate::ctb_test]
    fn test_lang_say_external_closer_preserves_evaluated_output() -> Result<()>
    {
        let policy = DcProjectionPolicy::strict();

        // 286 (Begin italicized text)
        // 256 (void lang.say(String))
        // 258 260 262 264 263 57 86 93 93 96 30 18 72 96 99 93 85 19 261 259
        // 287 (End italicized text - outside lang.say)
        let token_ids: [u32; 23] = [
            286, 256, 258, 260, 262, 264, 263, 57, 86, 93, 93, 96, 30, 18, 72,
            96, 99, 93, 85, 19, 261, 259, 287,
        ];
        let chars: Vec<DcChar> =
            token_ids.iter().map(|&id| DcChar::from_short(id)).collect();
        let doc = create_test_mstring(&chars);

        let mut arena_nav = DcDocumentNavigator::from_mstr(&doc);
        let mut arena = DcSyntaxArena::new();
        arena_nav.parse_document_into_arena(&mut arena, &policy)?;

        let roots = arena.roots();
        ensure!(
            roots.len() == 1,
            "Expected 1 root node in arena, found {}",
            roots.len()
        );

        let root_id = *roots.first().context("Root node missing")?;
        let root_node = arena.get(root_id).context("Root node missing")?;
        match &root_node.kind {
            DcSyntaxKind::Container {
                opener,
                closer,
                unclosed,
                children,
                ..
            } => {
                ensure!(
                    *opener == DcChar::from_short(286),
                    "Opener must be 286, got {opener}"
                );
                ensure!(
                    *closer == DcChar::from_short(287),
                    "Closer must be 287, got {closer}"
                );
                ensure!(!unclosed, "Container must not be marked unclosed");
                let actual: Vec<u128> = children
                    .iter()
                    .filter_map(|child| {
                        arena.get(*child).and_then(|node| node.semantic_token())
                    })
                    .collect();
                let mut expected: Vec<u128> = chars
                    .iter()
                    .skip(7)
                    .take(13)
                    .map(|token| token.to_u128())
                    .collect();
                expected.push(DcChar::from('\n').to_u128());
                ensure!(
                    actual == expected,
                    "Evaluated container must preserve emitted text and its line feed"
                );
            }
            other => bail!("Root node must be Container, got {other:?}"),
        }

        Ok(())
    }

    /// Emitted document values participate in evaluated grammar matching.
    #[crate::ctb_test]
    fn test_eval_term_single_matches_lang_say_output() -> Result<()> {
        let _policy = DcProjectionPolicy::strict();
        let resolver = default_syntax_resolver();

        // 256 (void lang.say(String))
        // 258 260 262 264 263 57 86 93 93 96 30 18 72 96 99 93 85 19 261 259
        let token_ids: [u32; 21] = [
            256, 258, 260, 262, 264, 263, 57, 86, 93, 93, 96, 30, 18, 72, 96,
            99, 93, 85, 19, 261, 259,
        ];
        let chars: Vec<DcChar> =
            token_ids.iter().map(|&id| DcChar::from_short(id)).collect();
        let doc = create_test_mstring(&chars);

        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);

        // Term matching 'H' (Dc 57)
        let term_h = SyntaxTerm::CharRef(CharTarget::Dc(57));
        let matched = nav.eval_term_single(&term_h, &mut ctx)?;
        ensure!(matched, "Evaluated grammar must match the emitted text");

        Ok(())
    }

    /// Verifies list declared length checking using DcRole-based semantics.
    #[crate::ctb_test]
    fn test_declared_list_length_dcrole_validation() -> Result<()> {
        let policy = DcProjectionPolicy::strict();

        // Declared length 2 with 2 elements:
        let mut valid_doc = DcMstring::new();
        valid_doc.push_char(DC_BEGIN_LIST);
        2u64.encode_dc_mixed(&mut valid_doc)?;
        valid_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_ANY);
        valid_doc.push_char(ctb_formats_dcdata::dc::DC_BOOLEAN_TRUE);
        valid_doc.push_char(ctb_formats_dcdata::dc::DC_LIST_ELEMENT_SEPARATOR);
        valid_doc.push_char(ctb_formats_dcdata::dc::DC_BOOLEAN_FALSE);
        valid_doc.push_char(ctb_formats_dcdata::dc::DC_END_LIST);

        let mut nav = DcDocumentNavigator::from_mstr(&valid_doc);
        ensure!(
            nav.validate_document(&policy).is_ok(),
            "Declared length 2 with 2 elements must validate"
        );

        // Declared length 3 with 2 elements -> mismatch:
        let mut bad_doc = DcMstring::new();
        bad_doc.push_char(DC_BEGIN_LIST);
        3u64.encode_dc_mixed(&mut bad_doc)?;
        bad_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_ANY);
        bad_doc.push_char(ctb_formats_dcdata::dc::DC_BOOLEAN_TRUE);
        bad_doc.push_char(ctb_formats_dcdata::dc::DC_LIST_ELEMENT_SEPARATOR);
        bad_doc.push_char(ctb_formats_dcdata::dc::DC_BOOLEAN_FALSE);
        bad_doc.push_char(ctb_formats_dcdata::dc::DC_END_LIST);

        let mut bad_nav = DcDocumentNavigator::from_mstr(&bad_doc);
        ensure!(
            bad_nav.validate_document(&policy).is_err(),
            "Declared length 3 with 2 elements must fail strict validation"
        );
        Ok(())
    }

    /// Verifies number subtype constraint resolution through `SyntaxRuleResolver`
    /// with format shorthands and rule references.
    #[crate::ctb_test]
    fn test_number_satisfies_subtype_resolver_driven() -> Result<()> {
        let resolver = default_syntax_resolver();
        let mut doc_2 = DcMstring::new();
        2u64.encode_dc_mixed(&mut doc_2)?;

        // Test shorthand format subtypes
        let mut nav = DcDocumentNavigator::from_mstr(&doc_2);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        let term_f200 = SyntaxTerm::NamedConstruct {
            name: "number".to_string(),
            subtype: Some(
                ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
                    "number", "f200",
                )?,
            ),
            capture_var: None,
        };
        ensure!(
            nav.eval_term_single(&term_f200, &mut ctx)?,
            "2 must satisfy f200 (Natural0)"
        );

        let mut nav_u8 = DcDocumentNavigator::from_mstr(&doc_2);
        let mut ctx_u8 = SyntaxEvalContext::new(&**resolver, None);
        let term_u8 = SyntaxTerm::NamedConstruct {
            name: "number".to_string(),
            subtype: Some(
                ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
                    "number", "f203",
                )?,
            ),
            capture_var: None,
        };
        ensure!(
            nav_u8.eval_term_single(&term_u8, &mut ctx_u8)?,
            "2 must satisfy f203 (U8)"
        );

        // Test format rule resolution via resolver (e.g. DcIdentifier: :[number:Natural1 & <(2^128)])
        let mut nav_rule = DcDocumentNavigator::from_mstr(&doc_2);
        let mut ctx_rule = SyntaxEvalContext::new(&**resolver, None);
        let term_ident_rule = SyntaxTerm::NamedConstruct {
            name: "number".to_string(),
            subtype: Some(
                ctb_formats_dcdata::syntax::SubtypeConstraint::parse(
                    "number",
                    "DcIdentifier",
                )?,
            ),
            capture_var: None,
        };
        ensure!(
            nav_rule.eval_term_single(&term_ident_rule, &mut ctx_rule)?,
            "2 must satisfy DcIdentifier format rule"
        );
        Ok(())
    }

    /// Verifies that IP address decoders accept equivalent format tokens.
    #[crate::ctb_test]
    fn test_format_token_equivalence_in_mixed_serde() -> Result<()> {
        use std::net::{IpAddr, Ipv4Addr};
        let policy = DcProjectionPolicy::strict();

        let mut mst = DcMstring::new();
        let expected_ip = Ipv4Addr::LOCALHOST;
        expected_ip.encode_dc_mixed(&mut mst)?;

        let decoded: Ipv4Addr = mst.decode::<Ipv4Addr>(&policy)?;
        ensure!(decoded == expected_ip, "Decoded IPv4 must match 127.0.0.1");

        let decoded_ip: IpAddr = mst.decode::<IpAddr>(&policy)?;
        ensure!(
            decoded_ip == IpAddr::V4(expected_ip),
            "Decoded IpAddr must match 127.0.0.1"
        );
        Ok(())
    }

    struct CustomMockResolver {
        fallback: std::sync::Arc<DatasetRuleResolver>,
    }

    impl SyntaxRuleResolver for CustomMockResolver {
        fn is_equivalent_to(&self, a: u128, b: u128) -> bool {
            if (a == 999999 && b == 888888) || (a == 888888 && b == 999999) {
                return true;
            }
            self.fallback.is_equivalent_to(a, b)
        }

        fn canonical_token(&self, token: u128) -> u128 {
            if token == 999999 {
                return 888888;
            }
            self.fallback.canonical_token(token)
        }

        fn token_fills_role(&self, token: u128, role: DcRole) -> bool {
            self.fallback.token_fills_role(token, role)
        }

        fn resolve_rule(
            &self,
            target: &ctb_formats_dcdata::CharTarget,
        ) -> Option<&ctb_formats_dcdata::DcSyntaxRule> {
            self.fallback.resolve_rule(target)
        }

        fn resolve_named_type(
            &self,
            name: &str,
        ) -> Option<&ctb_formats_dcdata::DcSyntaxExpr> {
            self.fallback.resolve_named_type(name)
        }

        fn matches_script(&self, script: &str, codepoint: u128) -> bool {
            self.fallback.matches_script(script, codepoint)
        }
    }

    /// Verifies threading custom `SyntaxRuleResolver` and `DcExpressionEvaluator` into `DcProjectionContext`.
    #[crate::ctb_test]
    fn test_projection_context_custom_resolver_and_evaluator_threading()
    -> Result<()> {
        let policy = DcProjectionPolicy::strict();
        let arena = DcSyntaxArena::new();
        let fallback = default_syntax_resolver().clone();
        let custom_resolver = CustomMockResolver { fallback };
        let custom_evaluator = DefaultDcExpressionEvaluator;

        let mut ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);
        // Default resolver is default_syntax_resolver
        ensure!(!ctx.tokens_equivalent(
            DcChar::from_u128(999999),
            DcChar::from_u128(888888)
        ));
        ensure!(ctx.evaluator().is_none());

        // Thread custom resolver and evaluator
        ctx = ctx
            .with_syntax_resolver(&custom_resolver)
            .with_evaluator(&custom_evaluator);
        ensure!(ctx.tokens_equivalent(
            DcChar::from_u128(999999),
            DcChar::from_u128(888888)
        ));
        ensure!(
            ctx.canonical_token(DcChar::from_u128(999999)).to_u128() == 888888
        );
        ensure!(ctx.evaluator().is_some());

        // Test from_eval_context
        let mut eval_ctx = SyntaxEvalContext::new(&custom_resolver, None);
        eval_ctx.evaluator =
            Some(std::sync::Arc::new(DefaultDcExpressionEvaluator));
        let ctx2 = ctb_formats_dcstring::DcProjectionContext::from_eval_context(
            &arena, &eval_ctx, &policy,
        );
        ensure!(ctx2.tokens_equivalent(
            DcChar::from_u128(999999),
            DcChar::from_u128(888888)
        ));
        ensure!(ctx2.evaluator().is_some());
        Ok(())
    }

    /// Verifies equivalent and bound-reference resolution without inventing routine results.
    #[crate::ctb_test]
    fn test_unwrap_equivalent_and_expression_nodes() -> Result<()> {
        let policy = DcProjectionPolicy::strict();

        // 1. Partially equivalent representations container (398)
        let mut doc_398 = DcMstring::new();
        doc_398.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        doc_398.push_char(DC_BEGIN_LIST);
        doc_398.push_char(DC_TYPE_ANY);
        42u64.encode_dc_mixed(&mut doc_398)?;
        doc_398.push_char(DC_END_LIST);

        let mut nav = DcDocumentNavigator::from_mstr(&doc_398);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        let root = *arena.roots().first().context("Missing root for 398")?;
        let ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);
        let unwrapped = ctx.unwrap_equivalent_or_self(root)?;
        ensure!(
            arena.is_number_with_resolver(unwrapped, ctx.resolver()),
            "398 must unwrap to Number"
        );

        // 2. Bound value reference (540) to an assignment in the arena
        let mut doc_assign = DcMstring::new();
        doc_assign.push_char(DC_BEGIN_IDENTIFIER);
        doc_assign.push_str("my_var");
        doc_assign.push_char(DC_END_IDENTIFIER);
        doc_assign.push_char(ctb_formats_dcdata::dc::DC_ASSIGN);
        100u64.encode_dc_mixed(&mut doc_assign)?;
        doc_assign.push_char(ctb_formats_dcdata::dc::DC_REFERENCE_BOUND_VALUE);
        doc_assign.push_char(DC_BEGIN_IDENTIFIER);
        doc_assign.push_str("my_var");
        doc_assign.push_char(DC_END_IDENTIFIER);

        let mut nav = DcDocumentNavigator::from_mstr(&doc_assign);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        let ref_node_id =
            *arena.roots().get(1).context("Missing reference root")?;
        let mut ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);
        let unwrapped_ref = ctx.unwrap_equivalent_or_self(ref_node_id)?;
        ensure!(
            arena.is_number_with_resolver(unwrapped_ref, ctx.resolver()),
            "540 must resolve to assigned Number"
        );
        // Test transparent decoding through decode_dc_node:
        let decoded: u64 = ctb_formats_dcstring::DcMixedDecode::decode_dc_node(
            &mut ctx,
            ref_node_id,
        )?;
        ensure!(
            decoded == 100,
            "540 reference must transparently decode as 100"
        );

        // 3. Named object reference (276)
        let mut doc_named = DcMstring::new();
        doc_named.push_char(DC_BEGIN_IDENTIFIER);
        doc_named.push_str("obj_var");
        doc_named.push_char(DC_END_IDENTIFIER);
        doc_named.push_char(ctb_formats_dcdata::dc::DC_ASSIGN);
        "named_str".to_string().encode_dc_mixed(&mut doc_named)?;
        doc_named.push_char(ctb_formats_dcdata::dc::DC_REFERENCE_NAMED_OBJECT);
        doc_named.push_char(DC_BEGIN_IDENTIFIER);
        doc_named.push_str("obj_var");
        doc_named.push_char(DC_END_IDENTIFIER);

        let mut nav = DcDocumentNavigator::from_mstr(&doc_named);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        let ref_node_id = *arena
            .roots()
            .get(1)
            .context("Missing named reference root")?;
        let mut ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);
        let unwrapped_ref = ctx.unwrap_equivalent_or_self(ref_node_id)?;
        ensure!(
            arena.is_literal_with_resolver(unwrapped_ref, ctx.resolver()),
            "276 must resolve to assigned Literal"
        );
        let decoded_str: String =
            ctb_formats_dcstring::DcMixedDecode::decode_dc_node(
                &mut ctx,
                ref_node_id,
            )?;
        ensure!(
            decoded_str == "named_str",
            "276 reference must transparently decode as named_str"
        );

        // 4. Routine invocation (279)
        let mut doc_routine = DcMstring::new();
        doc_routine.push_char(ctb_formats_dcdata::dc::DC_ROUTINE_INVOCATION);
        doc_routine.push_char(DC_BEGIN_IDENTIFIER);
        doc_routine.push_str("lang.say");
        doc_routine.push_char(DC_END_IDENTIFIER);
        doc_routine.push_char(ctb_formats_dcdata::dc::DC_BEGIN_PARAMETER);
        "routine_payload"
            .to_string()
            .encode_dc_mixed(&mut doc_routine)?;
        doc_routine.push_char(ctb_formats_dcdata::dc::DC_END_PARAMETER);

        let mut nav = DcDocumentNavigator::from_mstr(&doc_routine);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        let routine_id =
            *arena.roots().first().context("Missing routine root")?;
        let ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);
        let unwrapped_routine = ctx.unwrap_equivalent_or_self(routine_id)?;
        ensure!(unwrapped_routine == routine_id);
        ensure!(ctx.resolve_expression_node(routine_id)?.is_none());
        Ok(())
    }

    /// Verifies that decoding equivalent representations selects a candidate that decodes cleanly
    /// for the target type even when preceding candidates in the set have different types.
    #[crate::ctb_test]
    fn test_equivalent_representations_clean_target_type_selection()
    -> Result<()> {
        use ctb_formats_dcstring::DcMixedDecode;
        let policy = DcProjectionPolicy::strict();

        // 1. 397 with [ "hello", 12345u64 ]
        // First candidate is String; second is Number.
        let mut equiv_str_num = DcMstring::new();
        equiv_str_num.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        equiv_str_num.push_char(DC_BEGIN_LIST);
        equiv_str_num.push_char(DC_TYPE_ANY);
        "hello".to_string().encode_dc_mixed(&mut equiv_str_num)?;
        equiv_str_num.push_char(DC_LIST_ELEMENT_SEPARATOR);
        12345u64.encode_dc_mixed(&mut equiv_str_num)?;
        equiv_str_num.push_char(DC_END_LIST);

        let mut nav = DcDocumentNavigator::from_mstr(&equiv_str_num);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        let root = *arena.roots().first().context("Missing root")?;
        let mut ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);

        // Target type u64 should cleanly select candidate 1 (12345)
        let num_val: u64 = u64::decode_dc_node(&mut ctx, root)?;
        ensure!(num_val == 12345, "u64 must select Number candidate (12345)");

        // Target type String should cleanly select candidate 0 ("hello")
        let str_val: String = String::decode_dc_node(&mut ctx, root)?;
        ensure!(
            str_val == "hello",
            "String must select Literal candidate (hello)"
        );

        // 2. 398 with [ 999u64, true ]
        // First candidate is Number; second is Boolean.
        let mut part_num_bool = DcMstring::new();
        part_num_bool.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        part_num_bool.push_char(DC_BEGIN_LIST);
        part_num_bool.push_char(DC_TYPE_ANY);
        999u64.encode_dc_mixed(&mut part_num_bool)?;
        part_num_bool.push_char(DC_LIST_ELEMENT_SEPARATOR);
        true.encode_dc_mixed(&mut part_num_bool)?;
        part_num_bool.push_char(DC_END_LIST);

        let mut nav = DcDocumentNavigator::from_mstr(&part_num_bool);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        let root = *arena.roots().first().context("Missing root")?;
        let mut ctx =
            ctb_formats_dcstring::DcProjectionContext::new(&arena, &policy);

        // Target type bool should cleanly select candidate 1 (true)
        let bool_val: bool = bool::decode_dc_node(&mut ctx, root)?;
        ensure!(bool_val, "bool must select BooleanTrue candidate");

        // Target type u64 should cleanly select candidate 0 (999)
        let num_val: u64 = u64::decode_dc_node(&mut ctx, root)?;
        ensure!(num_val == 999, "u64 must select Number candidate (999)");

        Ok(())
    }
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

mod gate2_bootstrap_kernel_conformance_fixtures {
    use super::*;
    use ctb_formats_dcdata::graph_ledger::LedgerNode;
    use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
    use ctb_formats_dcdata::syntax::ast::{
        DcSyntaxRule, Quantifier, SyntaxElement, SyntaxPattern, SyntaxTerm,
    };
    use ctb_formats_dcstring::{
        BinaryPayload, DCMM_HEADER_LEN, DcMstr, DcShorthand, DcString,
        DcWasmSession, WasmStepOutcome,
    };

    #[crate::ctb_test]
    fn test_gate2_conformance_physical_token_codecs_and_malformed_recovery()
    -> Result<()> {
        let strict = DcProjectionPolicy::strict();

        // 1. DcTF variable-length UTF-8-extended encoding/decoding across 1..=5 byte widths:
        let sample_tokens = vec![
            DcChar::from_char('A'),                // 1-byte ASCII
            DcChar::from_char('é'),                // 2-byte UTF-8
            DcChar::from_char('Ω'),                // 3-byte UTF-8
            DcChar::from_short(256),               // 4-byte short Dc
            DcChar::from_format(494),              // 4-byte format Dc
            DcChar::from_long(8_589_958_834_u128), // 5-byte long Dc
        ];
        let mut dc_str = DcString::new();
        for &tok in &sample_tokens {
            dc_str.push(tok);
        }
        let decoded_tokens: Vec<DcChar> = dc_str.chars().collect();
        ensure!(
            decoded_tokens == sample_tokens,
            "DcTF roundtrip token mismatch: {decoded_tokens:?} != {sample_tokens:?}"
        );
        // Invalid DcTF prefix byte (0xFF) and truncated multi-byte sequence (0xF8 without continuation) must fail:
        ensure!(
            ctb_formats_dcstring::DcStr::from_bytes(&[0xFF]).is_err(),
            "Invalid DcTF prefix byte 0xFF must be rejected"
        );
        ensure!(
            ctb_formats_dcstring::DcStr::from_bytes(&[0xF8, 0x80]).is_err(),
            "Truncated 5-byte DcTF sequence must be rejected"
        );

        // 2. .dcmm 32-byte header + inline UTF-8 prefix + 4-byte little-endian tail:
        let mut dcmm = DcMstring::new();
        dcmm.push_str("Hi");
        dcmm.push_char(DcChar::from_short(517));
        dcmm.push_char(DcChar::from_long(8_589_958_834_u128));
        ensure!(
            dcmm.as_bytes().len() > DCMM_HEADER_LEN,
            "Expected .dcmm payload beyond 32-byte header"
        );
        let roundtripped_dcmm: Vec<DcChar> =
            dcmm.to_dc_string()?.chars().collect();
        ensure!(
            roundtripped_dcmm
                == vec![
                    DcChar::from_char('H'),
                    DcChar::from_char('i'),
                    DcChar::from_short(517),
                    DcChar::from_long(8_589_958_834_u128),
                ],
            ".dcmm mixed prefix + tail roundtrip mismatch"
        );
        // Truncated header (< 32 bytes) and invalid DcTF byte in .dcmm payload must be rejected:
        ensure!(
            DcMstr::from_bytes(&dcmm.as_bytes()[..16]).is_err(),
            "Truncated .dcmm header must be rejected"
        );
        let mut invalid_dcmm = dcmm.as_bytes().to_vec();
        invalid_dcmm.push(0xFF);
        ensure!(
            DcMstr::from_bytes(&invalid_dcmm).is_err()
                || DcMstr::from_bytes(&invalid_dcmm)
                    .map_or(true, |m: &DcMstr| m.to_dc_string().is_err()),
            "Invalid DcTF byte in .dcmm payload must be rejected"
        );

        // 3. Binary encapsulation (`Dc 203`..`Dc 204`) round-tripping and malformed recovery:
        for payload in [
            Vec::new(),
            vec![0x41],
            vec![0x41, 0x42],
            vec![0x00, 0xFF, 0x7F],
            vec![1, 2, 3, 4, 5, 6, 7],
        ] {
            let mut bin_doc = DcMstring::new();
            bin_doc.push_binary(&payload);
            let decoded: BinaryPayload = bin_doc.decode(&strict)?;
            ensure!(
                decoded.0 == payload,
                "Binary encapsulation roundtrip mismatch for len {}",
                payload.len()
            );
        }

        // Malformed binary spans:
        // (a) Unclosed `Dc 203`:
        let unclosed_bin = create_test_mstring(&[
            DcChar::from_short(203),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(127),
        ]);
        ensure!(
            unclosed_bin.decode::<BinaryPayload>(&strict).is_err(),
            "Unclosed Dc 203 binary span must fail strict decode"
        );
        // (b) Invalid Base64 digit inside `Dc 203`..`Dc 204`:
        let invalid_digit_bin = create_test_mstring(&[
            DcChar::from_short(203),
            DcChar::from_short(517),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(204),
        ]);
        ensure!(
            invalid_digit_bin.decode::<BinaryPayload>(&strict).is_err(),
            "Non-Base64 digit inside Dc 203..Dc 204 must fail decode"
        );
        // (c) Bad quantum length (`len % 4 == 1`):
        let bad_quantum_bin = create_test_mstring(&[
            DcChar::from_short(203),
            DcChar::from_short(127),
            DcChar::from_short(204),
        ]);
        ensure!(
            bad_quantum_bin.decode::<BinaryPayload>(&strict).is_err(),
            "Base64 span with len % 4 == 1 must fail decode"
        );
        // (d) Misplaced `Dc 80` (`"="`) padding before final quantum:
        let misplaced_pad_bin = create_test_mstring(&[
            DcChar::from_short(203),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(80),
            DcChar::from_short(80),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(127),
            DcChar::from_short(204),
        ]);
        ensure!(
            misplaced_pad_bin.decode::<BinaryPayload>(&strict).is_err(),
            "Padding Dc 80 before final Base64 quantum must fail decode"
        );
        // (e) Non-zero trailing padding bits in `XX==` (second digit has low 4 bits != 0):
        let noncanonical_pad_bin = create_test_mstring(&[
            DcChar::from_short(203),
            DcChar::from_short(127),     // 0
            DcChar::from_short(127 + 1), // 1 (low 4 bits non-zero for 1-byte quantum)
            DcChar::from_short(80),      // '='
            DcChar::from_short(80),      // '='
            DcChar::from_short(204),
        ]);
        ensure!(
            noncanonical_pad_bin
                .decode::<BinaryPayload>(&strict)
                .is_err(),
            "Non-zero trailing padding bits in Base64 quantum must fail decode"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_conformance_active_graph_statement_and_equivalence_resolution()
    -> Result<()> {
        // Construct a synthetic ledger exercising:
        // - `Dc 584` + `Dc 610` property statements (with `Dc 594` syntax rule)
        // - `Dc 638` + `Dc 639` distributed statements
        // - Transitive `Dc 591 "Supersedes"` chain (`N1 <- N2 <- N3`)
        // - `Dc 592 "Retracts"` (`R1`) and retracted retraction (`R2` retracting `R1`)
        // - `Dc 397 "Equivalent representations"` canonicalization
        let base: u128 = 8_589_934_592;
        // `.Semantic:Pattern` token sequences (`Dc 599` self reference `~`, followed by `517` / `518`)
        let pat_v1 = vec![DcShorthand::Short(599), DcShorthand::Short(517)];
        let pat_v2 = vec![DcShorthand::Short(599), DcShorthand::Short(518)];
        let pat_v3 = vec![
            DcShorthand::Short(599),
            DcShorthand::Short(517),
            DcShorthand::Short(518),
        ];

        let nodes = vec![
            // base + 0: pattern v1 (`: ~ 517`)
            LedgerNode {
                id: base,
                tokens: pat_v1,
                comment: String::new(),
                created_ns: None,
            },
            // base + 1: 584 9900 594 (9900 has syntax rule)
            LedgerNode {
                id: base + 1,
                tokens: vec![
                    DcShorthand::Short(584),
                    DcShorthand::Short(9900),
                    DcShorthand::Short(594),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 2: 610 (base+1) (base+0)
            LedgerNode {
                id: base + 2,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 3: pattern v2 (`: ~ 518`)
            LedgerNode {
                id: base + 3,
                tokens: pat_v2,
                comment: String::new(),
                created_ns: None,
            },
            // base + 4: 610 (base+1) (base+3)
            LedgerNode {
                id: base + 4,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base + 3),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 5: 591 (base+4) (base+2) (N2 supersedes N1)
            LedgerNode {
                id: base + 5,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(base + 4),
                    DcShorthand::Long(base + 2),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 6: pattern v3 (`: ~ 517 518`)
            LedgerNode {
                id: base + 6,
                tokens: pat_v3,
                comment: String::new(),
                created_ns: None,
            },
            // base + 7: 610 (base+1) (base+6)
            LedgerNode {
                id: base + 7,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base + 6),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 8: 591 (base+7) (base+4) (N3 supersedes N2 -> transitive chain N1 <- N2 <- N3)
            LedgerNode {
                id: base + 8,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(base + 7),
                    DcShorthand::Long(base + 4),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 9: `Dc 397 "Equivalent representations"`:
            // 397 310 640 9900 312 9901 311 (9901 is equivalent to 9900)
            LedgerNode {
                id: base + 9,
                tokens: vec![
                    DcShorthand::Short(397),
                    DcShorthand::Short(310),
                    DcShorthand::Short(640),
                    DcShorthand::Short(9900),
                    DcShorthand::Short(312),
                    DcShorthand::Short(9901),
                    DcShorthand::Short(311),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 10: Retract N3 (`592 615 (base+7)`)
            LedgerNode {
                id: base + 10,
                tokens: vec![
                    DcShorthand::Short(592),
                    DcShorthand::Short(615),
                    DcShorthand::Long(base + 7),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // base + 11: Retract the retraction (`592 615 (base+10)`), restoring N3!
            LedgerNode {
                id: base + 11,
                tokens: vec![
                    DcShorthand::Short(592),
                    DcShorthand::Short(615),
                    DcShorthand::Long(base + 10),
                ],
                comment: String::new(),
                created_ns: None,
            },
        ];

        // Snapshot at base + 2: N1 (`: ~ 517`) is active
        let g1 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes.clone(), base + 2);
        ensure!(
            g1.decode_syntax_rule_for_subject(DcShorthand::Short(9900))?
                .map(|r| r.pattern.format_dsl())
                .as_deref()
                == Some("~ 517"),
            "Expected N1 rule at snapshot base+2"
        );

        // Snapshot at base + 5: N2 (`: ~ 518`) supersedes N1
        let g2 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes.clone(), base + 5);
        ensure!(
            g2.decode_syntax_rule_for_subject(DcShorthand::Short(9900))?
                .map(|r| r.pattern.format_dsl())
                .as_deref()
                == Some("~ 518"),
            "Expected N2 rule at snapshot base+5"
        );

        // Snapshot at base + 9: N3 (`: ~ 517 518`) transitively supersedes N2 & N1, and 9901 <-> 9900
        let g3 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes.clone(), base + 9);
        ensure!(
            g3.decode_syntax_rule_for_subject(DcShorthand::Short(9900))?
                .map(|r| r.pattern.format_dsl())
                .as_deref()
                == Some("~ 517 518"),
            "Expected N3 rule at snapshot base+9"
        );
        ensure!(
            g3.get_active_node(base + 9).is_some(),
            "Expected Dc 397 equivalence statement node at snapshot base+9"
        );

        // Snapshot at base + 10: N3 is retracted by base+10
        let g4 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes.clone(), base + 10);
        ensure!(
            g4.decode_syntax_rule_for_subject(DcShorthand::Short(9900))?
                .is_none(),
            "Expected rule to be retracted at snapshot base+10"
        );

        // Snapshot at base + 11: Retraction base+10 is itself retracted by base+11, restoring N3!
        let g5 = SeedGraphIndex::from_nodes_at_most_recent(nodes, base + 11);
        ensure!(
            g5.decode_syntax_rule_for_subject(DcShorthand::Short(9900))?
                .map(|r| r.pattern.format_dsl())
                .as_deref()
                == Some("~ 517 518"),
            "Expected N3 rule to be restored when its retraction is retracted at snapshot base+11"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_conformance_semantic_pattern_operators_and_malformed_patterns()
    -> Result<()> {
        let resolver = default_syntax_resolver();

        // 1. Ordered choice (`Dc 602 "Pattern alternation"`), capture scope (`Dc 606 "Pattern capture"`),
        //    and rollback when a later element in the first branch fails:
        //    Pattern: `:(517 [number $x] 517) | (517 [number $y] 518)`
        //    Input: `517 <42> 518`
        //    Branch 1 matches `517` and captures `$x = 42`, then fails on `518 != 517`.
        //    Backtracking must restore the token cursor AND roll back `$x`, then match Branch 2 with `$y = 42`.
        let choice_rule = ctb_formats_dcdata::parse_dc_syntax(
            ":(517 [number $x] 517) | (517 [number $y] 518)",
        )?;

        let mut choice_doc = DcMstring::new();
        choice_doc.push_char(DC_BOOLEAN_TRUE);
        42u64.encode_dc_mixed(&mut choice_doc)?;
        choice_doc.push_char(DC_BOOLEAN_FALSE);

        let mut nav = DcDocumentNavigator::from_mstr(&choice_doc);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        let matched = nav.eval_pattern(&choice_rule.pattern, &mut ctx)?;
        ensure!(
            matched,
            "Second alternation branch must match after first fails"
        );
        ensure!(
            !ctx.captured_numbers.contains_key("x"),
            "Failed first branch capture $x must be rolled back on backtrack"
        );
        ensure!(
            ctx.captured_numbers.contains_key("y"),
            "Succeeded second branch capture $y must be retained"
        );

        // 2. Range arity (`Dc 643 "Range"` with 3 operands: domain, lower, upper; `Dc 644` exclusive;
        //    `Dc 316` unbounded; and `Dc 603 "Pattern repetition"`):
        let range_rule = ctb_formats_dcdata::parse_dc_syntax(
            ":[number:f200 & >=10 & <20]{2,3}",
        )?;
        let mut valid_range_doc = DcMstring::new();
        10u64.encode_dc_mixed(&mut valid_range_doc)?;
        19u64.encode_dc_mixed(&mut valid_range_doc)?;
        let mut range_nav = DcDocumentNavigator::from_mstr(&valid_range_doc);
        let mut range_ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            range_nav.eval_pattern(&range_rule.pattern, &mut range_ctx)?,
            "10 and 19 must match [number:f200 & >=10 & <20]{{2,3}}"
        );

        let mut out_of_bounds_doc = DcMstring::new();
        10u64.encode_dc_mixed(&mut out_of_bounds_doc)?;
        20u64.encode_dc_mixed(&mut out_of_bounds_doc)?; // 20 violates exclusive upper bound `<20`
        let mut bad_range_nav =
            DcDocumentNavigator::from_mstr(&out_of_bounds_doc);
        let mut bad_range_ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            !bad_range_nav
                .eval_pattern(&range_rule.pattern, &mut bad_range_ctx)?,
            "20 must be rejected by exclusive upper bound <20"
        );

        // 3. Recursive rule/construct reference (`Dc 605 "Subpattern match"`):
        //    (a) 0-token left-recursive cycle (`9950 -> 9950` at the same cursor offset) terminates
        //        deterministically via `call_stack` cycle detection;
        //    (b) Consuming recursion (`9951 -> 517 [9951:]` advancing the cursor on each step)
        //        terminates deterministically at `MAX_SYNTAX_EXPANSION_DEPTH` (32) with an
        //        expansion-depth diagnostic.
        let mut cycle_registry = SyntaxRuntimeResolver::default();
        let cycle_target = CharTarget::Dc(9950);
        let cycle_rule = DcSyntaxRule {
            pattern: SyntaxPattern::Sequence(vec![SyntaxElement {
                term: SyntaxTerm::RuleRef {
                    target: cycle_target.clone(),
                },
                quantifier: Quantifier::ExactOne,
            }]),
            action: None,
            raw: ":[9950:]".to_owned(),
        };
        cycle_registry.register_rule(cycle_target.clone(), cycle_rule);

        let depth_target = CharTarget::Dc(9951);
        let depth_rule = ctb_formats_dcdata::parse_dc_syntax(":517 [9951:]")?;
        cycle_registry.register_rule(depth_target.clone(), depth_rule);

        let mut cycle_doc = DcMstring::new();
        for _ in 0..35 {
            cycle_doc.push_char(DC_BOOLEAN_TRUE);
        }
        let mut cycle_nav = DcDocumentNavigator::from_mstr(&cycle_doc);
        let mut cycle_ctx = SyntaxEvalContext::new(&cycle_registry, None);
        ensure!(
            !cycle_nav.eval_term_single(
                &SyntaxTerm::RuleRef {
                    target: cycle_target
                },
                &mut cycle_ctx
            )?,
            "0-token left-recursive RuleRef cycle must terminate cleanly"
        );
        ensure!(
            !cycle_nav.eval_term_single(
                &SyntaxTerm::RuleRef {
                    target: depth_target
                },
                &mut cycle_ctx
            )?,
            "Consuming recursive RuleRef must terminate cleanly at MAX_SYNTAX_EXPANSION_DEPTH"
        );
        ensure!(
            cycle_ctx
                .diagnostics
                .iter()
                .any(|d| d.message.contains("expansion depth")),
            "Expected expansion depth diagnostic on recursive RuleRef exceeding MAX_SYNTAX_EXPANSION_DEPTH"
        );

        // 4. Malformed `.Semantic:Pattern` token sequences fail cleanly without panicking:
        let empty_graph = SeedGraphIndex::from_nodes(Vec::new());
        // (a) Unbalanced `Dc 298` (`Begin expression group`) without `Dc 299`:
        let unbalanced_group =
            vec![DcShorthand::Short(298), DcShorthand::Short(517)];
        ensure!(
            empty_graph
                .decode_syntax_rule_tokens(&unbalanced_group)
                .is_err(),
            "Unbalanced Dc 298 without Dc 299 must fail decode"
        );
        // (b) Truncated `Dc 643 "Range"` with fewer than 3 operands:
        let truncated_range_no_domain =
            vec![DcShorthand::Short(643), DcShorthand::Short(517)];
        ensure!(
            empty_graph
                .decode_syntax_rule_tokens(&truncated_range_no_domain)
                .is_err(),
            "Truncated Dc 643 Range missing Dc 640 domain must fail decode"
        );
        let truncated_range_no_end = vec![
            DcShorthand::Short(643),
            DcShorthand::Short(640),
            DcShorthand::Short(517),
        ];
        ensure!(
            empty_graph
                .decode_syntax_rule_tokens(&truncated_range_no_end)
                .is_err(),
            "Truncated Dc 643 Range with < 3 operands must fail decode"
        );
        // (c) Truncated `Dc 606 "Pattern capture"` missing capture identifier:
        let truncated_capture =
            vec![DcShorthand::Short(606), DcShorthand::Short(517)];
        ensure!(
            empty_graph
                .decode_syntax_rule_tokens(&truncated_capture)
                .is_err(),
            "Truncated Dc 606 Pattern capture missing variable must fail decode"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_conformance_dc_wasm_lowering_and_mailbox_abi() -> Result<()> {
        // Verify that a Routine reading the 32-byte mailbox at `0x0000..0x0020` can inspect:
        // - `0..4`: `input_ptr`
        // - `4..8`: `input_len`
        // - `16..32`: `u128` little-endian `Dc 641` most recent node ID (`low64` at `16..24`, `high64` at `24..32`)
        // and emit `YieldFrame` (`1`), `RequestCapability` (`2`), and `Complete` (`0`).
        let i32_dc =
            DcChar::from_u128(FormatId::I32.dc_id().context("Missing i32 Dc")?);
        let pin_id: u128 = 8_589_958_834;
        let expected_low_i32 = i32::from_le_bytes(
            u32::try_from(pin_id & 0xFFFF_FFFF)?.to_le_bytes(),
        );

        let mut expected_true = DcMstring::new();
        expected_true.push_char(DC_BOOLEAN_TRUE);
        let encoded_true_i32 = i32::from_le_bytes(
            expected_true
                .as_bytes()
                .get(DCMM_HEADER_LEN..)
                .context("Missing encoded DC_BOOLEAN_TRUE token")?
                .try_into()?,
        );

        // Build a Dc-WASM Routine that reads the low 32 bits of the Dc 641 pin at mem[16],
        // checks `mem[16] == expected_low_i32`, and when equal writes `DC_BOOLEAN_TRUE` at mem[128],
        // sets output_ptr (mem[8]) = 128, output_len (mem[12]) = 4, and returns 0 (Complete).
        let mut doc = create_test_mstring(&[
            DcChar::from_short(260),
            DC_BEGIN_TYPE_DEF,
            DcChar::from_short(280),
            i32_dc,
            DC_END_TYPE_DEF,
        ]);
        // if (mem[16] == expected_low_i32) { mem[128] = encoded_true_i32; }
        doc.push_char(DcChar::from_short(712));
        16i32.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_short(687)); // i32.load
        for imm in [0u32, 2, 0] {
            imm.encode_dc_mixed(&mut doc)?;
        }
        doc.push_char(DcChar::from_short(712));
        expected_low_i32.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_short(717)); // i32.eq
        doc.push_char(DcChar::from_short(651)); // if (empty blocktype)
        doc.push_char(DcChar::from_short(316));
        doc.push_char(DcChar::from_short(712));
        128i32.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_short(712));
        encoded_true_i32.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_short(701)); // i32.store
        for imm in [0u32, 2, 0] {
            imm.encode_dc_mixed(&mut doc)?;
        }
        doc.push_char(DcChar::from_short(658)); // end if
        // mem[8] = 128 (output_ptr), mem[12] = 4 (output_len)
        for (addr, val) in [(8i32, 128i32), (12, 4)] {
            doc.push_char(DcChar::from_short(712));
            addr.encode_dc_mixed(&mut doc)?;
            doc.push_char(DcChar::from_short(712));
            val.encode_dc_mixed(&mut doc)?;
            doc.push_char(DcChar::from_short(701));
            for imm in [0u32, 2, 0] {
                imm.encode_dc_mixed(&mut doc)?;
            }
        }
        // return 0 (Complete)
        doc.push_char(DcChar::from_short(712));
        0i32.encode_dc_mixed(&mut doc)?;
        doc.push_char(DcChar::from_short(261));

        let mut session =
            DcWasmSession::from_dc_wasm(&doc, &DcMstring::new(), Some(pin_id))?;
        let WasmStepOutcome::Complete(out) = session.step()? else {
            bail!("Expected Complete from mailbox pin inspection routine");
        };
        ensure!(
            out.as_bytes() == expected_true.as_bytes(),
            "Mailbox 16..20 verification routine must emit DC_BOOLEAN_TRUE when Dc 641 pin matches"
        );

        Ok(())
    }
}

mod gate3_historical_snapshot_and_trace_replay_regression {
    use super::*;
    use ctb_formats_dcdata::dc::{
        DC_ASSIGN, DC_BEGIN_IDENTIFIER, DC_BEGIN_LITERAL, DC_BEGIN_NUMBER,
        DC_END_IDENTIFIER, DC_END_LITERAL, DC_END_NUMBER,
        DC_ENTER_IDENTIFIER_SCOPE, DC_EXIT_IDENTIFIER_SCOPE,
        DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS, DC_REFERENCE_BOUND_VALUE,
        DC_REFERENCE_NAMED_OBJECT, DC_TYPE_STRING,
    };
    use ctb_formats_dcstring::{
        BinaryPayload, DcMixedDecode, DcMixedEncode, DcSyntaxArena,
        DcSyntaxKind,
    };
    use std::sync::Arc;

    /// Exercises internal semantic constructs through observable trace/projection outputs
    /// across both pinned historical snapshot (`l8589958834`) and `HEAD`:
    /// - Framing boundaries for `Dc 590 "Is a closing delimiter of syntactic block for"`,
    ///   `Dc 255 "Ignore following Dc"`, and `Dc 203`..`Dc 204` binary encapsulation
    /// - Decoded values for `Dc 6`..`Dc 7` numbers, `Dc 260`..`Dc 261` literals, and
    ///   `Dc 270`..`Dc 271` identifiers
    /// - Lexical bindings for `Dc 541`..`Dc 542` scopes, `Dc 269` assignment operator,
    ///   `Dc 268` `lang.assign`, `Dc 540` bound value reference, `Dc 276` named object
    ///   reference, and `Dc 638`..`Dc 639` (`For each` / `This element`)
    /// - Output from `Dc 256` `lang.say`, spliced WASM streams, and `Dc 397` / `Dc 561`
    ///   (`Dc 398`) equivalent representations
    /// - Forgiving-recovery diagnostics vs strict rejection.
    #[crate::ctb_test]
    fn test_gate3_internal_semantic_constructs_observable_trace_replay()
    -> Result<()> {
        let historical_pin: u128 = 8_589_958_834;
        let head_pin: u128 =
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?
                .system_block_most_recent_node_id()
                .context("Missing HEAD System revision")?;

        let run_for_pin = |pin: u128| -> Result<(
            String,
            i64,
            Vec<u8>,
            u64,
            u64,
            u64,
            String,
            u64,
            Vec<String>,
        )> {
            let resolver = DatasetRuleResolver::load_at_most_recent(pin)?;
            let strict = DcProjectionPolicy::strict();

            // 1. Framing boundaries (`Dc 590`, `Dc 255`, `Dc 203`..`Dc 204`) +
            //    decoded values (`Dc 6`..`Dc 7`, `Dc 260`..`Dc 261`, `Dc 270`..`Dc 271`):
            //    Literal containing an escaped literal closer (`255 261`),
            //    a negative number (`6 .. 7`), and a binary payload (`203 .. 204`) inside a list (`310 .. 311`):
            let mut lit_with_escape = DcMstring::new();
            lit_with_escape.push_char(DC_BEGIN_LITERAL);
            lit_with_escape.push_char(DC_BEGIN_TYPE_DEF);
            lit_with_escape.push_char(DC_TYPE_STRING);
            lit_with_escape.push_char(DC_END_TYPE_DEF);
            lit_with_escape.push_char(DcChar::from_char('X'));
            lit_with_escape.push_char(DcChar::from_short(255));
            lit_with_escape.push_char(DC_END_LITERAL);
            lit_with_escape.push_char(DcChar::from_char('Y'));
            lit_with_escape.push_char(DC_END_LITERAL);
            let decoded_escaped_mstr: DcMstring =
                lit_with_escape.decode_with_resolver(&resolver, &strict)?;
            let decoded_escaped_chars: Vec<DcChar> =
                decoded_escaped_mstr.to_dc_string()?.chars().collect();
            ensure!(
                decoded_escaped_chars
                    == vec![
                        DcChar::from_char('X'),
                        DC_END_LITERAL,
                        DcChar::from_char('Y'),
                    ],
                "Escaped Dc 261 inside literal must decode to raw token"
            );

            let mut num_doc = DcMstring::new();
            (-9876i64).encode_dc_mixed(&mut num_doc)?;
            ensure!(
                num_doc.to_dc_string()?.chars().next() == Some(DC_BEGIN_NUMBER)
                    && num_doc.to_dc_string()?.chars().last()
                        == Some(DC_END_NUMBER),
                "Encoded i64 must be framed by Dc 6..Dc 7"
            );
            let decoded_num: i64 =
                num_doc.decode_with_resolver(&resolver, &strict)?;

            let mut bin_doc = DcMstring::new();
            bin_doc.push_binary(&[0xDE, 0xAD, 0xBE, 0xEF]);
            let decoded_bin: BinaryPayload =
                bin_doc.decode_with_resolver(&resolver, &strict)?;

            // 2. Lexical bindings (`Dc 541`..`Dc 542`, `Dc 269`, `Dc 268`, `Dc 540`, `Dc 276`):
            //    - Root 0: `v = 10` (`270 "v" 271 269 <10>`)
            //    - Root 1: `540 270 "v" 271` (reads outer `v == 10`)
            //    - Root 2: `541` (`Enter identifier scope`)
            //        - Child 0: `268 258 270 "v" 271 <99> 259` (`lang.assign("v", 99)`)
            //        - Child 1: `540 270 "v" 271` (reads inner shadowed `v == 99`)
            //      `542` (`Exit identifier scope`)
            //    - Root 3: `540 270 "v" 271` (reads restored outer `v == 10`)
            //    - Root 4: `276 270 "v" 271` (`Reference named object` -> `10`)
            let mut scope_doc = DcMstring::new();
            // Root 0: v = 10
            scope_doc.push_char(DC_BEGIN_IDENTIFIER);
            scope_doc.push_str("v");
            scope_doc.push_char(DC_END_IDENTIFIER);
            scope_doc.push_char(DC_ASSIGN);
            10u64.encode_dc_mixed(&mut scope_doc)?;
            // Root 1: 540 v
            scope_doc.push_char(DC_REFERENCE_BOUND_VALUE);
            scope_doc.push_char(DC_BEGIN_IDENTIFIER);
            scope_doc.push_str("v");
            scope_doc.push_char(DC_END_IDENTIFIER);
            // Root 2: 541 { 268(v, 99); 540 v } 542
            scope_doc.push_char(DC_ENTER_IDENTIFIER_SCOPE);
            scope_doc.push_char(DcChar::from_short(268));
            scope_doc.push_char(DcChar::from_short(258));
            scope_doc.push_char(DC_BEGIN_IDENTIFIER);
            scope_doc.push_str("v");
            scope_doc.push_char(DC_END_IDENTIFIER);
            scope_doc.push_char(DcChar::from_short(259));
            scope_doc.push_char(DcChar::from_short(258));
            99u64.encode_dc_mixed(&mut scope_doc)?;
            scope_doc.push_char(DcChar::from_short(259));
            scope_doc.push_char(DC_REFERENCE_BOUND_VALUE);
            scope_doc.push_char(DC_BEGIN_IDENTIFIER);
            scope_doc.push_str("v");
            scope_doc.push_char(DC_END_IDENTIFIER);
            scope_doc.push_char(DC_EXIT_IDENTIFIER_SCOPE);
            // Root 3: 540 v (after exiting scope 541..542)
            scope_doc.push_char(DC_REFERENCE_BOUND_VALUE);
            scope_doc.push_char(DC_BEGIN_IDENTIFIER);
            scope_doc.push_str("v");
            scope_doc.push_char(DC_END_IDENTIFIER);
            // Root 4: 276 v
            scope_doc.push_char(DC_REFERENCE_NAMED_OBJECT);
            scope_doc.push_char(DC_BEGIN_IDENTIFIER);
            scope_doc.push_str("v");
            scope_doc.push_char(DC_END_IDENTIFIER);

            let mut scope_nav = DcDocumentNavigator::from_mstr(&scope_doc);
            let mut scope_arena = DcSyntaxArena::new();
            scope_nav.parse_document_into_arena_with_resolver(
                &mut scope_arena,
                &strict,
                &resolver,
            )?;
            let mut proj_ctx = ctb_formats_dcstring::DcProjectionContext::new(
                &scope_arena,
                &strict,
            )
            .with_syntax_resolver(&resolver);

            let outer_before_id = *scope_arena
                .roots()
                .get(1)
                .context("Missing outer_before root")?;
            let outer_before: u64 =
                u64::decode_dc_node(&mut proj_ctx, outer_before_id)?;

            let scope_block_id = *scope_arena
                .roots()
                .get(2)
                .context("Missing scope block root")?;
            let DcSyntaxKind::Container { children, .. } = &scope_arena
                .get(scope_block_id)
                .context("Missing scope node")?
                .kind
            else {
                bail!("Expected Container for 541..542 scope block");
            };
            let inner_ref_id =
                *children.get(1).context("Missing inner 540 child")?;
            let inner_shadowed: u64 =
                u64::decode_dc_node(&mut proj_ctx, inner_ref_id)?;

            let outer_after_id = *scope_arena
                .roots()
                .get(3)
                .context("Missing outer_after root")?;
            let outer_after: u64 =
                u64::decode_dc_node(&mut proj_ctx, outer_after_id)?;

            let named_ref_id = *scope_arena
                .roots()
                .get(4)
                .context("Missing named_ref root")?;
            let named_val: u64 =
                u64::decode_dc_node(&mut proj_ctx, named_ref_id)?;
            ensure!(
                outer_before == 10
                    && inner_shadowed == 99
                    && outer_after == 10
                    && named_val == 10,
                "Scope shadowing/restoration mismatch: before={outer_before}, inner={inner_shadowed}, after={outer_after}, named={named_val}"
            );

            // 3. `Dc 256 "void lang.say([string] text)"` + `Dc 397` / `Dc 398` equivalent representations:
            let mut say_and_equiv = DcMstring::new();
            say_and_equiv.push_char(DcChar::from_short(641));
            say_and_equiv.push_char(DcChar::from_long(pin));
            say_and_equiv.push_char(DcChar::from_short(256));
            say_and_equiv.push_char(DcChar::from_short(258));
            "ok".encode_dc_mixed(&mut say_and_equiv)?;
            say_and_equiv.push_char(DcChar::from_short(259));
            let mut say_nav = DcDocumentNavigator::from_mstr(&say_and_equiv);
            let mut emitted = String::new();
            let _ = say_nav.read_next_token()?; // 641
            let _ = say_nav.read_next_token()?; // pin
            while let Some(tok) = say_nav.read_next_token()? {
                if let Some(ch) = tok.as_char() {
                    emitted.push(ch);
                }
            }

            let mut equiv_doc = DcMstring::new();
            equiv_doc.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
            equiv_doc.push_char(DC_BEGIN_LIST);
            equiv_doc.push_char(DC_TYPE_ANY);
            "fallback_str".encode_dc_mixed(&mut equiv_doc)?;
            equiv_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
            777u64.encode_dc_mixed(&mut equiv_doc)?;
            equiv_doc.push_char(DC_END_LIST);
            let equiv_u64: u64 =
                equiv_doc.decode_with_resolver(&resolver, &strict)?;

            // 4. Forgiving recovery diagnostics vs strict rejection on unclosed container:
            let mut unclosed_list = DcMstring::new();
            unclosed_list.push_char(DC_BEGIN_LIST);
            unclosed_list.push_char(DC_TYPE_ANY);
            5u64.encode_dc_mixed(&mut unclosed_list)?;
            let mut strict_nav = DcDocumentNavigator::from_mstr(&unclosed_list);
            strict_nav.set_pinned_resolver(Some(Arc::new(resolver.clone())));
            ensure!(
                strict_nav.validate_document(&strict).is_err(),
                "Unclosed list must fail strict validation"
            );
            let forgiving = DcProjectionPolicy::forgiving();
            let mut forg_nav = DcDocumentNavigator::from_mstr(&unclosed_list);
            forg_nav.set_pinned_resolver(Some(Arc::new(resolver)));
            let mut forg_arena = DcSyntaxArena::new();
            forg_nav.parse_document_into_arena(&mut forg_arena, &forgiving)?;
            let diag_msgs: Vec<String> = forg_arena
                .diagnostics()
                .iter()
                .map(|d| d.message.clone())
                .collect();
            ensure!(
                !diag_msgs.is_empty(),
                "Forgiving parse of unclosed list must record recovery diagnostic"
            );

            Ok((
                format!("{decoded_escaped_chars:?}"),
                decoded_num,
                decoded_bin.0,
                outer_before,
                inner_shadowed,
                outer_after,
                emitted,
                equiv_u64,
                diag_msgs,
            ))
        };

        let trace_hist = run_for_pin(historical_pin)?;
        let trace_head = run_for_pin(head_pin)?;
        ensure!(
            trace_hist == trace_head,
            "Observable semantic construct trace diverged between historical pin and HEAD: {trace_hist:?} != {trace_head:?}"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_ctbnbdl_checksummed_sections_with_creation_timestamp_and_dcmm1_roundtrip()
    -> Result<()> {
        use ctb_formats_dcdata::dc::{
            DC_IS_CLOSING_DELIMITER_FOR, DC_IS_DEPRECATED,
            DC_QUOTE_FOLLOWING_DC_AS_ATOM,
        };
        use ctb_formats_dcdata::graph_ledger::{
            LedgerNode, decode_nodes_from_ctbnbdl_bytes_with,
            default_ctbnbdl_framing_dcs, encode_nodes_to_ctbnbdl_bytes_with,
        };
        use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
        use ctb_storage_minimal::shorthand::DcShorthand;

        let head_id = SeedGraphIndex::shared()?
            .system_block_most_recent_node_id()
            .context("HEAD system block most recent node ID")?;
        let sh = |dc: DcChar| DcShorthand::from_global_id(dc.to_u128());
        let framing = default_ctbnbdl_framing_dcs();
        let nodes = vec![
            // Statement whose body references unclosed opener `DC_BEGIN_LIST` (`310`) as `[atom_dc]`
            LedgerNode {
                id: head_id.saturating_sub(2),
                tokens: vec![
                    sh(DC_IS_CLOSING_DELIMITER_FOR),
                    sh(DC_END_LIST),
                    sh(DC_BEGIN_LIST),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // Statement whose body references `DC_END_CHECKSUMMED_SECTION` (`544`) as `[atom_dc]`
            // and includes `Dc 1941` section creation timestamp metadata
            LedgerNode {
                id: head_id.saturating_sub(1),
                tokens: vec![
                    sh(DC_IS_DEPRECATED),
                    sh(DC_END_CHECKSUMMED_SECTION),
                    sh(DC_BOOLEAN_TRUE),
                ],
                comment: String::new(),
                created_ns: Some(1_732_245_000_123_456_789),
            },
            // Bare value payload containing `Dc 2239` quoting `DC_BEGIN_LIST`
            LedgerNode {
                id: head_id,
                tokens: vec![
                    sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM),
                    sh(DC_BEGIN_LIST),
                    DcShorthand::Unicode(0x41),
                ],
                comment: String::new(),
                created_ns: Some(-42_000_000_000),
            },
        ];

        let bundle_bytes = encode_nodes_to_ctbnbdl_bytes_with(&nodes, framing)?;
        let decoded_nodes =
            decode_nodes_from_ctbnbdl_bytes_with(&bundle_bytes, framing)?;
        ensure!(
            decoded_nodes == nodes,
            "Decoded .ctbnbdl nodes must roundtrip created_ns and tokens exactly"
        );

        let (doc, _) =
            ctb_formats_dcstring::converters::dcal::ctbnbdl2_to_dcmstring_with_options(
                &bundle_bytes,
                false,
            )?;
        validate_dc_mixed_strict(&doc)?;

        // DcMixed2 -> DcMixed1 -> DcMixed2 must recompute and verify section SHA-256 digests cleanly.
        let (dcmm1_bytes, _) = dcmstring_to_dcmm1(&doc)?;
        let (roundtrip_doc, _) = dcmm1_to_dcmstring(&dcmm1_bytes)?;
        ensure!(
            roundtrip_doc.as_bytes() == doc.as_bytes(),
            "DcMixed2 -> DcMixed1 -> DcMixed2 must preserve checksummed .ctbnbdl document byte-for-byte"
        );
        validate_dc_mixed_strict(&roundtrip_doc)?;

        // Corrupting the final byte (inside node 2's trailing `Dc 545` SHA-256 digest)
        // must fail strict validation while forgiving arena parsing records a diagnostic.
        let mut tampered = doc.as_bytes().to_vec();
        let tamper_idx = tampered.len().saturating_sub(1);
        let b = tampered.get_mut(tamper_idx).context("tamper index")?;
        *b ^= 0x01;
        let tampered_mstr = DcMstring::from_bytes(tampered)?;
        ensure!(
            validate_dc_mixed_strict(&tampered_mstr).is_err(),
            "Tampered checksummed section must fail strict validation"
        );
        let mut forg_nav = DcDocumentNavigator::from_mstr(&tampered_mstr);
        let mut forg_arena = DcSyntaxArena::new();
        forg_nav.parse_document_into_arena(
            &mut forg_arena,
            &DcProjectionPolicy::forgiving(),
        )?;
        ensure!(
            !forg_arena.diagnostics().is_empty(),
            "Forgiving parse of tampered checksummed section must record diagnostic"
        );

        Ok(())
    }
}
