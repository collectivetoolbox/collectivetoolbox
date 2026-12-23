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

//! End-to-end opaque-box test suite for Tier 4 `Dc` expression evaluation and stream splicing.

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

        use ctb_formats_dcdata::graph_store::{
            decode_nodes_from_ctbnbdl_bytes, encode_nodes_to_ctbnbdl_bytes,
            partition_active_and_inactive_nodes, update_graph_in_memory,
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
                &include_bytes!("../../../../../../assets/dcdata/README-named-types.csv")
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
        let (original, _) = update_graph_in_memory(
            Vec::new(),
            &definitions,
            &formats,
            &scripts,
            Some(&named),
        )?;
        let revision1 = original.last().context("Empty initial graph")?.id;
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
        let (updated, statistics) = update_graph_in_memory(
            original.clone(),
            &definitions,
            &formats,
            &scripts,
            Some(&updated_named),
        )?;
        assert_eq!(updated.get(..original.len()), Some(original.as_slice()));
        assert!(statistics.nodes_superseded > 0);
        let revision2 = updated.last().context("Empty updated graph")?.id;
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
        let (restricted_nodes, _) = update_graph_in_memory(
            updated.clone(),
            &definitions,
            &formats,
            &scripts,
            Some(&restricted_named),
        )?;
        let restricted_revision = restricted_nodes
            .last()
            .context("Empty restricted graph")?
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
        let (prefix_restricted_nodes, _) = update_graph_in_memory(
            updated,
            &definitions,
            &formats,
            &scripts,
            Some(&prefix_restricted_named),
        )?;
        let prefix_restricted_revision = prefix_restricted_nodes
            .last()
            .context("Empty prefix-restricted graph")?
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
