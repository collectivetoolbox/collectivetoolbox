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

//! [`DcProjectionContext`] arena projection, transparent/equivalent unwrapping, and key-value extraction.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Execution context for projecting typed values from parsed syntax nodes in a [`DcSyntaxArena`].
pub struct DcProjectionContext<'a, 'ctx> {
    /// Borrowed syntax arena containing all parsed CST nodes for the document or frame.
    pub arena: &'a DcSyntaxArena<'a>,
    /// Active policy dictating diagnostics, strictness, and error recovery actions.
    pub policy: &'ctx DcProjectionPolicy,
    /// Optional enclosing document context for lexical identifier resolution.
    pub shared_context: Option<&'ctx SharedValueContext>,
    /// Document-local lexical scope tracking scoped definitions (`Dc 541..542`).
    pub reference_scope: SharedValueContext,
    /// Accumulated field annotations produced during projection.
    pub annotations: Vec<DcFieldAnnotation>,
    /// Flag indicating whether field annotations should be recorded.
    pub annotating: bool,
    /// Current record nesting depth.
    pub record_depth: usize,
    /// Current non-record container projection nesting depth.
    pub container_depth: usize,
    /// Current stream or node byte offset for diagnostics.
    pub current_position: u64,
    diagnostics: Vec<ctb_formats_dcdata::syntax::SyntaxDiagnostic>,
    /// Optional stream-backed resolver for `DeferredStream` binary payloads.
    pub binary_resolver: Option<&'ctx mut dyn DcBinaryResolver>,
    /// Optional syntax rule resolver overlay for character classification and equivalence.
    pub resolver: Option<&'a dyn SyntaxRuleResolver>,
    /// Optional expression evaluator for dynamic/Scheme/Lisp-like expression resolution.
    pub evaluator: Option<&'a dyn DcExpressionEvaluator>,
}

impl fmt::Debug for DcProjectionContext<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DcProjectionContext")
            .field("arena", &self.arena)
            .field("policy", &self.policy)
            .field("shared_context", &self.shared_context)
            .field("reference_scope", &self.reference_scope)
            .field("annotations", &self.annotations)
            .field("annotating", &self.annotating)
            .field("record_depth", &self.record_depth)
            .field("current_position", &self.current_position)
            .field("diagnostics", &self.diagnostics)
            .field("has_binary_resolver", &self.binary_resolver.is_some())
            .field("has_resolver", &self.resolver.is_some())
            .field("has_evaluator", &self.evaluator.is_some())
            .finish()
    }
}

impl<'a, 'ctx> DcProjectionContext<'a, 'ctx> {
    /// Creates a new projection context over the given arena and policy.
    #[must_use]
    pub fn new(
        arena: &'a DcSyntaxArena<'a>,
        policy: &'ctx DcProjectionPolicy,
    ) -> Self {
        Self::with_all_resolvers(arena, policy, None, None, None, None)
    }

    /// Returns the active syntax rule resolver.
    #[must_use]
    pub fn resolver(&self) -> &dyn SyntaxRuleResolver {
        if let Some(r) = self.resolver {
            r
        } else {
            default_syntax_resolver().as_ref()
        }
    }

    /// Returns the active expression evaluator, if configured.
    #[must_use]
    pub fn evaluator(&self) -> Option<&dyn DcExpressionEvaluator> {
        self.evaluator
    }

    /// Sets a custom syntax rule resolver on this projection context.
    #[must_use]
    pub fn with_syntax_resolver(
        mut self,
        resolver: &'a dyn SyntaxRuleResolver,
    ) -> Self {
        self.resolver = Some(resolver);
        self
    }

    /// Sets an expression evaluator on this projection context.
    #[must_use]
    pub fn with_evaluator(
        mut self,
        evaluator: &'a dyn DcExpressionEvaluator,
    ) -> Self {
        self.evaluator = Some(evaluator);
        self
    }

    /// Sets a custom syntax rule resolver on this context in-place.
    pub fn set_syntax_resolver(
        &mut self,
        resolver: &'a dyn SyntaxRuleResolver,
    ) {
        self.resolver = Some(resolver);
    }

    /// Sets an expression evaluator on this context in-place.
    pub fn set_evaluator(&mut self, evaluator: &'a dyn DcExpressionEvaluator) {
        self.evaluator = Some(evaluator);
    }

    /// Returns the canonical token representation for `token`.
    #[must_use]
    pub fn canonical_token(&self, token: DcChar) -> DcChar {
        DcChar::from_u128(self.resolver().canonical_token(token.to_u128()))
    }

    /// Returns true if two tokens are identical or declared logically equivalent.
    #[must_use]
    pub fn tokens_equivalent(
        &self,
        a: impl Into<u128>,
        b: impl Into<u128>,
    ) -> bool {
        let a_val = a.into();
        let b_val = b.into();
        a_val == b_val || self.resolver().is_equivalent_to(a_val, b_val)
    }

    /// Returns true if `token` is identical or declared logically equivalent to any
    /// candidate in `candidates`.
    #[must_use]
    pub fn any_token_equivalent(
        &self,
        token: impl Into<u128>,
        candidates: &[u128],
    ) -> bool {
        let tok = token.into();
        for &cand in candidates {
            if tok == cand || self.resolver().is_equivalent_to(tok, cand) {
                return true;
            }
        }
        false
    }

    /// Returns true if `token` fills `role`.
    #[must_use]
    pub fn token_fills_role(
        &self,
        token: impl Into<u128>,
        role: DcRole,
    ) -> bool {
        self.resolver().token_fills_role(token.into(), role)
    }

    /// Creates a new projection context with an optional enclosing shared context.
    #[must_use]
    pub fn with_shared_context(
        arena: &'a DcSyntaxArena<'a>,
        policy: &'ctx DcProjectionPolicy,
        shared_context: Option<&'ctx SharedValueContext>,
    ) -> Self {
        Self::with_shared_context_and_resolver(
            arena,
            policy,
            shared_context,
            None,
        )
    }

    /// Creates a new projection context with an optional shared context and binary resolver.
    #[must_use]
    pub fn with_shared_context_and_resolver(
        arena: &'a DcSyntaxArena<'a>,
        policy: &'ctx DcProjectionPolicy,
        shared_context: Option<&'ctx SharedValueContext>,
        binary_resolver: Option<&'ctx mut dyn DcBinaryResolver>,
    ) -> Self {
        Self::with_all_resolvers(
            arena,
            policy,
            shared_context,
            binary_resolver,
            None,
            None,
        )
    }

    /// Creates a new projection context with full shared context, binary resolver,
    /// syntax rule resolver, and optional expression evaluator.
    #[must_use]
    pub fn with_all_resolvers(
        arena: &'a DcSyntaxArena<'a>,
        policy: &'ctx DcProjectionPolicy,
        shared_context: Option<&'ctx SharedValueContext>,
        binary_resolver: Option<&'ctx mut dyn DcBinaryResolver>,
        resolver: Option<&'a dyn SyntaxRuleResolver>,
        evaluator: Option<&'a dyn DcExpressionEvaluator>,
    ) -> Self {
        Self {
            arena,
            policy,
            shared_context,
            reference_scope: SharedValueContext::default(),
            annotations: Vec::new(),
            annotating: false,
            record_depth: 0,
            container_depth: 0,
            current_position: 0,
            diagnostics: Vec::new(),
            binary_resolver,
            resolver,
            evaluator,
        }
    }

    /// Creates a projection context inheriting the resolver and evaluator from a [`crate::navigator::SyntaxEvalContext`].
    #[must_use]
    pub fn from_eval_context(
        arena: &'a DcSyntaxArena<'a>,
        eval_ctx: &'a crate::navigator::SyntaxEvalContext<'a>,
        policy: &'ctx DcProjectionPolicy,
    ) -> Self {
        Self::with_all_resolvers(
            arena,
            policy,
            None,
            None,
            Some(eval_ctx.resolver),
            eval_ctx.evaluator.as_deref(),
        )
    }

    /// Materializes a [`crate::navigator::BinaryPayloadRef`] using the attached
    /// [`DcBinaryResolver`] if available, or from in-memory bytes otherwise.
    ///
    /// # Errors
    /// Returns an error if the payload is `DeferredStream` without a resolver,
    /// or if reading/checksum verification fails.
    pub fn materialize_binary(
        &mut self,
        payload: &crate::navigator::BinaryPayloadRef<'a>,
    ) -> Result<Cow<'a, [u8]>> {
        if let Some(resolver) = self.binary_resolver.as_deref_mut() {
            resolver.materialize_binary(payload)
        } else {
            payload.materialize_bytes()
        }
    }

    /// Returns a reference to the syntax node corresponding to `id`.
    ///
    /// # Errors
    /// Returns an error if `id` is not present in the arena.
    pub fn node(
        &self,
        id: NodeId,
    ) -> Result<&'a crate::navigator::DcSyntaxNode<'a>> {
        self.arena
            .get(id)
            .context("NodeId not found in DcSyntaxArena")
    }

    /// Reports parsed nodes left over after typed projection.
    ///
    /// # Errors
    /// Returns an error for missing nodes or if the policy rejects leftovers.
    pub fn handle_remaining_nodes(&mut self, nodes: &[NodeId]) -> Result<()> {
        for &node_id in nodes {
            let node = self.node(node_id)?;
            self.current_position = node.span.start;
            self.handle_unconsumed_or_incomplete(
                &[format!("Unconsumed Dc node: {:?}", node.kind)],
                &[],
            )?;
        }
        Ok(())
    }

    /// Skips a leading `Dc 641 "Global graph system block most recent node ID at time of document creation"`
    /// or `Dc 340 "Begin execution environment description"` document header node when present before the payload root(s).
    #[must_use]
    pub fn strip_leading_document_most_recent_root<'r>(
        &self,
        roots: &'r [NodeId],
    ) -> &'r [NodeId] {
        if roots.len() > 1
            && let Some(&first_id) = roots.first()
            && let Ok(first_node) = self.node(first_id)
            && (matches!(
                &first_node.kind,
                DcSyntaxKind::Tagged { tag, .. }
                    if self.tokens_equivalent(
                        *tag,
                        ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                    )
            ) || matches!(
                &first_node.kind,
                DcSyntaxKind::Container { opener, .. }
                    if self.tokens_equivalent(
                        *opener,
                        ctb_formats_dcdata::dc::DC_BEGIN_ENVIRONMENT_DESCRIPTION,
                    ) || self.tokens_equivalent(
                        *opener,
                        ctb_formats_dcdata::dc::DC_BEGIN_PIN_DESCRIPTION,
                    )
            ))
            && let Some(tail) = roots.get(1..)
        {
            return tail;
        }
        roots
    }

    /// Returns anomalies retained during projection, including quiet recovery.
    #[must_use]
    pub fn diagnostics(
        &self,
    ) -> &[ctb_formats_dcdata::syntax::SyntaxDiagnostic] {
        &self.diagnostics
    }

    /// Records a projection anomaly and applies the caller's chosen action.
    ///
    /// # Errors
    /// Returns an error when the action rejects the anomaly.
    pub fn handle_diagnostic(
        &mut self,
        action: crate::DiagnosticAction,
        message: impl Into<String>,
    ) -> Result<()> {
        let message = message.into();
        self.diagnostics
            .push(ctb_formats_dcdata::syntax::SyntaxDiagnostic {
                message: message.clone(),
                token_offset: self.current_position,
                is_error: action == crate::DiagnosticAction::Error,
            });
        self.policy.handle(action, message)
    }

    /// Checks for unconsumed Dc elements or missing required fields after decoding
    /// a container or document, consulting the projection policy in a single place.
    ///
    /// # Errors
    /// Returns an error if the active policy rejects unconsumed elements or missing fields.
    pub fn handle_unconsumed_or_incomplete(
        &mut self,
        unconsumed_descriptions: &[String],
        missing_fields: &[&'static str],
    ) -> Result<()> {
        for desc in unconsumed_descriptions {
            self.handle_diagnostic(self.policy.unknown_field, desc.as_str())?;
        }
        for field in missing_fields {
            self.handle_diagnostic(
                self.policy.missing_required_field,
                format!("Missing required field `{field}`"),
            )?;
        }
        Ok(())
    }

    #[doc(hidden)]
    pub fn enter_record(&mut self) {
        self.record_depth = self.record_depth.saturating_add(1);
    }

    #[doc(hidden)]
    pub fn leave_record(&mut self) {
        self.record_depth = self.record_depth.saturating_sub(1);
    }

    /// Executes `f` while tracking projection recursion depth against `policy.max_depth`.
    pub fn with_projection_depth<R>(
        &mut self,
        node_id: NodeId,
        f: impl FnOnce(&mut Self) -> Result<R>,
    ) -> Result<R> {
        let total_depth =
            self.record_depth.saturating_add(self.container_depth);
        if total_depth >= self.policy.max_depth {
            if let Ok(node) = self.node(node_id) {
                self.current_position = node.span.start;
            }
            let msg = format!(
                "Projection nesting depth exceeds maximum limit ({}) at offset {}",
                self.policy.max_depth, self.current_position
            );
            self.handle_diagnostic(
                self.policy.depth_limit_exceeded,
                msg.clone(),
            )?;
            bail!("{msg}");
        }
        self.container_depth = self.container_depth.saturating_add(1);
        let res = f(self);
        self.container_depth = self.container_depth.saturating_sub(1);
        res
    }

    #[doc(hidden)]
    pub fn annotate_field(
        &mut self,
        owner: &'static str,
        field: &'static str,
        span: Range<usize>,
    ) {
        if self.annotating {
            self.annotations.push(DcFieldAnnotation::new(
                owner,
                field,
                span,
                self.record_depth,
            ));
        }
    }

    #[doc(hidden)]
    pub fn annotate_node_field(
        &mut self,
        owner: &'static str,
        field: &'static str,
        node_id: NodeId,
    ) {
        if self.annotating {
            if let Ok(node) = self.node(node_id) {
                if let Ok(range) = node.span.to_usize_range() {
                    self.annotate_field(owner, field, range);
                }
            }
        }
    }

    #[doc(hidden)]
    pub fn annotate_map_field(
        &mut self,
        owner: &'static str,
        field: &'static str,
        span: Range<usize>,
        encoding: crate::DcKvMapEncoding,
    ) {
        if self.annotating {
            self.annotations.push(
                DcFieldAnnotation::new(owner, field, span, self.record_depth)
                    .with_map_encoding(encoding),
            );
        }
    }

    #[doc(hidden)]
    pub fn annotate_node_map_field(
        &mut self,
        owner: &'static str,
        field: &'static str,
        node_id: NodeId,
        encoding: crate::DcKvMapEncoding,
    ) {
        if self.annotating {
            if let Ok(node) = self.node(node_id) {
                if let Ok(range) = node.span.to_usize_range() {
                    self.annotate_map_field(owner, field, range, encoding);
                }
            }
        }
    }

    /// Resolves a shared reference name against the local or outer shared context.
    pub fn resolve_shared<T: std::any::Any + Send + Sync>(
        &self,
        binding: impl Into<crate::DcMstring>,
    ) -> Result<Arc<T>> {
        let binding = binding.into();
        if self.reference_scope.contains(&binding) {
            return self.reference_scope.resolve(binding);
        }
        self.shared_context
            .context("Shared reference requires a document context")?
            .resolve(binding)
    }

    /// Enters a local lexical scope (`Dc 541`).
    pub fn enter_reference_scope(&mut self) {
        self.reference_scope.enter_scope();
    }

    /// Exits a local lexical scope (`Dc 542`).
    pub fn exit_reference_scope(&mut self) -> Result<()> {
        self.reference_scope.exit_scope()
    }

    /// Decodes an assignment declaration (`Dc 269`) and registers it in the local reference scope.
    pub fn decode_declaration<
        T: std::any::Any + Send + Sync + DcMixedDecode + 'static,
    >(
        &mut self,
        node_id: NodeId,
    ) -> Result<Arc<T>> {
        if let Some((ident_mstr, value)) = self
            .arena
            .decode_assignment_with_resolver(node_id, self.resolver())
        {
            let decoded = T::decode_dc_node(self, value)?;
            let arc = Arc::new(decoded);
            self.reference_scope.insert(ident_mstr, Arc::clone(&arc))?;
            Ok(arc)
        } else {
            let node = self.node(node_id)?;
            bail!(
                "Expected assignment declaration (Dc 269), found {:?}",
                node.kind
            )
        }
    }

    /// Returns true if `token` represents a full or partial alternative-representation wrapper.
    #[must_use]
    pub fn is_representation_set_token(&self, token: u128) -> bool {
        self.resolver().is_representation_set(token)
            || self.token_fills_role(
                DcChar::from_u128(token),
                DcRole::EquivalentRepresentations,
            )
            || self.token_fills_role(
                DcChar::from_u128(token),
                DcRole::PartiallyEquivalentRepresentations,
            )
    }

    /// Returns true if `node` is an alternative-representation container or tagged construct.
    #[must_use]
    pub fn is_representation_set_node(
        &self,
        node: &crate::navigator::DcSyntaxNode<'_>,
    ) -> bool {
        node.semantic_token()
            .is_some_and(|token| self.is_representation_set_token(token))
    }

    /// Finds an assignment declaration (`ident = value` or `lang.assign(ident, value)`) in the arena
    /// by its identifier name, searching in reverse document order.
    #[must_use]
    pub fn find_bound_assignment(
        &self,
        name: &crate::DcMstr,
    ) -> Option<NodeId> {
        let last_idx = self.arena.nodes().len().checked_sub(1)?;
        self.find_bound_assignment_at(name, NodeId(last_idx))
    }

    /// Finds an assignment declaration (`ident = value` or `lang.assign(ident, value)`) visible
    /// at `at_node_id`, honoring `Dc 541 "Enter identifier scope"` .. `Dc 542 "Exit identifier scope"`
    /// lexical scope boundaries and reverse-chronological shadowing prior to `at_node_id`.
    #[must_use]
    pub fn find_bound_assignment_at(
        &self,
        name: &crate::DcMstr,
        at_node_id: NodeId,
    ) -> Option<NodeId> {
        let resolver = self.resolver();
        let ref_span = self.arena.get(at_node_id)?.span;
        let nodes = self.arena.nodes();

        let is_in_scope_for_ref = |assign_idx: usize| -> bool {
            let Some(assign_node) = nodes.get(assign_idx) else {
                return false;
            };
            let assign_span = assign_node.span;
            for scope_node in nodes {
                if let DcSyntaxKind::Container { opener, .. } = &scope_node.kind
                    && self
                        .token_fills_role(*opener, DcRole::EnterIdentifierScope)
                {
                    let scope_span = scope_node.span;
                    let encloses_assign = scope_span.start <= assign_span.start
                        && assign_span.end <= scope_span.end;
                    if encloses_assign {
                        let encloses_ref = scope_span.start <= ref_span.start
                            && ref_span.end <= scope_span.end;
                        if !encloses_ref {
                            return false;
                        }
                    }
                }
            }
            true
        };

        let upper_preceding = at_node_id.0.min(nodes.len().saturating_sub(1));
        for idx in (0..=upper_preceding).rev() {
            if !is_in_scope_for_ref(idx) {
                continue;
            }
            if let Some((ident, value)) = self
                .arena
                .decode_assignment_with_resolver(NodeId(idx), resolver)
            {
                let ident_mstr: &crate::DcMstr = ident.as_ref();
                if ident_mstr == name {
                    return Some(value);
                }
            }
        }

        for idx in (upper_preceding.saturating_add(1)..nodes.len()).rev() {
            if !is_in_scope_for_ref(idx) {
                continue;
            }
            if let Some((ident, value)) = self
                .arena
                .decode_assignment_with_resolver(NodeId(idx), resolver)
            {
                let ident_mstr: &crate::DcMstr = ident.as_ref();
                if ident_mstr == name {
                    return Some(value);
                }
            }
        }
        None
    }

    /// Resolves a bound or named reference to its value's CST `NodeId` if possible.
    pub fn resolve_expression_node(
        &self,
        node_id: NodeId,
    ) -> Result<Option<NodeId>> {
        if let Some(ident_name) = self.unwrap_bound_reference(node_id)? {
            if let Some(assigned_id) =
                self.find_bound_assignment_at(&ident_name, node_id)
            {
                return Ok(Some(assigned_id));
            }
        }
        Ok(None)
    }

    /// Resolves an expression node to its target `NodeId`, or returns `node_id` unchanged.
    pub fn resolve_expression_or_self(
        &self,
        node_id: NodeId,
    ) -> Result<NodeId> {
        if let Some(resolved) = self.resolve_expression_node(node_id)? {
            if resolved != node_id {
                return Ok(resolved);
            }
        }
        Ok(node_id)
    }

    fn collect_transparent_candidates(
        &self,
        node_id: NodeId,
        unwrap_optional: bool,
        visited: &mut Vec<NodeId>,
        out: &mut Vec<NodeId>,
    ) -> Result<()> {
        if visited.contains(&node_id) {
            bail!(
                "Cycle detected while unwrapping transparent Dc wrappers at {node_id:?}"
            );
        }
        visited.push(node_id);
        let node = self.node(node_id)?;
        if self.is_representation_set_node(node) {
            let raw_children = match &node.kind {
                DcSyntaxKind::Container { children, .. } => children.as_slice(),
                DcSyntaxKind::Tagged { args, .. } => {
                    if let Some(&first_arg) = args.first() {
                        let arg_node = self.node(first_arg)?;
                        if arg_node
                            .is_structural_container_with(self.resolver())
                            && let DcSyntaxKind::Container { children, .. } =
                                &arg_node.kind
                        {
                            children.as_slice()
                        } else {
                            args.as_slice()
                        }
                    } else {
                        &[]
                    }
                }
                _ => &[],
            };
            let mut found_any = false;
            for &child_id in raw_children {
                let child = self.node(child_id)?;
                if let DcSyntaxKind::Atom(ch) = child.kind {
                    if self.token_fills_role(ch, DcRole::TypeAny)
                        || self
                            .token_fills_role(ch, DcRole::ListElementSeparator)
                        || self
                            .resolver()
                            .is_representation_header_or_separator(ch.to_u128())
                    {
                        continue;
                    }
                }
                found_any = true;
                self.collect_transparent_candidates(
                    child_id,
                    unwrap_optional,
                    visited,
                    out,
                )?;
            }
            visited.pop();
            ensure!(found_any, "Empty equivalent representations list");
            return Ok(());
        }

        if unwrap_optional
            && let Some((head, children)) = node.head_and_children()
            && self.token_fills_role(head, DcRole::OptionalPresent)
        {
            let inner_id = *children
                .first()
                .context("Empty optional construct (Dc 315)")?;
            let res = self.collect_transparent_candidates(
                inner_id,
                unwrap_optional,
                visited,
                out,
            );
            visited.pop();
            return res;
        }

        if let Some(resolved) = self.resolve_expression_node(node_id)? {
            if resolved != node_id {
                let res = self.collect_transparent_candidates(
                    resolved,
                    unwrap_optional,
                    visited,
                    out,
                );
                visited.pop();
                return res;
            }
        }

        out.push(node_id);
        visited.pop();
        Ok(())
    }

    /// Extracts all concrete candidate node IDs after unwrapping optional (`Dc 315`),
    /// expression (`Dc 540`, `Dc 276`, `Dc 279`), and equivalent/partially-equivalent
    /// (`Dc 397`, `Dc 538`) wrappers.
    pub fn transparent_candidates(
        &self,
        node_id: NodeId,
    ) -> Result<Vec<NodeId>> {
        let mut visited = Vec::new();
        let mut out = Vec::new();
        self.collect_transparent_candidates(
            node_id,
            true,
            &mut visited,
            &mut out,
        )?;
        ensure!(!out.is_empty(), "Empty equivalent representations list");
        Ok(out)
    }

    /// Extracts all candidate representation node IDs from an equivalent or partially
    /// equivalent representations container (`Dc 397` or `Dc 398`), filtering out
    /// type headers and list element separators.
    ///
    /// If `node_id` is not an equivalent representation set, returns a single-element
    /// vector containing `node_id`.
    pub fn equivalent_candidates(
        &self,
        node_id: NodeId,
    ) -> Result<Vec<NodeId>> {
        let mut visited = Vec::new();
        let mut out = Vec::new();
        self.collect_transparent_candidates(
            node_id,
            false,
            &mut visited,
            &mut out,
        )?;
        ensure!(!out.is_empty(), "Empty equivalent representations list");
        Ok(out)
    }

    /// Unwraps equivalent representation containers (`Dc 397` or `Dc 398`) to a child
    /// matching the predicate, or the first valid candidate if none or no predicate given.
    pub fn unwrap_equivalent_matching<F>(
        &self,
        node_id: NodeId,
        mut predicate: F,
    ) -> Result<NodeId>
    where
        F: FnMut(NodeId) -> bool,
    {
        let candidates = self.equivalent_candidates(node_id)?;
        for &cand_id in &candidates {
            if predicate(cand_id)
                || self.unwrap_transparent(cand_id).is_ok_and(|unwrapped| {
                    unwrapped != cand_id && predicate(unwrapped)
                })
            {
                return Ok(cand_id);
            }
        }
        candidates
            .first()
            .copied()
            .context("Empty equivalent representations list")
    }

    /// Unwraps equivalent representation containers (`Dc 397` or `Dc 398`) or expression
    /// nodes (`Dc 540`, `Dc 276`, `Dc 279`) to their primary child.
    pub fn unwrap_equivalent_or_self(&self, node_id: NodeId) -> Result<NodeId> {
        let candidates = self.equivalent_candidates(node_id)?;
        candidates
            .first()
            .copied()
            .context("Empty equivalent representations list")
    }

    pub(super) fn decode_candidates<T, F>(
        &mut self,
        candidates: &[NodeId],
        mut decode_fn: F,
    ) -> Result<T>
    where
        F: FnMut(&mut Self, NodeId) -> Result<T>,
    {
        if candidates.is_empty() {
            bail!("Empty equivalent representations candidate set");
        }
        if let [single] = candidates {
            return decode_fn(self, *single);
        }
        let mut first_recovered: Option<(
            T,
            Vec<ctb_formats_dcdata::syntax::SyntaxDiagnostic>,
            Vec<DcFieldAnnotation>,
            u64,
        )> = None;
        let mut last_err = None;
        for &cand_id in candidates {
            let saved_diag_len = self.diagnostics.len();
            let saved_ann_len = self.annotations.len();
            let saved_pos = self.current_position;
            match decode_fn(self, cand_id) {
                Ok(val) if self.diagnostics.len() == saved_diag_len => {
                    return Ok(val);
                }
                Ok(val) => {
                    if first_recovered.is_none() {
                        let new_diags =
                            self.diagnostics.split_off(saved_diag_len);
                        let new_anns =
                            self.annotations.split_off(saved_ann_len);
                        first_recovered = Some((
                            val,
                            new_diags,
                            new_anns,
                            self.current_position,
                        ));
                    } else {
                        self.diagnostics.truncate(saved_diag_len);
                        self.annotations.truncate(saved_ann_len);
                    }
                    self.current_position = saved_pos;
                }
                Err(err) => {
                    self.diagnostics.truncate(saved_diag_len);
                    self.annotations.truncate(saved_ann_len);
                    self.current_position = saved_pos;
                    last_err = Some(err);
                }
            }
        }
        if let Some((val, diags, anns, pos)) = first_recovered {
            self.diagnostics.extend(diags);
            self.annotations.extend(anns);
            self.current_position = pos;
            return Ok(val);
        }
        if let Some(err) = last_err {
            Err(err)
        } else {
            bail!("Empty equivalent representations candidate set")
        }
    }

    /// Attempts to decode a typed value from an equivalent representation set by
    /// testing candidate representation children in sequence and selecting the first
    /// candidate that decodes cleanly without error.
    pub fn decode_equivalent<T, F>(
        &mut self,
        node_id: NodeId,
        decode_fn: F,
    ) -> Result<T>
    where
        F: FnMut(&mut Self, NodeId) -> Result<T>,
    {
        let candidates = self.equivalent_candidates(node_id)?;
        self.decode_candidates(&candidates, decode_fn)
    }

    /// Transparently decodes a target type from `node_id`, unwrapping optionals (`Dc 315`),
    /// resolving bound references (`Dc 540`, `Dc 276`) and routine invocations (`Dc 279`),
    /// and selecting a candidate from equivalent or partially equivalent representation sets
    /// (`Dc 397`, `Dc 398`) that decodes cleanly.
    pub fn decode_transparent<T, F>(
        &mut self,
        node_id: NodeId,
        decode_fn: F,
    ) -> Result<T>
    where
        F: FnMut(&mut Self, NodeId) -> Result<T>,
    {
        let candidates = self.transparent_candidates(node_id)?;
        self.decode_candidates(&candidates, decode_fn)
    }

    /// Extracts the field tag, value node, and source node for a struct or variant child node.
    pub fn extract_field_projection_spec(
        &self,
        child_id: NodeId,
    ) -> Result<FieldProjectionSpec> {
        let child_node = self.node(child_id)?;
        let (tag, value_node) = match &child_node.kind {
            DcSyntaxKind::Tagged { tag, args } => {
                if self.resolver().is_assignment_construct(tag.to_u128()) {
                    (crate::dc::DC_ASSIGN.to_u128(), child_id)
                } else {
                    let arg_id = match args.as_slice() {
                        [single_arg] => *single_arg,
                        _ => child_id,
                    };
                    (tag.to_u128(), arg_id)
                }
            }
            DcSyntaxKind::Container { opener, .. } => {
                (opener.to_u128(), child_id)
            }
            DcSyntaxKind::Atom(ch) => (ch.to_u128(), child_id),
            _ => (0, child_id),
        };
        Ok(FieldProjectionSpec {
            tag,
            value_node,
            source_node: child_id,
        })
    }

    /// Evaluates a field-decoding closure across transparent candidates (`Dc 397`, `Dc 398`,
    /// `Dc 315`) when a struct or enum-variant field entry is wrapped in a representation set.
    pub fn decode_field_candidates<F>(
        &mut self,
        spec: FieldProjectionSpec,
        mut decode_fn: F,
    ) -> Result<(FieldProjectionSpec, Result<bool>)>
    where
        F: FnMut(&mut Self, FieldProjectionSpec) -> Result<bool>,
    {
        let raw_node = self.node(spec.source_node)?;
        let is_wrapped = self.is_representation_set_node(raw_node)
            || raw_node.head_and_children().is_some_and(|(opener, _)| {
                self.token_fills_role(opener, DcRole::OptionalPresent)
            });
        if !is_wrapped {
            let res = decode_fn(self, spec);
            return Ok((spec, res));
        }
        let candidates = self.transparent_candidates(spec.source_node)?;
        if let [single] = candidates.as_slice() {
            let resolved = self.extract_field_projection_spec(*single)?;
            let res = decode_fn(self, resolved);
            return Ok((resolved, res));
        }
        let mut fallback_spec = None;
        for &cand_id in &candidates {
            let cand_spec = self.extract_field_projection_spec(cand_id)?;
            if cand_spec.tag == 0 {
                continue;
            }
            let saved_diag_len = self.diagnostics.len();
            let saved_ann_len = self.annotations.len();
            let saved_pos = self.current_position;
            match decode_fn(self, cand_spec) {
                Ok(true) if self.diagnostics.len() == saved_diag_len => {
                    return Ok((cand_spec, Ok(true)));
                }
                Ok(true) => {
                    if fallback_spec.is_none() {
                        fallback_spec = Some(cand_spec);
                    }
                    self.diagnostics.truncate(saved_diag_len);
                    self.annotations.truncate(saved_ann_len);
                    self.current_position = saved_pos;
                }
                Ok(false) => {
                    self.diagnostics.truncate(saved_diag_len);
                    self.annotations.truncate(saved_ann_len);
                    self.current_position = saved_pos;
                }
                Err(_) => {
                    if fallback_spec.is_none() {
                        fallback_spec = Some(cand_spec);
                    }
                    self.diagnostics.truncate(saved_diag_len);
                    self.annotations.truncate(saved_ann_len);
                    self.current_position = saved_pos;
                }
            }
        }
        let chosen = if let Some(fb) = fallback_spec {
            fb
        } else if let Some(&first_id) = candidates.first() {
            self.extract_field_projection_spec(first_id)?
        } else {
            spec
        };
        let res = decode_fn(self, chosen);
        Ok((chosen, res))
    }

    /// Unwraps an optional marker (`Dc 315` or `Dc 316`).
    /// Returns `Ok(None)` for absent, `Ok(Some(inner_id))` for present.
    pub fn unwrap_optional_node(
        &mut self,
        node_id: NodeId,
    ) -> Result<Option<NodeId>> {
        self.decode_equivalent(node_id, |ctx, cand_id| {
            // Reason for fallback: when candidate node is not an expression/reference or cannot be resolved, candidate node itself is used directly.
            let cand_id =
                ctx.resolve_expression_node(cand_id)?.unwrap_or(cand_id);
            let node = ctx.node(cand_id)?;
            if let Some((head, children)) = node.head_and_children()
                && ctx.token_fills_role(head, DcRole::OptionalPresent)
            {
                let inner = children
                    .first()
                    .copied()
                    .context("Empty optional construct (Dc 315)")?;
                return Ok(Some(inner));
            }
            match &node.kind {
                DcSyntaxKind::Atom(ch)
                    if ctx.token_fills_role(*ch, DcRole::OptionalAbsent) =>
                {
                    Ok(None)
                }
                _ => Ok(Some(cand_id)),
            }
        })
    }

    /// Unwraps a format representation container (`511 [format] [payload] 512`).
    /// Returns `Ok(Some((format, payload_id)))` if this is a format representation.
    pub fn unwrap_format_representation(
        &self,
        node_id: NodeId,
    ) -> Result<Option<(DcChar, NodeId)>> {
        let node_id = self.unwrap_equivalent_matching(node_id, |cand_id| {
            if let Ok(cand) = self.node(cand_id) {
                if let DcSyntaxKind::Container { opener, .. } = &cand.kind {
                    self.token_fills_role(
                        *opener,
                        DcRole::BeginFormatRepresentation,
                    )
                } else {
                    false
                }
            } else {
                false
            }
        })?;
        let node = self.node(node_id)?;
        if let DcSyntaxKind::Container {
            opener, children, ..
        } = &node.kind
        {
            if self.token_fills_role(*opener, DcRole::BeginFormatRepresentation)
            {
                if let [single_child] = children.as_slice() {
                    let child_node = self.node(*single_child)?;
                    if let DcSyntaxKind::Tagged { tag, args } = &child_node.kind
                    {
                        let payload_id = if let [single_arg] = args.as_slice() {
                            *single_arg
                        } else {
                            *single_child
                        };
                        return Ok(Some((*tag, payload_id)));
                    }
                }
                if let (Some(&c0), Some(&c1)) =
                    (children.first(), children.get(1))
                {
                    let fmt_node = self.node(c0)?;
                    let format = match &fmt_node.kind {
                        DcSyntaxKind::Atom(ch) => *ch,
                        DcSyntaxKind::Tagged { tag, .. } => *tag,
                        other => bail!(
                            "Expected Atom for format token in Dc 511, found {other:?}"
                        ),
                    };
                    let canon_format = self.canonical_token(format);
                    let is_sequence_format =
                        FormatId::from_dc_id(canon_format.to_u128())
                            .and_then(|fid| {
                                self.resolver().format_rule_payload_arity(fid)
                            })
                            .is_some_and(|n| n >= 2);
                    let payload_id = if children.len() > 2 {
                        let c1_node = self.node(c1)?;
                        if let DcSyntaxKind::Atom(ch) = c1_node.kind {
                            if (self.token_fills_role(
                                ch,
                                DcRole::EquivalentRepresentations,
                            ) || self.token_fills_role(
                                ch,
                                DcRole::PartiallyEquivalentRepresentations,
                            )) && children.get(2).is_some()
                            {
                                *children.get(2).context(
                                    "Missing equivalent candidate payload",
                                )?
                            } else if is_sequence_format {
                                node_id
                            } else {
                                c1
                            }
                        } else if is_sequence_format {
                            node_id
                        } else {
                            c1
                        }
                    } else {
                        c1
                    };
                    return Ok(Some((format, payload_id)));
                }
                bail!(
                    "Format representation container (Dc 511) has fewer than 2 children"
                );
            }
        }
        Ok(None)
    }

    /// Unwraps a bound reference (`Dc 540` or `Dc 276` + identifier).
    pub fn unwrap_bound_reference(
        &self,
        node_id: NodeId,
    ) -> Result<Option<crate::DcMstring>> {
        let node = self.node(node_id)?;
        let Some((head, children)) = node.head_and_children() else {
            return Ok(None);
        };
        if !self.token_fills_role(head, DcRole::ReferenceBoundValue)
            && !self.token_fills_role(head, DcRole::ReferenceNamedObject)
        {
            return Ok(None);
        }
        if let Some(&child_id) = children.first()
            && let Some(name) = self
                .arena
                .decode_identifier_with_resolver(child_id, self.resolver())
        {
            return Ok(Some(name));
        }
        bail!("Malformed bound reference under {head}")
    }

    /// Repeatedly unwraps transparent wrappers (`397`/`398`/`561` equivalent lists,
    /// `315` optionals, and `540`/`276` reference nodes), using `predicate`
    /// to select a preferred candidate child from representation sets.
    pub fn unwrap_transparent_matching<F>(
        &self,
        mut node_id: NodeId,
        mut predicate: F,
    ) -> Result<NodeId>
    where
        F: FnMut(NodeId) -> bool,
    {
        let mut visited = Vec::new();
        loop {
            if visited.contains(&node_id) {
                bail!(
                    "Cycle detected while unwrapping transparent Dc wrappers at {node_id:?}"
                );
            }
            visited.push(node_id);
            let node = self.node(node_id)?;
            let next_id = if let Some((head, children)) =
                node.head_and_children()
                && (self.is_representation_set_token(head.to_u128())
                    || self.token_fills_role(head, DcRole::OptionalPresent))
            {
                if self.is_representation_set_token(head.to_u128()) {
                    let unwrapped = self
                        .unwrap_equivalent_matching(node_id, &mut predicate)?;
                    ensure!(
                        unwrapped != node_id,
                        "Empty equivalent representation construct (Dc {head})"
                    );
                    unwrapped
                } else {
                    *children
                        .first()
                        .context("Empty optional construct (Dc 315)")?
                }
            } else if let Some(resolved) =
                self.resolve_expression_node(node_id)?
            {
                if resolved == node_id {
                    return Ok(node_id);
                }
                resolved
            } else {
                return Ok(node_id);
            };
            node_id = next_id;
        }
    }

    /// Repeatedly unwraps transparent wrappers (`397`/`398`/`561` equivalent lists,
    /// `315` optionals, and `540`/`276`/`279` expression nodes).
    pub fn unwrap_transparent(&self, node_id: NodeId) -> Result<NodeId> {
        self.unwrap_transparent_matching(node_id, |_| false)
    }

    /// Extracts key-value map entries from a `Dc 559..560` or legacy `Dc 313..314`
    /// container, returning the map encoding and per-entry `(key_id, val_id, span, start_pos)`
    /// results so callers can process valid entries before reporting a later malformed entry.
    ///
    /// # Errors
    /// Returns an error if `node_id` is not a key-value map container.
    pub fn extract_kv_map_entries(
        &mut self,
        node_id: NodeId,
    ) -> Result<(
        crate::DcKvMapEncoding,
        Vec<Result<(NodeId, NodeId, Range<usize>, u64)>>,
    )> {
        let node = self.node(node_id)?;
        let (opener, children) = match &node.kind {
            DcSyntaxKind::Container {
                opener, children, ..
            } if self.token_fills_role(*opener, DcRole::BeginKvMap)
                || self.token_fills_role(*opener, DcRole::BeginLegacyKvMap) =>
            {
                (*opener, children)
            }
            other => bail!(
                "Expected KvMap container (Dc 559 or 313), found {other:?}"
            ),
        };

        let encoding = if self.token_fills_role(opener, DcRole::BeginKvMap) {
            crate::DcKvMapEncoding::Pairs
        } else {
            crate::DcKvMapEncoding::Legacy
        };

        let mut slice = children.as_slice();
        while let Some((&first_id, rest)) = slice.split_first() {
            let first_node = self.node(first_id)?;
            if let DcSyntaxKind::Atom(ch) = first_node.kind {
                if self.token_fills_role(ch, DcRole::TypeAny)
                    || self.token_fills_role(ch, DcRole::TypeToken)
                {
                    slice = rest;
                    continue;
                }
            }
            break;
        }

        let mut entries = Vec::new();
        if encoding == crate::DcKvMapEncoding::Pairs {
            for &entry_id in slice {
                let entry_node = self.node(entry_id)?;
                if !entry_node.is_escaped_atom()
                    && let DcSyntaxKind::Atom(ch) = entry_node.kind
                {
                    if self.token_fills_role(ch, DcRole::ListElementSeparator) {
                        continue;
                    }
                }
                match &entry_node.kind {
                    DcSyntaxKind::Container {
                        opener: pair_opener,
                        children: pair_children,
                        unclosed,
                        ..
                    } if self.token_fills_role(
                        *pair_opener,
                        DcRole::BeginKvPair,
                    ) =>
                    {
                        if *unclosed {
                            entries.push(Err(anyhow::anyhow!(
                                "Unclosed key-value pair container (Dc 514)"
                            )));
                            continue;
                        }
                        let mut items = Vec::new();
                        for &pc_id in pair_children {
                            let pc_node = self.node(pc_id)?;
                            if !pc_node.is_escaped_atom()
                                && let DcSyntaxKind::Atom(ch) = pc_node.kind
                            {
                                if self.token_fills_role(
                                    ch,
                                    DcRole::ListElementSeparator,
                                ) {
                                    continue;
                                }
                            }
                            items.push(pc_id);
                        }
                        if let [k_id, val_id] = items.as_slice() {
                            let span = entry_node.span.to_usize_range()?;
                            entries.push(Ok((
                                *k_id,
                                *val_id,
                                span,
                                entry_node.span.start,
                            )));
                        } else {
                            entries.push(Err(anyhow::anyhow!(
                                "Key-value pair (Dc 514) must have 2 elements, found {}",
                                items.len()
                            )));
                        }
                    }
                    other => {
                        entries.push(Err(anyhow::anyhow!(
                            "Expected KvPair container (Dc 514) inside KvMap, found {other:?}"
                        )));
                    }
                }
            }
        } else {
            let mut items = Vec::new();
            for &ch_id in slice {
                let ch_node = self.node(ch_id)?;
                if !ch_node.is_escaped_atom()
                    && let DcSyntaxKind::Atom(ch) = ch_node.kind
                {
                    if self.token_fills_role(ch, DcRole::ListElementSeparator) {
                        continue;
                    }
                }
                items.push(ch_id);
            }
            for chunk in items.chunks(2) {
                if let [k_id, val_id] = chunk {
                    let k_span = self.node(*k_id)?.span;
                    let v_span = self.node(*val_id)?.span;
                    let span = usize::try_from(k_span.start)?
                        ..usize::try_from(v_span.end)?;
                    entries.push(Ok((*k_id, *val_id, span, k_span.start)));
                } else if let [k_id] = chunk {
                    let k_span = self.node(*k_id)?.span;
                    self.current_position = k_span.start;
                    entries.push(Err(anyhow::anyhow!(
                        "Uneven number of items in legacy map (Dc 313)"
                    )));
                }
            }
        }

        Ok((encoding, entries))
    }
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
pub(crate) mod tests {
    use super::*;
    use crate::DcMixed;
    use crate::{DcMixedFields, DcProjectionPolicy, DcSource};

    pub(crate) fn sample_source_record(inode: u64) -> SampleFileRecord {
        SampleFileRecord {
            inode,
            path: "path".into(),
            is_directory: false,
            optional_size: Some(42),
        }
    }

    #[crate::ctb_test]
    fn test_source_inspection_unknown_and_incomplete() -> Result<()> {
        let original = sample_source_record(42);
        let updated = sample_source_record(999);
        for unknown in [false, true] {
            let mut source = DcMstring::new();
            source.push_char(DcChar::from_short(317));
            original.encode_dc_field("inode", &mut source)?;
            let stop = source.len();
            if unknown {
                source.push_char(DcChar::from_short(600));
                source
                    .push_binary_with_sha256(b"unknown future syntax")
                    .unwrap();
                original.encode_dc_field("path", &mut source)?;
                source.push_char(DcChar::from_short(318));
            }
            let before = source.clone();
            let strict_view = source.inspect::<SampleFileRecord>();
            assert!(strict_view.value().is_none());
            assert!(strict_view.diagnostic().is_some());
            let quiet = DcProjectionPolicy::forgiving_quiet();
            let view = source.inspect_with_policy::<SampleFileRecord>(&quiet);
            assert!(view.value().is_some());
            assert!(!view.diagnostics().is_empty());
            if !unknown {
                assert!(view.diagnostics().iter().any(|diagnostic| {
                    diagnostic
                        .error()
                        .to_string()
                        .contains("Missing required field")
                }));
            }
            assert_eq!(view.fields().len(), if unknown { 2 } else { 1 });
            assert_eq!(view.fields()[0].field(), "inode");
            assert_eq!(view.source_bytes(), source.as_bytes());
            if unknown {
                assert_eq!(view.fields()[1].field(), "path");
                view.replace_field("path", &updated).unwrap();
            } else {
                view.replace_field("path", &updated).unwrap_err();
            }
            let revised = view.replace_field("inode", &updated)?;
            let replacement_end = revised
                .inspect_with_policy::<SampleFileRecord>(&quiet)
                .fields()[0]
                .range()
                .end;
            assert_eq!(
                revised.as_bytes().get(replacement_end..),
                source.as_bytes().get(stop..)
            );
            assert_eq!(source, before);
            let text = source.to_dc_string()?;
            let view = text.inspect_with_policy::<SampleFileRecord>(&quiet);
            let revised: crate::DcString =
                view.replace_field("inode", &updated)?;
            assert_eq!(
                revised
                    .inspect_with_policy::<SampleFileRecord>(&quiet)
                    .fields()[0]
                    .range()
                    .start,
                4
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_source_inspection_complete_and_trailing() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let original = sample_source_record(42);
        let updated = sample_source_record(999);
        let mut source = original.to_dc_mixed()?;
        let view = source.inspect::<SampleFileRecord>();
        assert_eq!(view.value(), Some(&original));
        assert!(view.diagnostic().is_none());
        assert_eq!(view.fields().len(), 4);
        let revised = view.replace_field("inode", &updated)?;
        assert_eq!(revised.decode::<SampleFileRecord>(&strict)?, updated);
        let text = original.to_dc_string()?;
        assert_eq!(text.decode::<SampleFileRecord>(&strict)?, original);
        let revised: crate::DcString = text
            .inspect::<SampleFileRecord>()
            .replace_field("inode", &updated)?;
        assert_eq!(revised.decode::<SampleFileRecord>(&strict)?, updated);
        source.push_binary(b"unknown suffix");
        let view = source.inspect::<SampleFileRecord>();
        assert_eq!(view.value(), Some(&original));
        assert!(view.diagnostic().is_some());
        source.decode::<SampleFileRecord>(&strict).unwrap_err();
        let revised = view.replace_field("inode", &updated)?;
        assert_eq!(revised.chunks().last(), source.chunks().last());
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct SourceBinaryRecord {
        #[dc(short = 403)]
        title: String,
        #[dc(short = 404, binary)]
        bytes: Vec<u8>,
    }

    #[crate::ctb_test]
    fn test_source_inspection_binary_and_encapsulation_boundaries() -> Result<()>
    {
        let strict = DcProjectionPolicy::strict();
        let original = SourceBinaryRecord {
            title: "TEXT".to_owned(),
            bytes: vec![0, 255, 42, 0],
        };
        let updated = SourceBinaryRecord {
            title: "CODE".to_owned(),
            bytes: vec![43, 0, 0, 0],
        };
        let source = original.to_dc_mixed()?;
        let view = source.inspect::<SourceBinaryRecord>();
        let revised = view.replace_field("bytes", &updated)?;
        let decoded = revised.decode::<SourceBinaryRecord>(&strict)?;
        assert_eq!(decoded.title, original.title);
        assert_eq!(decoded.bytes, updated.bytes);
        let text = original.to_dc_string()?;
        assert_eq!(text.decode::<SourceBinaryRecord>(&strict)?, original);
        let revised_text = text
            .inspect::<SourceBinaryRecord>()
            .replace_field("bytes", &updated)?;
        assert_eq!(
            revised_text.decode::<SourceBinaryRecord>(&strict)?.bytes,
            updated.bytes
        );
        let field = view
            .fields()
            .iter()
            .find(|field| field.field() == "bytes")
            .context("Missing binary field")?;
        let prefix_end = field.range().start;
        assert_eq!(
            revised.as_bytes().get(..prefix_end),
            source.as_bytes().get(..prefix_end)
        );
        let mut encapsulated = DcMstring::new();
        encapsulated.push_binary(b"payload");
        encapsulated
            .replace_source_field(22..23, &source)
            .unwrap_err();
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct SourceNestedRecord {
        #[dc(nested = 317)]
        inner: SampleFileRecord,
        #[dc(short = 333)]
        numbers: Vec<u64>,
    }

    #[crate::ctb_test]
    fn test_source_inspection_nested_and_repeated() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let original = SourceNestedRecord {
            inner: sample_source_record(42),
            numbers: vec![1, 2],
        };
        let updated = SourceNestedRecord {
            inner: sample_source_record(999),
            numbers: vec![3],
        };
        let source = original.to_dc_mixed()?;
        let view = source.inspect::<SourceNestedRecord>();
        assert!(
            view.fields()
                .iter()
                .any(|field| field.field() == "inode" && field.depth() == 2)
        );
        view.replace_field("inode", &updated).unwrap_err();
        view.replace_field("numbers", &updated).unwrap_err();
        let inode = view
            .fields()
            .iter()
            .find(|field| field.field() == "inode")
            .context("Missing nested inode")?;
        let revised = view.replace_annotation(inode, &updated.inner)?;
        assert_eq!(
            revised.decode::<SourceNestedRecord>(&strict)?.inner,
            updated.inner
        );
        view.replace_annotation(inode, &updated).unwrap_err();
        let other_view = source.inspect::<SourceNestedRecord>();
        other_view
            .replace_annotation(inode, &updated.inner)
            .unwrap_err();
        let number = view
            .fields()
            .iter()
            .find(|field| field.field() == "numbers")
            .context("Missing repeated field")?;
        let revised = view.replace_annotation(number, &updated)?;
        assert_eq!(
            revised.decode::<SourceNestedRecord>(&strict)?.numbers,
            vec![3, 2]
        );
        let revised = view.replace_field("inner", &updated)?;
        let decoded = revised.decode::<SourceNestedRecord>(&strict)?;
        assert_eq!(decoded.inner, updated.inner);
        assert_eq!(decoded.numbers, original.numbers);
        let mut duplicate = DcMstring::new();
        duplicate.push_char(DcChar::from_short(317));
        original.inner.encode_dc_field("inode", &mut duplicate)?;
        updated.inner.encode_dc_field("inode", &mut duplicate)?;
        duplicate
            .inspect::<SampleFileRecord>()
            .replace_field("inode", &updated.inner)
            .unwrap_err();
        Ok(())
    }

    #[crate::ctb_test]
    fn test_source_navigator_positions() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let mut source = DcMstring::new();
        source.push_str("\u{e9}");
        source.push_binary_with_sha256(b"payload").unwrap();
        source.push_str("end");
        let mut nav = crate::DcDocumentNavigator::from_mstr(&source);
        assert_eq!(
            nav.cursor(),
            u64::try_from(crate::DCMM_HEADER_LEN).unwrap()
        );
        let stub1 = nav.next_sibling_stub(&strict)?.unwrap();
        assert_eq!(stub1.head_dc, DcChar::from_char('\u{e9}'));
        let stub2 = nav.next_sibling_stub(&strict)?.unwrap();
        assert_eq!(stub2.head_dc, DC_START_ENCAPSULATION_BINARY);
        let stub3 = nav.next_sibling_stub(&strict)?.unwrap();
        assert_eq!(stub3.head_dc, DcChar::from_char('e'));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_source_keyed_record_edits() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let original = SampleKeyedRecord {
            count: 42,
            label: Some("original".to_owned()),
        };
        let updated = SampleKeyedRecord {
            count: 999,
            label: None,
        };
        let source = original.to_dc_mixed()?;
        let view = source.inspect::<SampleKeyedRecord>();
        assert_eq!(view.fields().len(), 2);
        let revised = view.replace_field("label", &updated)?;
        assert_eq!(
            revised.decode::<SampleKeyedRecord>(&strict)?,
            SampleKeyedRecord {
                count: 42,
                label: None
            }
        );
        let text = original.to_dc_string()?;
        let revised = text
            .inspect::<SampleKeyedRecord>()
            .replace_field("count", &updated)?;
        assert_eq!(revised.decode::<SampleKeyedRecord>(&strict)?.count, 999);
        let mut incomplete = DcMstring::new();
        incomplete.push_char(DcChar::from_short(313));
        incomplete.push_char(DcChar::from_short(275));
        incomplete.push_char(DcChar::from_short(275));
        original.encode_dc_map_field(
            "count",
            &mut incomplete,
            crate::DcKvMapEncoding::Legacy,
        )?;
        incomplete.push_char(DcChar::from_short(312));
        "future".encode_dc_mixed(&mut incomplete)?;
        incomplete
            .push_binary_with_sha256(b"unknown value")
            .unwrap();
        let forgiving = DcProjectionPolicy::forgiving();
        let view =
            incomplete.inspect_with_policy::<SampleKeyedRecord>(&forgiving);
        assert!(view.diagnostic().is_some());
        let end = view.fields()[0].range().end;
        let revised = view.replace_field("count", &updated)?;
        let revised_end = revised
            .inspect_with_policy::<SampleKeyedRecord>(&forgiving)
            .fields()[0]
            .range()
            .end;
        assert_eq!(
            revised.as_bytes().get(revised_end..),
            incomplete.as_bytes().get(end..)
        );
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 317, end = 318)]
    pub(crate) struct SampleFileRecord {
        #[dc(short = 327)]
        pub(crate) inode: u64,
        #[dc(short = 337)]
        pub(crate) path: std::path::PathBuf,
        #[dc(short = 369)]
        pub(crate) is_directory: bool,
        #[dc(short = 336)]
        pub(crate) optional_size: Option<u64>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    pub(crate) enum SampleKind {
        #[dc(short = 358)]
        Regular,
        #[dc(short = 359)]
        Directory,
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(key_value)]
    struct SampleKeyedRecord {
        #[dc(key = "count")]
        count: u64,
        #[dc(key = "label")]
        label: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(names, begin = 310, end = 311)]
    enum SampleNamedValue {
        #[dc(name = "unsigned")]
        Unsigned(u64),
        #[dc(name = "signed")]
        Signed(i64),
        #[dc(name = "bytes", binary)]
        Bytes(Vec<u8>),
        #[dc(name = "empty")]
        Empty,
    }

    #[crate::ctb_test]
    fn test_deeply_nested_containers_respect_max_depth() -> Result<()> {
        let depth = 12usize;
        let mut nested = DcMstring::new();
        for _ in 0..depth {
            nested.push_char(DC_BEGIN_LIST);
            nested.push_char(DC_TYPE_ANY);
        }
        42u32.encode_dc_mixed(&mut nested)?;
        for _ in 0..depth {
            nested.push_char(DC_END_LIST);
        }

        let strict_low = DcProjectionPolicy::strict()
            .with_max_depth(4, crate::DiagnosticAction::Error);
        let forgiving_low = DcProjectionPolicy::forgiving()
            .with_max_depth(4, crate::DiagnosticAction::Warn);

        let mut arena_strict = DcSyntaxArena::new();
        assert!(
            DcDocumentNavigator::parse_document_arena(
                nested.as_bytes(),
                &mut arena_strict,
                &strict_low,
            )
            .is_err(),
            "Strict policy should reject nesting deeper than max_depth"
        );

        let mut arena_forgiving = DcSyntaxArena::new();
        DcDocumentNavigator::parse_document_arena(
            nested.as_bytes(),
            &mut arena_forgiving,
            &forgiving_low,
        )?;
        assert!(
            !arena_forgiving.diagnostics().is_empty(),
            "Forgiving policy should record a diagnostic when max_depth is exceeded"
        );
        Ok(())
    }
}
