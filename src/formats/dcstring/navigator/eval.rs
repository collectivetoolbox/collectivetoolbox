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

//! Syntax pattern evaluation, construct validation, and subtype constraints.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::{
    Arc, CharTarget, Cow, DCMM_HEADER_LEN, DcByteSpan, DcCharExt,
    DcDocumentNavigator, DcFrameHeaderInfo, DcMstr, DcMstring,
    DcProjectionPolicy, DcRole, DcStr, DcString, DcSyntaxArena, DcSyntaxKind,
    Digest, MAX_NAV_CACHE_ENTRIES, NavBackend, Quantifier, Read,
    SubtypeConstraint, SyntaxDiagnostic, SyntaxElement, SyntaxPattern,
    SyntaxRuleResolver, SyntaxTerm, default_syntax_resolver,
};

mod constraints_and_grammar;
mod pattern_eval;

pub use constraints_and_grammar::*;

/// Maximum recursion depth allowed during grammar rule expansion.
pub const MAX_SYNTAX_EXPANSION_DEPTH: usize = 32;

/// Default maximum container and wrapper nesting depth during arena building and projection.
pub const DEFAULT_MAX_PROJECTION_DEPTH: usize = 64;

/// Requirement for a value position in Document Character syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueRequirement<'a> {
    /// A named construct from README-named-types.csv, e.g. `("string", None)` or `("number", Some(&SubtypeConstraint::Number(...)))`.
    NamedConstruct {
        /// Name of the construct.
        name: &'a str,
        /// Optional subtype constraint.
        subtype: Option<&'a SubtypeConstraint>,
    },
    /// A specific format or type token.
    TypeToken(DcChar),
    /// A specific container or tagged construct opener (up to `<equiv>`).
    ConstructOpener(DcChar),
}

/// Result of evaluating an expression in a value position.
#[derive(Debug, Clone)]
pub enum DcEvaluatedValue {
    /// Evaluated `DcMstring` / token sequence that can be spliced or validated against any syntax rule.
    Document(DcMstring),
    /// Direct typed shared value from `SharedValueContext`.
    SharedBinding {
        /// Name of the shared binding.
        name: String,
    },
}

/// Trait for evaluating expressions (e.g. Lisp/Scheme-like expressions or stream splicing) in Dc streams.
pub trait DcExpressionEvaluator: Send + Sync {
    /// Evaluates an expression node when encountered in a value position.
    ///
    /// # Errors
    /// Returns an error if expression evaluation fails.
    fn eval_expression_for_requirement(
        &self,
        expr_tokens: &[DcChar],
        requirement: &ValueRequirement<'_>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcEvaluatedValue>>;

    /// Evaluates a stream-splicing invocation and returns
    /// the `DcChar` tokens to splice into the navigator's active stream.
    ///
    /// # Errors
    /// Returns an error if evaluating the splice invocation fails.
    fn eval_stream_splice(
        &self,
        call_tokens: &[DcChar],
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<Vec<DcChar>>>;
}

/// Default expression evaluator supporting equivalent representations and
/// Dc-WASM helper routines.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultDcExpressionEvaluator;

/// Prevents candidate expressions from executing during graph syntax recognition.
struct SyntaxOnlyDcExpressionEvaluator;

impl DcExpressionEvaluator for SyntaxOnlyDcExpressionEvaluator {
    fn eval_expression_for_requirement(
        &self,
        _expr_tokens: &[DcChar],
        _requirement: &ValueRequirement<'_>,
        _resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcEvaluatedValue>> {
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

/// Returns `true` when `tokens` matches the named construct `construct_name` completely
/// under `resolver` without executing nested candidate expressions.
pub(crate) fn tokens_match_named_construct_with_resolver(
    tokens: &[DcChar],
    construct_name: &str,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<bool> {
    let mut prog_mstr = DcMstring::new();
    for &token in tokens {
        prog_mstr.push_char(token);
    }
    let mut routine_navigator = DcDocumentNavigator::from_mstr(&prog_mstr);
    let mut routine_context = SyntaxEvalContext::new(resolver, None);
    routine_context.evaluator = Some(Arc::new(SyntaxOnlyDcExpressionEvaluator));
    let matched = routine_navigator.eval_term_single(
        &SyntaxTerm::NamedConstruct {
            name: construct_name.to_owned(),
            subtype: None,
            capture_var: None,
        },
        &mut routine_context,
    )?;
    Ok(matched
        && !routine_context.has_errors
        && routine_navigator.position() == routine_navigator.active_span().end)
}

impl DefaultDcExpressionEvaluator {
    /// Creates a [`SharedQuotaDcExpressionEvaluator`] initialized with explicit [`crate::DcWasmResourceLimits`].
    #[must_use]
    pub fn with_resource_limits(
        limits: crate::DcWasmResourceLimits,
    ) -> SharedQuotaDcExpressionEvaluator {
        SharedQuotaDcExpressionEvaluator::with_resource_limits(limits)
    }

    /// Creates a [`SharedQuotaDcExpressionEvaluator`] backed by an existing [`crate::converters::wasm::SharedWasmTaskQuota`].
    #[must_use]
    pub const fn with_shared_task_quota(
        shared_quota: crate::converters::wasm::SharedWasmTaskQuota,
    ) -> SharedQuotaDcExpressionEvaluator {
        SharedQuotaDcExpressionEvaluator::with_shared_task_quota(shared_quota)
    }
}

/// Expression evaluator sharing a task-level [`crate::converters::wasm::SharedWasmTaskQuota`]
/// across all helper evaluations and nested syntax contexts.
#[derive(Debug, Clone)]
pub struct SharedQuotaDcExpressionEvaluator {
    shared_quota: crate::converters::wasm::SharedWasmTaskQuota,
}

impl Default for SharedQuotaDcExpressionEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedQuotaDcExpressionEvaluator {
    /// Creates a [`SharedQuotaDcExpressionEvaluator`] with default [`crate::DcWasmResourceLimits`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            shared_quota: crate::converters::wasm::SharedWasmTaskQuota::new(
                crate::DcWasmResourceLimits::default(),
            ),
        }
    }

    /// Creates a [`SharedQuotaDcExpressionEvaluator`] initialized with explicit [`crate::DcWasmResourceLimits`].
    #[must_use]
    pub fn with_resource_limits(limits: crate::DcWasmResourceLimits) -> Self {
        Self {
            shared_quota: crate::converters::wasm::SharedWasmTaskQuota::new(
                limits,
            ),
        }
    }

    /// Creates a [`SharedQuotaDcExpressionEvaluator`] backed by an existing [`crate::converters::wasm::SharedWasmTaskQuota`].
    #[must_use]
    pub const fn with_shared_task_quota(
        shared_quota: crate::converters::wasm::SharedWasmTaskQuota,
    ) -> Self {
        Self { shared_quota }
    }

    /// Returns the shared [`crate::converters::wasm::SharedWasmTaskQuota`] for this evaluator.
    #[must_use]
    pub const fn shared_task_quota(
        &self,
    ) -> &crate::converters::wasm::SharedWasmTaskQuota {
        &self.shared_quota
    }
}

impl DcExpressionEvaluator for DefaultDcExpressionEvaluator {
    fn eval_expression_for_requirement(
        &self,
        expr_tokens: &[DcChar],
        requirement: &ValueRequirement<'_>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcEvaluatedValue>> {
        eval_expression_for_requirement_impl(
            expr_tokens,
            requirement,
            resolver,
            None,
        )
    }

    fn eval_stream_splice(
        &self,
        call_tokens: &[DcChar],
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<Vec<DcChar>>> {
        eval_stream_splice_impl(call_tokens, resolver, None)
    }
}

impl DcExpressionEvaluator for SharedQuotaDcExpressionEvaluator {
    fn eval_expression_for_requirement(
        &self,
        expr_tokens: &[DcChar],
        requirement: &ValueRequirement<'_>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcEvaluatedValue>> {
        eval_expression_for_requirement_impl(
            expr_tokens,
            requirement,
            resolver,
            Some(self.shared_quota.clone()),
        )
    }

    fn eval_stream_splice(
        &self,
        call_tokens: &[DcChar],
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<Vec<DcChar>>> {
        eval_stream_splice_impl(
            call_tokens,
            resolver,
            Some(self.shared_quota.clone()),
        )
    }
}

pub(crate) fn resolve_pinned_syntax_resolver(
    base_resolver: &dyn SyntaxRuleResolver,
    pin_node_id: u128,
) -> Result<Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>> {
    use ctb_formats_dcdata::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
        unsupported_graph_block_description,
    };
    use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
    use ctb_formats_dcdata::syntax::DatasetRuleResolver;

    if let Some(block_desc) = unsupported_graph_block_description(pin_node_id) {
        bail!(
            "Unsupported graph block pin in Dc 641: node ID l{pin_node_id} targets {block_desc}"
        );
    }
    ensure!(
        (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_node_id),
        "Invalid System-block most recent node ID {pin_node_id} for Dc 641: expected System block range {SYSTEM_REGION_START}..={SYSTEM_REGION_END}"
    );
    if let Some(existing) =
        ctb_formats_dcdata::syntax::get_registered_historical_syntax_resolver(
            pin_node_id,
        )
    {
        return Ok(existing);
    }
    if let Some(sg) = base_resolver.seed_graph() {
        let head_id = sg
            .system_block_most_recent_node_id()
            .max(sg.nodes().iter().map(|n| n.id).max())
            .context(
                "Cannot resolve Dc 641 pin against an empty System graph",
            )?;
        ensure!(
            pin_node_id <= head_id,
            "Document pin Dc 641 requires a newer System graph snapshot than the local graph (l{pin_node_id} > l{head_id})"
        );
        if !sg.is_from_asset_bundle() {
            use std::collections::VecDeque;
            use std::sync::{Mutex, OnceLock, Weak};

            struct CachedCustomPinnedResolver {
                parent_id: u64,
                pin_id: u128,
                parent_weak: Option<Weak<SeedGraphIndex>>,
                holds_parent_arc: bool,
                resolver: Arc<DatasetRuleResolver>,
            }

            const MAX_CUSTOM_PINNED_RESOLVER_CACHE_ENTRIES: usize =
                if cfg!(target_pointer_width = "32") {
                    1
                } else {
                    4
                };
            static CUSTOM_PINNED_RESOLVER_CACHE: OnceLock<
                Mutex<VecDeque<CachedCustomPinnedResolver>>,
            > = OnceLock::new();

            let prune_dead_parents =
                |guard: &mut VecDeque<CachedCustomPinnedResolver>| {
                    let mut dead_parent_ids: Vec<u64> = Vec::new();
                    for entry in guard.iter() {
                        if let Some(ref w) = entry.parent_weak {
                            let internal_self_refs = guard
                                .iter()
                                .filter(|e| {
                                    e.parent_id == entry.parent_id
                                        && e.holds_parent_arc
                                })
                                .count();
                            if w.strong_count() <= internal_self_refs
                                && !dead_parent_ids.contains(&entry.parent_id)
                            {
                                dead_parent_ids.push(entry.parent_id);
                            }
                        }
                    }
                    if !dead_parent_ids.is_empty() {
                        guard.retain(|e| !dead_parent_ids.contains(&e.parent_id));
                    }
                };

            let parent_id = sg.instance_id();
            let cache = CUSTOM_PINNED_RESOLVER_CACHE
                .get_or_init(|| Mutex::new(VecDeque::new()));
            if let Ok(mut guard) = cache.lock() {
                prune_dead_parents(&mut guard);
                if let Some(pos) = guard.iter().position(|entry| {
                    entry.parent_id == parent_id && entry.pin_id == pin_node_id
                }) && let Some(entry) = guard.remove(pos)
                {
                    let hit = Arc::clone(&entry.resolver);
                    guard.push_back(entry);
                    return Ok(hit);
                }
            }
            let pinned_sg = sg.pinned_custom_snapshot(pin_node_id);
            let holds_parent_arc = pinned_sg.instance_id() == parent_id;
            let built =
                Arc::new(DatasetRuleResolver::from_seed_graph_arc(pinned_sg)?);
            let parent_weak = sg.try_upgrade_arc().map(|a| Arc::downgrade(&a));
            if let Ok(mut guard) = cache.lock() {
                prune_dead_parents(&mut guard);
                if let Some(pos) = guard.iter().position(|entry| {
                    entry.parent_id == parent_id && entry.pin_id == pin_node_id
                }) {
                    let _ = guard.remove(pos);
                }
                while guard.len() >= MAX_CUSTOM_PINNED_RESOLVER_CACHE_ENTRIES {
                    let _ = guard.pop_front();
                }
                guard.push_back(CachedCustomPinnedResolver {
                    parent_id,
                    pin_id: pin_node_id,
                    parent_weak,
                    holds_parent_arc,
                    resolver: Arc::clone(&built),
                });
            }
            return Ok(built);
        }
    }
    ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(pin_node_id)
}

fn extract_dc_641_statement_operand(
    pin_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<u128> {
    let first = pin_tokens
        .first()
        .copied()
        .context("Empty Dc 641 pin statement")?;
    ensure!(
        first.fills_role_with(
            DcRole::GlobalGraphSystemBlockMostRecentNodeId,
            resolver
        ) || DcRole::GlobalGraphSystemBlockMostRecentNodeId
            .matches_canonical(first.to_u128()),
        "Expected Dc 641 pin tag, found {first}"
    );
    // Reason for fallback: missing operand after Dc 641 produces an empty slice rejected below.
    let operand_slice = pin_tokens.get(1..).unwrap_or(&[]);
    let second = operand_slice
        .first()
        .copied()
        .context("Missing System-block node ID operand after Dc 641")?;
    if second.fills_role_with(DcRole::Escape, resolver)
        || DcRole::Escape.matches_canonical(second.to_u128())
        || second.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
        || DcRole::QuoteFollowingDcAsAtom.matches_canonical(second.to_u128())
    {
        if second.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            || DcRole::QuoteFollowingDcAsAtom
                .matches_canonical(second.to_u128())
        {
            if let Some(third) = operand_slice.get(1).copied()
                && (third.fills_role_with(DcRole::Escape, resolver)
                    || DcRole::Escape.matches_canonical(third.to_u128()))
            {
                ensure!(
                    operand_slice.len() == 3,
                    "Trailing tokens in quoted-escaped Dc 641 atom_dc operand"
                );
                let fourth = operand_slice
                    .get(2)
                    .copied()
                    .context("Dangling escape after Dc 2239 in Dc 641 atom_dc operand")?;
                return Ok(fourth.to_u128());
            }
        }
        ensure!(
            operand_slice.len() == 2,
            "Trailing tokens in escaped/quoted Dc 641 atom_dc operand"
        );
        let escaped = operand_slice
            .get(1)
            .copied()
            .context("Dangling escape/quote in Dc 641 atom_dc operand")?;
        return Ok(escaped.to_u128());
    }
    if second.fills_role_with(DcRole::EvaluateValueAsAtom, resolver) {
        // Reason for fallback: missing operand after Dc 616 produces an empty slice rejected below.
        let inner_expr = operand_slice.get(1..).unwrap_or(&[]);
        let eval_doc = eval_expression_for_requirement_impl(
            inner_expr,
            &ValueRequirement::NamedConstruct {
                name: "value",
                subtype: None,
            },
            resolver,
            shared_quota,
        )?
        .context("Dc 616 inside Dc 641 pin failed to evaluate")?;
        let DcEvaluatedValue::Document(mstr) = eval_doc else {
            bail!(
                "Dc 616 inside Dc 641 pin must evaluate to a Document value"
            );
        };
        let chars: Vec<DcChar> = mstr.to_dc_string()?.chars().collect();
        ensure!(
            chars.len() == 1,
            "Dc 616 inside Dc 641 pin must evaluate to 1 atom Dc, got {} tokens",
            chars.len()
        );
        let pin_ch = chars
            .first()
            .copied()
            .context("Empty evaluated Dc 641 pin")?;
        return Ok(pin_ch.to_u128());
    }
    ensure!(
        operand_slice.len() == 1,
        "Unexpected trailing tokens in Dc 641 pin"
    );
    Ok(second.to_u128())
}

pub(crate) fn extract_pin_node_id_from_pin_description(
    pin_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<u128> {
    let first = pin_tokens
        .first()
        .copied()
        .context("Empty pin_description in ResolveToPin")?;
    if first.fills_role_with(DcRole::BeginPinDescription, resolver)
        || first == ctb_formats_dcdata::dc::DC_BEGIN_PIN_DESCRIPTION
    {
        let last = pin_tokens
            .last()
            .copied()
            .context("Empty Dc 1965..Dc 1966 pin_description")?;
        ensure!(
            pin_tokens.len() >= 2
                && (last.fills_role_with(DcRole::EndPinDescription, resolver)
                    || last == ctb_formats_dcdata::dc::DC_END_PIN_DESCRIPTION),
            "Unclosed Dc 1965..Dc 1966 pin_description in ResolveToPin"
        );
        // Pre-evaluate any `Dc 616` (`EvaluateValueAsAtom`) operand on `Dc 641` or `Dc 1967`
        // inside `1965..1966`, then decode and validate `DcPinDescription` fail-closed.
        let mut normalized = DcMstring::new();
        normalized.push_char(first);
        let inner = pin_tokens
            .get(1..pin_tokens.len().saturating_sub(1))
            .context("Dc 1965..Dc 1966 inner slice out of bounds")?;
        let mut idx = 0usize;
        while let Some(&tok) = inner.get(idx) {
            let is_pin_clause_tag = tok.fills_role_with(
                DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                resolver,
            ) || tok.fills_role_with(
                DcRole::MostRecentGlobalGraphNodeId,
                resolver,
            );
            if is_pin_clause_tag
                && let Some(&op_head) = inner.get(idx.saturating_add(1))
                && op_head
                    .fills_role_with(DcRole::EvaluateValueAsAtom, resolver)
            {
                let mut rem_mstr = DcMstring::new();
                for &rem_ch in inner.get(idx.saturating_add(2)..).into_iter().flatten()
                {
                    rem_mstr.push_char(rem_ch);
                }
                let mut rem_nav = DcDocumentNavigator::from_mstr(&rem_mstr);
                let val_start = rem_nav.position();
                let mut val_ctx = SyntaxEvalContext::new(resolver, None);
                if let Some(ref shared) = shared_quota {
                    val_ctx.evaluator = Some(Arc::new(
                        SharedQuotaDcExpressionEvaluator::with_shared_task_quota(
                            shared.clone(),
                        ),
                    ));
                }
                let matched_val = rem_nav.eval_term_single(
                    &SyntaxTerm::NamedConstruct {
                        name: "value".to_owned(),
                        subtype: None,
                        capture_var: None,
                    },
                    &mut val_ctx,
                )?;
                ensure!(
                    matched_val
                        && !val_ctx.has_errors
                        && rem_nav.position() > val_start,
                    "Invalid Dc 616 [value] operand inside Dc 1965..Dc 1966 pin_description"
                );
                let expr_u128s = rem_nav.read_tokens_in_span(DcByteSpan::new(
                    val_start,
                    rem_nav.position(),
                ))?;
                let expr_chars: Vec<DcChar> =
                    expr_u128s.into_iter().map(DcChar::from_u128).collect();
                let eval_doc = eval_expression_for_requirement_impl(
                    &expr_chars,
                    &ValueRequirement::NamedConstruct {
                        name: "value",
                        subtype: None,
                    },
                    resolver,
                    shared_quota.clone(),
                )?
                .context(
                    "Dc 616 inside Dc 1965..Dc 1966 pin_description failed to evaluate",
                )?;
                let DcEvaluatedValue::Document(mstr) = eval_doc else {
                    bail!(
                        "Dc 616 inside Dc 1965..Dc 1966 pin_description must evaluate to a Document value"
                    );
                };
                let chars: Vec<DcChar> = mstr.to_dc_string()?.chars().collect();
                ensure!(
                    chars.len() == 1,
                    "Dc 616 inside Dc 1965..Dc 1966 pin_description must evaluate to 1 atom Dc, got {} tokens",
                    chars.len()
                );
                let atom = chars
                    .first()
                    .copied()
                    .context("Empty evaluated Dc 616 pin atom")?;
                normalized.push_char(tok);
                if atom.to_short().is_ok() {
                    normalized.push_char(
                        ctb_formats_dcdata::dc::DC_QUOTE_FOLLOWING_DC_AS_ATOM,
                    );
                }
                normalized.push_char(atom);
                idx = idx
                    .saturating_add(2)
                    .saturating_add(expr_chars.len());
                continue;
            }
            normalized.push_char(tok);
            idx = idx.saturating_add(1);
        }
        normalized.push_char(last);

        let pin_desc: super::pinning::DcPinDescription = normalized
            .decode_with_resolver(resolver, &DcProjectionPolicy::strict())?;
        let eff_sys_id =
            pin_desc.validate_enforceable(resolver.seed_graph())?.context(
                "Empty Dc 1965..Dc 1966 pin_description in ResolveToPin",
            )?;
        return Ok(eff_sys_id);
    }

    ensure!(
        resolver.closer_for_opener(&CharTarget::Dc(1965)).is_none(),
        "Unsupported pin_description opener {first} in ResolveToPin (expected Dc 1965..Dc 1966)"
    );
    extract_dc_641_statement_operand(pin_tokens, resolver, shared_quota)
}

fn split_resolve_to_pin_operands(
    tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<(
    Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>,
    Vec<DcChar>,
)> {
    let mut rest_mstr = DcMstring::new();
    for &tok in tokens.iter().skip(1) {
        rest_mstr.push_char(tok);
    }
    let mut nav = DcDocumentNavigator::from_mstr(&rest_mstr);
    let start_pos = nav.position();
    let mut ctx = SyntaxEvalContext::new(resolver, None);
    if let Some(ref shared) = shared_quota {
        ctx.evaluator = Some(Arc::new(
            SharedQuotaDcExpressionEvaluator::with_shared_task_quota(
                shared.clone(),
            ),
        ));
    }
    let matched_pin = nav.eval_term_single(
        &SyntaxTerm::NamedConstruct {
            name: "pin_description".to_owned(),
            subtype: None,
            capture_var: None,
        },
        &mut ctx,
    )?;
    ensure!(
        matched_pin && !ctx.has_errors && nav.position() > start_pos,
        "ResolveToPin requires a valid leading [pin_description]"
    );
    let pin_end = nav.position();
    let pin_u128s =
        nav.read_tokens_in_span(DcByteSpan::new(start_pos, pin_end))?;
    let pin_chars: Vec<DcChar> =
        pin_u128s.into_iter().map(DcChar::from_u128).collect();
    let pin_node_id = extract_pin_node_id_from_pin_description(
        &pin_chars,
        resolver,
        shared_quota,
    )?;
    let pinned_res = resolve_pinned_syntax_resolver(resolver, pin_node_id)?;
    let total_len = u64::try_from(rest_mstr.len())?;
    ensure!(
        pin_end < total_len,
        "ResolveToPin is missing its target ([value] | [atom_dc]) operand"
    );
    let operand_u128s =
        nav.read_tokens_in_span(DcByteSpan::new(pin_end, total_len))?;
    let operand_chars: Vec<DcChar> =
        operand_u128s.into_iter().map(DcChar::from_u128).collect();
    Ok((pinned_res, operand_chars))
}

fn strip_leading_dc_comment_frames<'a>(
    mut chars: &'a [DcChar],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<&'a [DcChar]> {
    while let Some(&first) = chars.first() {
        let end_role = if first
            .fills_role_with(DcRole::BeginSingleLineComment, resolver)
            || first.fills_role_with(
                DcRole::BeginSingleLineCommentNewLine,
                resolver,
            ) {
            Some(DcRole::EndSingleLineComment)
        } else if first.fills_role_with(DcRole::BeginBlockComment, resolver)
            || first.fills_role_with(DcRole::BeginBlockCommentNewLine, resolver)
        {
            Some(DcRole::EndBlockComment)
        } else {
            None
        };
        let Some(closer_role) = end_role else {
            break;
        };
        let mut idx = 1usize;
        let mut closed = false;
        while let Some(&ch) = chars.get(idx) {
            if ch.fills_role_with(DcRole::Escape, resolver) {
                idx = idx.saturating_add(2);
                continue;
            }
            idx = idx.saturating_add(1);
            if ch.fills_role_with(closer_role, resolver) {
                closed = true;
                break;
            }
        }
        ensure!(closed, "Unterminated comment frame in target Dc document");
        // Reason for fallback: idx == chars.len() yields an empty trailing slice.
        chars = chars.get(idx..).unwrap_or(&[]);
    }
    Ok(chars)
}

/// Evaluates `Dc 2608 "Convert Dc string to WASM"` (`.EM Miscellaneous`) via the
/// System-graph StageR 3 implementation
/// (`impls/std/formats/transformations/dc_to_wasm.sr3`).
fn eval_convert_dc_string_to_wasm(
    call_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let head_dc = call_tokens
        .first()
        .copied()
        .context("Empty ConvertDcStringToWasm invocation")?;
    // Reason for fallback: missing argument slice yields empty slice rejected below.
    let raw_arg = call_tokens.get(1..).unwrap_or(&[]);
    ensure!(
        !raw_arg.is_empty(),
        "ConvertDcStringToWasm requires a [string] argument"
    );

    let unwrapped_arg = if raw_arg
        .first()
        .is_some_and(|c| c.fills_role_with(DcRole::BeginParameter, resolver))
    {
        ensure!(
            raw_arg.len() >= 2
                && raw_arg.last().is_some_and(|c| {
                    c.fills_role_with(DcRole::EndParameter, resolver)
                }),
            "Unclosed parameter container in ConvertDcStringToWasm"
        );
        raw_arg
            .get(1..raw_arg.len().saturating_sub(1))
            .context("Parameter container slice out of bounds")?
    } else {
        raw_arg
    };
    ensure!(
        !unwrapped_arg.is_empty(),
        "ConvertDcStringToWasm parameter is empty"
    );

    let normalized_call: Vec<DcChar> = if unwrapped_arg
        .first()
        .is_some_and(|c| c.fills_role_with(DcRole::BeginLiteral, resolver))
    {
        call_tokens.to_vec()
    } else {
        let evaluated = eval_expression_for_requirement_impl(
            unwrapped_arg,
            &ValueRequirement::NamedConstruct {
                name: "string",
                subtype: None,
            },
            resolver,
            shared_quota.clone(),
        )?
        .context(
            "ConvertDcStringToWasm operand did not evaluate to a [string]",
        )?;
        let DcEvaluatedValue::Document(str_doc) = evaluated else {
            bail!(
                "ConvertDcStringToWasm operand must evaluate to a Document [string]"
            );
        };
        let mut rebuilt = vec![head_dc];
        for ch in str_doc.to_dc_string()?.chars() {
            rebuilt.push(ch);
        }
        rebuilt
    };

    let string_slice = if normalized_call
        .get(1)
        .is_some_and(|c| c.fills_role_with(DcRole::BeginParameter, resolver))
    {
        // Reason for fallback: parameter wrapper bounds were checked above.
        normalized_call
            .get(2..normalized_call.len().saturating_sub(1))
            .unwrap_or(&[])
    } else {
        // Reason for fallback: normalized_call always starts with head_dc followed by string tokens.
        normalized_call.get(1..).unwrap_or(&[])
    };
    ensure!(
        tokens_match_named_construct_with_resolver(
            string_slice,
            "string",
            resolver,
        )?,
        "ConvertDcStringToWasm requires a valid [string] literal argument"
    );

    let mut canonical_call =
        Vec::with_capacity(string_slice.len().saturating_add(1));
    canonical_call.push(head_dc);
    canonical_call.extend_from_slice(string_slice);
    crate::converters::wasm::run_graph_stager_dc_2608_with_quota(
        &canonical_call,
        resolver,
        shared_quota,
    )?
    .context(
        "ConvertDcStringToWasm requires a SeedGraphIndex snapshot on SyntaxRuleResolver",
    )
}

/// Applies a System-graph `.Formats:transformation` converter (`format_id`, such as
/// `FormatId::StageL3ToWasm` `f1680` or `FormatId::StageR3ToStageL3` `f1681`) to `doc`.
///
/// Strips optional leading comment frames and honors an optional leading
/// `pin_description` (`Dc 641 "Global graph system block most recent node ID at time of document creation"`).
pub(crate) fn apply_graph_dc_transformation_format(
    doc: &DcMstr,
    format_id: ctb_utilities::format_id::FormatId,
) -> Result<DcMstring> {
    use crate::converters::wasm::{DcWasmResourceLimits, SharedWasmTaskQuota};
    use ctb_storage_minimal::shorthand::DcShorthand;

    let fmt_dc_id = format_id.dc_id().with_context(|| {
        format!("Format {format_id:?} has no assigned Format Dc ID")
    })?;
    let fmt_sh = DcShorthand::from_global_id(fmt_dc_id);

    let base_resolver = default_syntax_resolver();
    let raw_chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut body_chars =
        strip_leading_dc_comment_frames(&raw_chars, base_resolver.as_ref())?;
    ensure!(
        !body_chars.is_empty(),
        "Input document for transformation {} ({}) contains no tokens",
        format_id.ident(),
        format_id.shorthand()
    );

    let mut pinned_holder: Option<
        Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>,
    > = None;
    if body_chars.first().is_some_and(|c| {
        c.fills_role_with(DcRole::BeginPinDescription, base_resolver.as_ref())
    }) {
        let mut nav_mstr = DcMstring::new();
        for &tok in body_chars {
            nav_mstr.push_char(tok);
        }
        let mut nav = DcDocumentNavigator::from_mstr(&nav_mstr);
        let start_pos = nav.position();
        let mut ctx = SyntaxEvalContext::new(base_resolver.as_ref(), None);
        let matched_pin = nav.eval_term_single(
            &SyntaxTerm::NamedConstruct {
                name: "pin_description".to_owned(),
                subtype: None,
                capture_var: None,
            },
            &mut ctx,
        )?;
        ensure!(
            matched_pin && !ctx.has_errors && nav.position() > start_pos,
            "Invalid leading [pin_description] in transformation input document"
        );
        let pin_end = nav.position();
        let pin_u128s =
            nav.read_tokens_in_span(DcByteSpan::new(start_pos, pin_end))?;
        let pin_tokens: Vec<DcChar> =
            pin_u128s.into_iter().map(DcChar::from_u128).collect();
        let pin_id = extract_pin_node_id_from_pin_description(
            &pin_tokens,
            base_resolver.as_ref(),
            None,
        )?;
        pinned_holder = Some(resolve_pinned_syntax_resolver(
            base_resolver.as_ref(),
            pin_id,
        )?);
        // Reason for fallback: empty slice after pin_tokens is rejected immediately below.
        let after_pin = body_chars.get(pin_tokens.len()..).unwrap_or(&[]);
        body_chars =
            strip_leading_dc_comment_frames(after_pin, base_resolver.as_ref())?;
        ensure!(
            !body_chars.is_empty(),
            "Transformation input document contains only a pin_description and no body"
        );
    } else if body_chars.first().is_some_and(|c| {
        c.fills_role_with(
            DcRole::GlobalGraphSystemBlockMostRecentNodeId,
            base_resolver.as_ref(),
        )
    }) {
        let mut nav_mstr = DcMstring::new();
        for &tok in body_chars {
            nav_mstr.push_char(tok);
        }
        let mut nav = DcDocumentNavigator::from_mstr(&nav_mstr);
        let start_pos = nav.position();
        let stub = nav
            .scan_sibling_stub_with_resolver(
                &DcProjectionPolicy::strict(),
                base_resolver.as_ref(),
            )?
            .context(
                "Invalid leading Dc 641 header in transformation input document",
            )?;
        let pin_u128s = nav.read_tokens_in_span(DcByteSpan::new(
            start_pos,
            stub.outer_span.end,
        ))?;
        let pin_tokens: Vec<DcChar> =
            pin_u128s.into_iter().map(DcChar::from_u128).collect();
        let pin_id = extract_dc_641_statement_operand(
            &pin_tokens,
            base_resolver.as_ref(),
            None,
        )?;
        pinned_holder = Some(resolve_pinned_syntax_resolver(
            base_resolver.as_ref(),
            pin_id,
        )?);
        // Reason for fallback: empty slice after pin_tokens is rejected immediately below.
        let after_pin = body_chars.get(pin_tokens.len()..).unwrap_or(&[]);
        body_chars =
            strip_leading_dc_comment_frames(after_pin, base_resolver.as_ref())?;
        ensure!(
            !body_chars.is_empty(),
            "Transformation input document contains only a Dc 641 header and no body"
        );
    }

    let active_resolver: &dyn SyntaxRuleResolver =
        if let Some(ref pinned) = pinned_holder {
            pinned.as_ref()
        } else {
            base_resolver.as_ref()
        };
    let sg = active_resolver.seed_graph().context(
        "Active syntax resolver does not expose a SeedGraphIndex snapshot",
    )?;

    let steps = sg.list_all_active_converter_steps()?;
    let step = steps
        .into_iter()
        .find(|s| s.subject == fmt_sh)
        .with_context(|| {
            format!(
                "No active converter implementation found in System graph snapshot for transformation {} ({})",
                format_id.ident(),
                format_id.shorthand()
            )
        })?;

    let first_body = body_chars
        .first()
        .copied()
        .context("Empty transformation body")?;
    let first_sh = DcShorthand::from_global_id(first_body.to_u128());
    ensure!(
        first_sh == step.src,
        "Transformation {} ({}) expects input starting with {}, found {}",
        format_id.ident(),
        format_id.shorthand(),
        step.src,
        first_sh
    );

    let host_quota = SharedWasmTaskQuota::new(DcWasmResourceLimits {
        max_instructions_per_step: 500_000_000,
        max_memory_pages: 512,
        max_step_output_bytes: 16 * 1024 * 1024,
        max_session_output_bytes: 32 * 1024 * 1024,
        ..DcWasmResourceLimits::default()
    });
    let raw_out =
        crate::converters::wasm::run_active_converter_step_on_dc_slice_with_quota(
            &step,
            body_chars,
            sg,
            active_resolver,
            Some(host_quota),
        )?;

    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    if step.dst == wasm_dst_sh {
        let out_chars: Vec<DcChar> = raw_out.to_dc_string()?.chars().collect();
        let out_shorthands: Vec<DcShorthand> = out_chars
            .iter()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();
        return crate::converters::wasm::expand_graph_wasm_shorthands_to_dcmstring(
            &out_shorthands,
            active_resolver,
        );
    }

    Ok(raw_out)
}

fn tokens_satisfy_value_requirement(
    tokens: &[DcChar],
    requirement: &ValueRequirement<'_>,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<bool> {
    let mut mstr = DcMstring::new();
    for &tok in tokens {
        mstr.push_char(tok);
    }
    let mut nav = DcDocumentNavigator::from_mstr(&mstr);
    let mut ctx = SyntaxEvalContext::new(resolver, None);
    if let Some(shared) = shared_quota {
        ctx.evaluator = Some(Arc::new(
            SharedQuotaDcExpressionEvaluator::with_shared_task_quota(shared),
        ));
    }
    let target_term = match requirement {
        ValueRequirement::NamedConstruct { name, subtype } => {
            SyntaxTerm::NamedConstruct {
                name: (*name).to_owned(),
                subtype: subtype.cloned(),
                capture_var: None,
            }
        }
        ValueRequirement::TypeToken(tok) => {
            let Some(target) = CharTarget::from_u128(tok.to_u128()) else {
                return Ok(false);
            };
            SyntaxTerm::CharRef(target)
        }
        ValueRequirement::ConstructOpener(op) => {
            let Some(target) = CharTarget::from_u128(op.to_u128()) else {
                return Ok(false);
            };
            SyntaxTerm::CharRef(target)
        }
    };
    let ok = nav.eval_term_single(&target_term, &mut ctx)?;
    Ok(ok && !ctx.has_errors && nav.position() == u64::try_from(mstr.len())?)
}

fn eval_expression_for_requirement_impl(
    expr_tokens: &[DcChar],
    requirement: &ValueRequirement<'_>,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<Option<DcEvaluatedValue>> {
    let Some(first) = expr_tokens.first() else {
        return Ok(None);
    };
    if first.fills_role_with(DcRole::ResolveToPin, resolver) {
        let (pinned_res, operand_tokens) = split_resolve_to_pin_operands(
            expr_tokens,
            resolver,
            shared_quota.clone(),
        )?;
        if let Some(val) = eval_expression_for_requirement_impl(
            &operand_tokens,
            requirement,
            pinned_res.as_ref(),
            shared_quota.clone(),
        )? {
            return Ok(Some(val));
        }
        if tokens_satisfy_value_requirement(
            &operand_tokens,
            requirement,
            pinned_res.as_ref(),
            shared_quota,
        )? {
            let mut doc = DcMstring::new();
            for &tok in &operand_tokens {
                doc.push_char(tok);
            }
            return Ok(Some(DcEvaluatedValue::Document(doc)));
        }
        return Ok(None);
    }
    if first.fills_role_with(DcRole::ConvertDcStringToWasm, resolver) {
        let wasm_doc = eval_convert_dc_string_to_wasm(
            expr_tokens,
            resolver,
            shared_quota,
        )?;
        return Ok(Some(DcEvaluatedValue::Document(wasm_doc)));
    }
    if first.fills_role_with(DcRole::LangSay, resolver) {
        let output =
            eval_stream_splice_impl(expr_tokens, resolver, shared_quota)?
                .context("lang.say did not produce an evaluated document")?;
        let mut document = DcMstring::new();
        for token in output {
            document.push_char(token);
        }
        return Ok(Some(DcEvaluatedValue::Document(document)));
    }
    if resolver.is_splice_trigger_token(first.to_u128())
        && let Some(wasm_shorthands) =
            resolver.resolve_wasm_definition_tokens(first.to_u128())
    {
        let doc =
                crate::converters::wasm::run_graph_wasm_tokens_on_dc_slice_with_quota(
                    wasm_shorthands,
                    expr_tokens,
                    resolver,
                    shared_quota,
                )?;
        return Ok(Some(DcEvaluatedValue::Document(doc)));
    }
    let is_direct_wasm = first
        .fills_role_with(DcRole::BeginWasmProgram, resolver)
        || (!first.fills_role_with(DcRole::BeginRoutine, resolver)
            && tokens_match_named_construct_with_resolver(
                expr_tokens,
                "Routine",
                resolver,
            )?);
    if is_direct_wasm {
        let mut prog_mstr = DcMstring::new();
        for &token in expr_tokens {
            prog_mstr.push_char(token);
        }
        let empty_input = DcMstring::new();
        let doc =
                crate::converters::wasm::run_dc_wasm_pure_conversion_with_resolver_and_quota(
                    &prog_mstr,
                    &empty_input,
                    resolver,
                    shared_quota,
                )?;
        return Ok(Some(DcEvaluatedValue::Document(doc)));
    }
    if resolver.is_representation_set(first.to_u128()) {
        let mut mstr = DcMstring::new();
        for &tok in expr_tokens {
            mstr.push_char(tok);
        }
        let mut nav = DcDocumentNavigator::from_mstr(&mstr);
        let mut ctx = SyntaxEvalContext::new(resolver, None);
        if let Some(shared) = shared_quota {
            ctx.evaluator = Some(Arc::new(
                SharedQuotaDcExpressionEvaluator::with_shared_task_quota(
                    shared,
                ),
            ));
        }
        let target_term = match requirement {
            ValueRequirement::NamedConstruct { name, subtype } => {
                SyntaxTerm::NamedConstruct {
                    name: (*name).to_owned(),
                    subtype: subtype.cloned(),
                    capture_var: None,
                }
            }
            ValueRequirement::TypeToken(tok) => {
                let Some(target) = CharTarget::from_u128(tok.to_u128()) else {
                    return Ok(None);
                };
                SyntaxTerm::CharRef(target)
            }
            ValueRequirement::ConstructOpener(op) => {
                let Some(target) = CharTarget::from_u128(op.to_u128()) else {
                    return Ok(None);
                };
                SyntaxTerm::CharRef(target)
            }
        };
        let start = nav.cursor;
        let Some((_wrapper_tok, after_wrapper)) =
            nav.read_token_or_binary_at(start)?
        else {
            return Ok(None);
        };
        let Ok(mstr_len) = u64::try_from(mstr.len()) else {
            return Ok(None);
        };
        let Some((_, list_end)) = nav.enter_list_body_after_header(
            after_wrapper,
            mstr_len,
            &mut ctx,
        )?
        else {
            return Ok(None);
        };

        while nav.cursor < list_end {
            let elem_start = nav.cursor;
            let Some((tok, after_tok)) =
                nav.read_token_or_binary_at(elem_start)?
            else {
                break;
            };
            if tok.fills_role_with(DcRole::ListElementSeparator, resolver) {
                nav.cursor = after_tok;
                continue;
            }
            let mut cand_ctx = ctx.clone();
            let cand_ok = nav.eval_term_single(&target_term, &mut cand_ctx)?;
            if cand_ok && !cand_ctx.has_errors && nav.cursor > elem_start {
                let cand_span = DcByteSpan::new(elem_start, nav.cursor);
                let cand_tokens = nav.read_tokens_in_span(cand_span)?;
                let mut cand_mstr = DcMstring::new();
                for t in cand_tokens {
                    cand_mstr.push_char(DcChar::from_u128(t));
                }
                return Ok(Some(DcEvaluatedValue::Document(cand_mstr)));
            }
            nav.cursor = elem_start;
            if let Ok(Some(stub)) =
                nav.next_sibling_stub_with_resolver(&ctx.policy, resolver)
            {
                if stub.outer_span.end > elem_start {
                    nav.cursor = stub.outer_span.end;
                } else {
                    break;
                }
            } else {
                let val_term = SyntaxTerm::NamedConstruct {
                    name: "value".to_owned(),
                    subtype: None,
                    capture_var: None,
                };
                if !nav.eval_term_single(&val_term, &mut ctx)?
                    || nav.cursor <= elem_start
                {
                    break;
                }
            }
        }
    }
    Ok(None)
}

fn eval_stream_splice_impl(
    call_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<crate::converters::wasm::SharedWasmTaskQuota>,
) -> Result<Option<Vec<DcChar>>> {
    let Some(first) = call_tokens.first() else {
        return Ok(None);
    };
    if first.fills_role_with(DcRole::ResolveToPin, resolver) {
        let (pinned_res, operand_tokens) = split_resolve_to_pin_operands(
            call_tokens,
            resolver,
            shared_quota.clone(),
        )?;
        if let Some(spliced) = eval_stream_splice_impl(
            &operand_tokens,
            pinned_res.as_ref(),
            shared_quota.clone(),
        )? {
            return Ok(Some(spliced));
        }
        if let Some(DcEvaluatedValue::Document(doc)) =
            eval_expression_for_requirement_impl(
                &operand_tokens,
                &ValueRequirement::NamedConstruct {
                    name: "value",
                    subtype: None,
                },
                pinned_res.as_ref(),
                shared_quota,
            )?
        {
            return Ok(Some(doc.to_dc_string()?.chars().collect()));
        }
        if tokens_match_named_construct_with_resolver(
            &operand_tokens,
            "value",
            pinned_res.as_ref(),
        )? || tokens_match_named_construct_with_resolver(
            &operand_tokens,
            "atom_dc",
            pinned_res.as_ref(),
        )? {
            return Ok(Some(operand_tokens));
        }
        bail!(
            "ResolveToPin target operand did not match [value] or [atom_dc] under pinned System graph snapshot"
        );
    }
    if first.fills_role_with(DcRole::ConvertDcStringToWasm, resolver) {
        let wasm_doc = eval_convert_dc_string_to_wasm(
            call_tokens,
            resolver,
            shared_quota,
        )?;
        let dc_str = wasm_doc.to_dc_string()?;
        return Ok(Some(dc_str.chars().collect()));
    }
    let wasm_definition =
        resolver.resolve_wasm_definition_tokens(first.to_u128());
    if first.fills_role_with(DcRole::LangSay, resolver)
        && wasm_definition.is_none()
    {
        let parameter = call_tokens
            .get(1)
            .context("lang.say is missing its parameter")?;
        ensure!(
            parameter.fills_role_with(DcRole::BeginParameter, resolver),
            "lang.say requires a parameter container"
        );
        let mut argument = DcMstring::new();
        for token in call_tokens.iter().skip(2) {
            argument.push_char(*token);
        }
        let policy = DcProjectionPolicy::strict();
        let mut navigator = DcDocumentNavigator::from_mstr(&argument);
        let stub = navigator
            .next_sibling_stub_with_resolver(&policy, resolver)?
            .context("lang.say is missing its string argument")?;
        let literal = navigator.read_span_as_mstring(stub.outer_span)?;
        ensure!(
            navigator
                .read_next_token()?
                .is_some_and(|token| token
                    .fills_role_with(DcRole::EndParameter, resolver)),
            "lang.say requires exactly one string argument"
        );
        ensure!(
            navigator.read_next_token()?.is_none(),
            "Unexpected tokens after lang.say parameter"
        );
        let mut literal_navigator = DcDocumentNavigator::from_mstr(&literal);
        let checkpoint = literal_navigator.save_checkpoint();
        let mut context = SyntaxEvalContext::new(resolver, None);
        ensure!(
            literal_navigator.eval_term_single(
                &SyntaxTerm::NamedConstruct {
                    name: "string".to_owned(),
                    subtype: None,
                    capture_var: None,
                },
                &mut context,
            )? && !context.has_errors
                && literal_navigator.position()
                    == u64::try_from(literal.len())?,
            "lang.say requires a string literal"
        );
        literal_navigator.restore_checkpoint(checkpoint);
        let mut arena = crate::DcSyntaxArena::new();
        literal_navigator.parse_document_into_arena_with_resolver(
            &mut arena, &policy, resolver,
        )?;
        let root =
            *arena.roots().first().context("Missing lang.say literal")?;
        let (_, output) = arena
            .decode_literal_with_resolver(root, resolver)
            .context("lang.say argument is not a literal string")?;
        let mut chars: Vec<DcChar> = output.to_dc_string()?.chars().collect();
        let line_feed = DcChar::from('\n');
        if !chars.last().is_some_and(|token| {
            resolver.is_equivalent_to(token.to_u128(), line_feed.to_u128())
        }) {
            chars.push(line_feed);
        }
        return Ok(Some(chars));
    }
    if let Some(wasm_shorthands) = wasm_definition {
        let prof_start =
            crate::converters::wasm::is_dc_routine_profiling_enabled()
                .then(std::time::Instant::now);
        let before_insns = if prof_start.is_some() {
            shared_quota
                .as_ref()
                .and_then(|q| q.snapshot().ok())
                .map(|s| s.total_instructions_executed)
        } else {
            None
        };
        let doc =
                crate::converters::wasm::run_graph_wasm_tokens_on_dc_slice_with_quota(
                    wasm_shorthands,
                    call_tokens,
                    resolver,
                    shared_quota.clone(),
                )?;
        let dc_str = doc.to_dc_string()?;
        let out_chars: Vec<DcChar> = dc_str.chars().collect();
        if let Some(t0) = prof_start {
            // Reason for fallback: un-metered calls without a SharedWasmTaskQuota report 0 tracked task instructions.
            let used_insns = before_insns
                .and_then(|b| {
                    shared_quota.as_ref().and_then(|q| q.snapshot().ok()).map(
                        |a| a.total_instructions_executed.saturating_sub(b),
                    )
                })
                .unwrap_or(0);
            let most_recent = resolver.seed_graph().and_then(
                    ctb_formats_dcdata::seed_graph::SeedGraphIndex::system_block_most_recent_node_id,
                );
            crate::converters::wasm::record_dc_routine_invocation_profile(
                *first,
                most_recent,
                call_tokens,
                &out_chars,
                t0.elapsed().as_nanos(),
                used_insns,
            );
        }
        return Ok(Some(out_chars));
    }
    Ok(None)
}

/// Checkpoint holding cursor and spliced token slice state for backtracking in [`DcDocumentNavigator`].
#[derive(Debug, Clone, Copy)]
pub struct NavigatorCheckpoint {
    /// Byte offset cursor in the backend stream.
    pub cursor: u64,
    /// Active span for the current container level.
    pub active_span: DcByteSpan,
    /// Start index of the active spliced token slice in `spliced_buf`.
    pub spliced_head: usize,
    /// End index (exclusive) of the active spliced token slice in `spliced_buf`.
    pub spliced_end: usize,
}

impl NavigatorCheckpoint {
    /// Returns the number of active spliced tokens in this checkpoint.
    #[must_use]
    pub const fn spliced_len(&self) -> usize {
        self.spliced_end.saturating_sub(self.spliced_head)
    }
}

/// Execution context for evaluating [`SyntaxPattern`] rules directly over a [`DcDocumentNavigator`].
#[derive(Clone)]
pub struct SyntaxEvalContext<'r> {
    /// Syntax rule and named-type resolver.
    pub resolver: &'r dyn SyntaxRuleResolver,
    /// Defining character token (`~`) when evaluating a character's own syntax rule.
    pub self_dc: Option<u128>,
    /// Current recursion depth.
    pub depth: usize,
    /// Maximum allowed recursion depth.
    pub max_depth: usize,
    /// Call stack for cycle detection.
    pub call_stack: Vec<String>,
    /// When true, matching a container via `RuleRef` recursively validates its interior children.
    pub validate_interiors: bool,
    /// Syntax diagnostics recorded during evaluation.
    pub diagnostics: Vec<SyntaxDiagnostic>,
    /// True if any framing or constraint error occurred during evaluation.
    pub has_errors: bool,
    /// Optional expression evaluator for dynamic/Scheme/Lisp-like expression resolution.
    pub evaluator: Option<Arc<dyn DcExpressionEvaluator>>,
    /// Captured integer variables bound via `-> $var` during rule evaluation.
    pub captured_numbers: std::collections::HashMap<String, malachite::Integer>,
    /// True when evaluating a subtype pattern over an already-unescaped literal payload.
    pub unescaped_literal_payload: bool,
    pub(super) policy: DcProjectionPolicy,
}

impl<'r> SyntaxEvalContext<'r> {
    /// Creates a new syntax evaluation context with default recursion bounds.
    #[must_use]
    pub fn new(
        resolver: &'r dyn SyntaxRuleResolver,
        self_dc: Option<u128>,
    ) -> Self {
        Self {
            resolver,
            self_dc,
            depth: 0,
            max_depth: MAX_SYNTAX_EXPANSION_DEPTH,
            call_stack: Vec::new(),
            validate_interiors: false,
            diagnostics: Vec::new(),
            has_errors: false,
            evaluator: None,
            captured_numbers: std::collections::HashMap::new(),
            unescaped_literal_payload: false,
            policy: DcProjectionPolicy::strict(),
        }
    }

    /// Configures the context's [`SharedQuotaDcExpressionEvaluator`] with explicit
    /// [`crate::DcWasmResourceLimits`] shared across all WASM helper evaluations in this context.
    #[must_use]
    pub fn with_wasm_resource_limits(
        mut self,
        limits: crate::DcWasmResourceLimits,
    ) -> Self {
        self.evaluator = Some(Arc::new(
            SharedQuotaDcExpressionEvaluator::with_resource_limits(limits),
        ));
        self
    }

    /// Returns true if `token` fills `role` under the context resolver.
    #[must_use]
    pub fn token_fills_role(&self, token: u128, role: DcRole) -> bool {
        self.resolver.token_fills_role(token, role)
    }

    fn save_checkpoint(&self) -> EvalContextCheckpoint {
        EvalContextCheckpoint {
            self_dc: self.self_dc,
            depth: self.depth,
            call_stack_len: self.call_stack.len(),
            diagnostics_len: self.diagnostics.len(),
            has_errors: self.has_errors,
            unescaped_literal_payload: self.unescaped_literal_payload,
            captured_numbers: (!self.captured_numbers.is_empty())
                .then(|| self.captured_numbers.clone()),
        }
    }

    fn restore_checkpoint(&mut self, saved: &EvalContextCheckpoint) {
        self.self_dc = saved.self_dc;
        self.depth = saved.depth;
        self.call_stack.truncate(saved.call_stack_len);
        self.diagnostics.truncate(saved.diagnostics_len);
        self.has_errors = saved.has_errors;
        self.unescaped_literal_payload = saved.unescaped_literal_payload;
        if let Some(ref nums) = saved.captured_numbers {
            self.captured_numbers.clone_from(nums);
        } else if !self.captured_numbers.is_empty() {
            self.captured_numbers.clear();
        }
    }
}

#[derive(Clone)]
struct EvalContextCheckpoint {
    self_dc: Option<u128>,
    depth: usize,
    call_stack_len: usize,
    diagnostics_len: usize,
    has_errors: bool,
    unescaped_literal_payload: bool,
    captured_numbers:
        Option<std::collections::HashMap<String, malachite::Integer>>,
}

enum EvalInit<'p> {
    Pattern(&'p SyntaxPattern),
    Tokens(&'p [ctb_storage_minimal::shorthand::DcShorthand]),
    Sequence(&'p [SyntaxElement]),
}
