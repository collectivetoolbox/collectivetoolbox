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

//! `Dc 643` (`ForEach`) span encoding/parsing, active-vs-inactive graph node partitioning, and `.ctbnbdl` directory compilation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl ForEachTargetSpan {
    /// Constructs a validated [`Self::Single`] or [`Self::InclusiveRange`] (`start <= end` in the same region).
    #[must_use]
    pub const fn from_inclusive_bounds(
        start: DcShorthand,
        end: DcShorthand,
    ) -> Option<Self> {
        match (start, end) {
            (DcShorthand::Unicode(s), DcShorthand::Unicode(e))
                if s <= e && e <= 0x10_FFFF =>
            {
                if s == e {
                    Some(Self::Single(start))
                } else {
                    Some(Self::InclusiveRange { start, end })
                }
            }
            (DcShorthand::Short(s), DcShorthand::Short(e)) if s <= e => {
                if s == e {
                    Some(Self::Single(start))
                } else {
                    Some(Self::InclusiveRange { start, end })
                }
            }
            (DcShorthand::Format(s), DcShorthand::Format(e)) if s <= e => {
                if s == e {
                    Some(Self::Single(start))
                } else {
                    Some(Self::InclusiveRange { start, end })
                }
            }
            (DcShorthand::Long(s), DcShorthand::Long(e)) if s <= e => {
                if s == e {
                    Some(Self::Single(start))
                } else {
                    Some(Self::InclusiveRange { start, end })
                }
            }
            _ => None,
        }
    }

    /// Returns the number of discrete [`DcShorthand`] elements covered by this span.
    #[must_use]
    pub fn len_u128(&self) -> u128 {
        match *self {
            Self::Single(_) => 1,
            Self::InclusiveRange { start, end } => match (start, end) {
                (DcShorthand::Unicode(s), DcShorthand::Unicode(e)) => {
                    u128::from(e).saturating_sub(u128::from(s)).saturating_add(1)
                }
                (DcShorthand::Short(s), DcShorthand::Short(e)) => {
                    u128::from(e).saturating_sub(u128::from(s)).saturating_add(1)
                }
                (DcShorthand::Format(s), DcShorthand::Format(e)) => {
                    // Reason for fallback: usize fits in u128 on all 32- and 64-bit targets.
                    let s_u = u128::try_from(s).unwrap_or(u128::MAX);
                    // Reason for fallback: usize fits in u128 on all 32- and 64-bit targets.
                    let e_u = u128::try_from(e).unwrap_or(u128::MAX);
                    e_u.saturating_sub(s_u).saturating_add(1)
                }
                (DcShorthand::Long(s), DcShorthand::Long(e)) => {
                    e.saturating_sub(s).saturating_add(1)
                }
                _ => 0,
            },
        }
    }

    /// Returns `true` if `tok` falls within this span.
    #[must_use]
    pub const fn contains(&self, tok: DcShorthand) -> bool {
        match (*self, tok) {
            (Self::Single(s), t) => matches!(
                (s, t),
                (DcShorthand::Unicode(a), DcShorthand::Unicode(b)) if a == b
            ) || matches!(
                (s, t),
                (DcShorthand::Short(a), DcShorthand::Short(b)) if a == b
            ) || matches!(
                (s, t),
                (DcShorthand::Format(a), DcShorthand::Format(b)) if a == b
            ) || matches!(
                (s, t),
                (DcShorthand::Long(a), DcShorthand::Long(b)) if a == b
            ),
            (Self::InclusiveRange { start, end }, t) => match (start, end, t) {
                (
                    DcShorthand::Unicode(s),
                    DcShorthand::Unicode(e),
                    DcShorthand::Unicode(x),
                ) => x >= s && x <= e,
                (
                    DcShorthand::Short(s),
                    DcShorthand::Short(e),
                    DcShorthand::Short(x),
                ) => x >= s && x <= e,
                (
                    DcShorthand::Format(s),
                    DcShorthand::Format(e),
                    DcShorthand::Format(x),
                ) => x >= s && x <= e,
                (
                    DcShorthand::Long(s),
                    DcShorthand::Long(e),
                    DcShorthand::Long(x),
                ) => x >= s && x <= e,
                _ => false,
            },
        }
    }

    /// Returns the first element in this span.
    #[must_use]
    pub const fn first(&self) -> DcShorthand {
        match *self {
            Self::Single(s) | Self::InclusiveRange { start: s, .. } => s,
        }
    }

    /// Returns the last element in this span.
    #[must_use]
    pub const fn last(&self) -> DcShorthand {
        match *self {
            Self::Single(s) | Self::InclusiveRange { end: s, .. } => s,
        }
    }

    /// Appends all discrete [`DcShorthand`] values in this span to `out`, returning `false`
    /// if the span exceeds `max_expand`.
    #[must_use]
    pub fn expand_bounded_into(
        &self,
        out: &mut Vec<DcShorthand>,
        max_expand: u128,
    ) -> bool {
        if self.len_u128() > max_expand {
            return false;
        }
        match *self {
            Self::Single(s) => {
                out.push(s);
                true
            }
            Self::InclusiveRange { start, end } => match (start, end) {
                (DcShorthand::Unicode(s), DcShorthand::Unicode(e)) => {
                    for cp in s..=e {
                        out.push(DcShorthand::Unicode(cp));
                    }
                    true
                }
                (DcShorthand::Short(s), DcShorthand::Short(e)) => {
                    for id in s..=e {
                        out.push(DcShorthand::Short(id));
                    }
                    true
                }
                (DcShorthand::Format(s), DcShorthand::Format(e)) => {
                    for id in s..=e {
                        out.push(DcShorthand::Format(id));
                    }
                    true
                }
                (DcShorthand::Long(s), DcShorthand::Long(e)) => {
                    for id in s..=e {
                        out.push(DcShorthand::Long(id));
                    }
                    true
                }
                _ => false,
            },
        }
    }

    /// Coalesces runs of `>= 3` consecutive ascending [`DcShorthand`] values in the same region
    /// into [`Self::InclusiveRange`] entries while keeping 1- and 2-element runs as [`Self::Single`].
    #[must_use]
    pub fn coalesce_shorthands(targets: &[DcShorthand]) -> Vec<Self> {
        let is_consecutive = |prev: DcShorthand, next: DcShorthand| -> bool {
            match (prev, next) {
                (DcShorthand::Unicode(a), DcShorthand::Unicode(b)) => {
                    a.checked_add(1) == Some(b) && b <= 0x10_FFFF
                }
                (DcShorthand::Short(a), DcShorthand::Short(b)) => {
                    a.checked_add(1) == Some(b)
                }
                (DcShorthand::Format(a), DcShorthand::Format(b)) => {
                    a.checked_add(1) == Some(b)
                }
                (DcShorthand::Long(a), DcShorthand::Long(b)) => {
                    a.checked_add(1) == Some(b)
                }
                _ => false,
            }
        };

        let mut out = Vec::new();
        let mut i = 0usize;
        while let Some(&start) = targets.get(i) {
            let mut end = start;
            let mut run_len = 1usize;
            while let Some(&next) = targets.get(i.saturating_add(run_len)) {
                if is_consecutive(end, next) {
                    end = next;
                    run_len = run_len.saturating_add(1);
                } else {
                    break;
                }
            }
            if run_len >= 3 {
                out.push(Self::InclusiveRange { start, end });
            } else {
                for offset in 0..run_len {
                    if let Some(&elem) = targets.get(i.saturating_add(offset)) {
                        out.push(Self::Single(elem));
                    }
                }
            }
            i = i.saturating_add(run_len);
        }
        out
    }
}

pub(crate) fn step_shorthand_by(tok: DcShorthand, delta: i8) -> Option<DcShorthand> {
    match (tok, delta) {
        (DcShorthand::Unicode(v), 1) => {
            v.checked_add(1).filter(|&x| x <= 0x10_FFFF).map(DcShorthand::Unicode)
        }
        (DcShorthand::Unicode(v), -1) => {
            v.checked_sub(1).map(DcShorthand::Unicode)
        }
        (DcShorthand::Short(v), 1) => {
            v.checked_add(1).map(DcShorthand::Short)
        }
        (DcShorthand::Short(v), -1) => {
            v.checked_sub(1).map(DcShorthand::Short)
        }
        (DcShorthand::Format(v), 1) => {
            v.checked_add(1).map(DcShorthand::Format)
        }
        (DcShorthand::Format(v), -1) => {
            v.checked_sub(1).map(DcShorthand::Format)
        }
        (DcShorthand::Long(v), 1) => v.checked_add(1).map(DcShorthand::Long),
        (DcShorthand::Long(v), -1) => v.checked_sub(1).map(DcShorthand::Long),
        _ => None,
    }
}

pub(crate) fn consume_dc_643_atom_range_with(
    tokens: &[DcShorthand],
    idx: &mut usize,
    framing: CtbnbdlFramingDcs,
) -> Option<ForEachTargetSpan> {
    let head = *tokens.get(*idx)?;
    if head == DcShorthand::Short(643) {
        *idx = idx.saturating_add(1);
        let range_type = *tokens.get(*idx)?;
        if range_type != DcShorthand::Short(640) {
            return None;
        }
        *idx = idx.saturating_add(1);
        let start = if tokens.get(*idx) == Some(&DcShorthand::Short(644)) {
            *idx = idx.saturating_add(1);
            let raw = consume_for_each_target_atom_with(tokens, idx, framing)?;
            step_shorthand_by(raw, 1)?
        } else {
            consume_for_each_target_atom_with(tokens, idx, framing)?
        };
        let end = if tokens.get(*idx) == Some(&DcShorthand::Short(644)) {
            *idx = idx.saturating_add(1);
            let raw = consume_for_each_target_atom_with(tokens, idx, framing)?;
            step_shorthand_by(raw, -1)?
        } else {
            consume_for_each_target_atom_with(tokens, idx, framing)?
        };
        ForEachTargetSpan::from_inclusive_bounds(start, end)
    } else if head == DcShorthand::Short(4) {
        *idx = idx.saturating_add(1);
        let start = consume_for_each_target_atom_with(tokens, idx, framing)?;
        let end = consume_for_each_target_atom_with(tokens, idx, framing)?;
        ForEachTargetSpan::from_inclusive_bounds(start, end)
    } else {
        None
    }
}

/// Encodes a `Dc 638 "Distribute statement over each element"` statement from pre-coalesced
/// [`ForEachTargetSpan`] items:
/// - Single contiguous `Atom Dc` range: `638 <inner_verb> <inner_subj> <inner_obj> 643 640 <start> <end>`
/// - Otherwise: `638 <inner_verb> <inner_subj> <inner_obj> 310 <list_type> <item_1> [312 <item_i> ...] 311`
#[must_use]
pub fn encode_for_each_statement_spans_with(
    inner_verb: DcShorthand,
    inner_subj: DcShorthand,
    inner_obj: DcShorthand,
    list_type: DcShorthand,
    spans: &[ForEachTargetSpan],
    framing: CtbnbdlFramingDcs,
) -> Vec<DcShorthand> {
    if list_type == DcShorthand::Short(640)
        && let &[ForEachTargetSpan::InclusiveRange { start, end }] = spans
    {
        let mut out = Vec::with_capacity(10);
        out.push(DcShorthand::Short(638));
        out.push(inner_verb);
        push_atom_dc_with(&mut out, inner_subj, framing);
        push_atom_dc_with(&mut out, inner_obj, framing);
        out.push(DcShorthand::Short(643));
        out.push(DcShorthand::Short(640));
        push_for_each_target_atom_with(&mut out, start, framing);
        push_for_each_target_atom_with(&mut out, end, framing);
        return out;
    }

    let mut out =
        Vec::with_capacity(spans.len().saturating_mul(4).saturating_add(7));
    out.push(DcShorthand::Short(638));
    out.push(inner_verb);
    push_atom_dc_with(&mut out, inner_subj, framing);
    push_atom_dc_with(&mut out, inner_obj, framing);
    out.push(DcShorthand::Short(310));
    out.push(list_type);
    for (i, &span) in spans.iter().enumerate() {
        if i > 0 {
            out.push(DcShorthand::Short(312));
        }
        match span {
            ForEachTargetSpan::Single(target) => {
                push_for_each_target_atom_with(&mut out, target, framing);
            }
            ForEachTargetSpan::InclusiveRange { start, end } => {
                if list_type == DcShorthand::Short(640) {
                    out.push(DcShorthand::Short(643));
                    out.push(DcShorthand::Short(640));
                    push_for_each_target_atom_with(&mut out, start, framing);
                    push_for_each_target_atom_with(&mut out, end, framing);
                } else {
                    let mut expanded = Vec::new();
                    if span.expand_bounded_into(&mut expanded, 1_114_112) {
                        for (j, &t) in expanded.iter().enumerate() {
                            if j > 0 {
                                out.push(DcShorthand::Short(312));
                            }
                            push_for_each_target_atom_with(&mut out, t, framing);
                        }
                    }
                }
            }
        }
    }
    out.push(DcShorthand::Short(311));
    out
}

/// Encodes a `Dc 638 "For each"` relationship statement over a typed list of `[atom_dc]` targets,
/// coalescing runs of `>= 3` consecutive targets into `Dc 643 "Range"` (`643 640 <start> <end>`)
/// when `list_type == Short(640)`.
#[must_use]
pub fn encode_for_each_statement_tokens_with(
    inner_verb: DcShorthand,
    inner_subj: DcShorthand,
    inner_obj: DcShorthand,
    list_type: DcShorthand,
    targets: &[DcShorthand],
    framing: CtbnbdlFramingDcs,
) -> Vec<DcShorthand> {
    if list_type == DcShorthand::Short(640) {
        let spans = ForEachTargetSpan::coalesce_shorthands(targets);
        encode_for_each_statement_spans_with(
            inner_verb, inner_subj, inner_obj, list_type, &spans, framing,
        )
    } else {
        let spans: Vec<ForEachTargetSpan> = targets
            .iter()
            .copied()
            .map(ForEachTargetSpan::Single)
            .collect();
        encode_for_each_statement_spans_with(
            inner_verb, inner_subj, inner_obj, list_type, &spans, framing,
        )
    }
}

/// Parses a `Dc 638 "Distribute statement over each element"` relationship statement node
/// (`638 <inner_verb> <inner_subj> <inner_obj> (310 <list_type> <elem_or_range>... 311 | [643:] | <atom_dc>)`)
/// into compact [`ForEachTargetSpan`] items without eagerly materializing large ranges.
#[must_use]
pub fn parse_for_each_statement_spans_with(
    tokens: &[DcShorthand],
    framing: CtbnbdlFramingDcs,
) -> Option<(
    DcShorthand,
    DcShorthand,
    DcShorthand,
    DcShorthand,
    Vec<ForEachTargetSpan>,
)> {
    if tokens.first() != Some(&DcShorthand::Short(638)) {
        return None;
    }
    let inner_verb = *tokens.get(1)?;
    if !is_relationship_verb_with(inner_verb, framing) {
        return None;
    }
    let mut idx = 2usize;
    let inner_subj = consume_atom_dc_with(tokens, &mut idx, framing)?;
    let inner_obj = consume_atom_dc_with(tokens, &mut idx, framing)?;

    if tokens.get(idx) == Some(&DcShorthand::Short(310)) {
        idx = idx.saturating_add(1);
        let list_type = *tokens.get(idx)?;
        idx = idx.saturating_add(1);
        let end_idx = tokens.len().checked_sub(1)?;
        if idx >= end_idx
            || tokens.get(end_idx) != Some(&DcShorthand::Short(311))
        {
            return None;
        }
        let allow_atom_ranges = list_type == DcShorthand::Short(640);
        let mut spans = Vec::new();
        while idx < end_idx {
            if allow_atom_ranges
                && matches!(
                    tokens.get(idx),
                    Some(DcShorthand::Short(643 | 4))
                )
            {
                let range_span =
                    consume_dc_643_atom_range_with(tokens, &mut idx, framing)?;
                spans.push(range_span);
            } else {
                let elem =
                    consume_for_each_target_atom_with(tokens, &mut idx, framing)?;
                spans.push(ForEachTargetSpan::Single(elem));
            }
            if idx > end_idx {
                return None;
            }
            if idx < end_idx {
                if tokens.get(idx) != Some(&DcShorthand::Short(312)) {
                    return None;
                }
                idx = idx.saturating_add(1);
                if idx >= end_idx {
                    return None;
                }
            }
        }
        if spans.is_empty() {
            None
        } else {
            Some((inner_verb, inner_subj, inner_obj, list_type, spans))
        }
    } else if matches!(tokens.get(idx), Some(DcShorthand::Short(643 | 4))) {
        let range_span =
            consume_dc_643_atom_range_with(tokens, &mut idx, framing)?;
        if idx == tokens.len() {
            Some((
                inner_verb,
                inner_subj,
                inner_obj,
                DcShorthand::Short(640),
                vec![range_span],
            ))
        } else {
            None
        }
    } else {
        let elem = consume_for_each_target_atom_with(tokens, &mut idx, framing)?;
        if idx == tokens.len() {
            Some((
                inner_verb,
                inner_subj,
                inner_obj,
                DcShorthand::Short(640),
                vec![ForEachTargetSpan::Single(elem)],
            ))
        } else {
            None
        }
    }
}

/// Parses a `Dc 638 "For each"` relationship statement node
/// (`638 <inner_verb> <inner_subj> <inner_obj> (310 <list_type> <elem_1> [312 <elem_2> ...] 311 | [643:] | <atom_dc>)`)
/// into `(inner_verb, inner_subj, inner_obj, list_type, expanded_targets)`.
#[must_use]
pub fn parse_for_each_statement_tokens_with(
    tokens: &[DcShorthand],
    framing: CtbnbdlFramingDcs,
) -> Option<(
    DcShorthand,
    DcShorthand,
    DcShorthand,
    DcShorthand,
    Vec<DcShorthand>,
)> {
    let (inner_verb, inner_subj, inner_obj, list_type, spans) =
        parse_for_each_statement_spans_with(tokens, framing)?;
    let mut total: u128 = 0;
    for sp in &spans {
        total = total.saturating_add(sp.len_u128());
    }
    if total > 1_114_112 {
        return None;
    }
    let cap = usize::try_from(total).ok()?;
    let mut targets = Vec::with_capacity(cap);
    for sp in &spans {
        if !sp.expand_bounded_into(&mut targets, 1_114_112) {
            return None;
        }
    }
    if targets.is_empty() {
        None
    } else {
        Some((inner_verb, inner_subj, inner_obj, list_type, targets))
    }
}

/// Partitions an ordered slice of `LedgerNode` entries into `(active_nodes, inactive_nodes)`
/// preserving ascending node ID order in both output vectors.
///
/// Inactive nodes include:
/// 1. Any node targeted by an active `591 <new_id> l<old_id>` (`Supersedes`) or
///    `592 615 l<old_id>` (`Retracts`) statement.
/// 2. All `591` (`Supersedes`) and `592` (`Retracts`) revision/retraction statements themselves.
/// 3. Any `610 l<has_a_id> <val>` (`Has value`) or `584 l<has_a_id> 570` (`Has a Preferred`)
///    statement whose subject `has_a_id` is inactive, or any `584 <subj> <prop>` (`prop != 570`)
///    statement that has no active `610` value statement.
/// 4. Any non-statement value node that is transitively referenced by an inactive statement
///    and is not transitively referenced by any active statement.
#[must_use]
pub(crate) fn compute_active_node_ids_with(
    nodes: &[LedgerNode],
    framing: CtbnbdlFramingDcs,
) -> std::collections::HashSet<u128> {
    use std::collections::{HashMap, HashSet};

    let mut node_by_id: HashMap<u128, &LedgerNode> =
        HashMap::with_capacity(nodes.len());
    for node in nodes {
        node_by_id.insert(node.id, node);
    }

    // Pass 1: Reverse chronological pass to identify superseded and retracted node IDs,
    // as well as all `591` (`Supersedes`) and `592` (`Retracts`) revision statement IDs.
    let mut superseded_or_retracted_ids: HashSet<u128> = HashSet::new();
    let mut revision_stmt_ids: HashSet<u128> = HashSet::new();
    for node in nodes.iter().rev() {
        let Some((verb, subj, obj)) =
            parse_statement_tokens_with(&node.tokens, framing)
        else {
            continue;
        };
        if verb == framing.supersedes {
            revision_stmt_ids.insert(node.id);
            if !superseded_or_retracted_ids.contains(&node.id) {
                if let DcShorthand::Long(old_id) = obj {
                    superseded_or_retracted_ids.insert(old_id);
                }
            }
        } else if verb == framing.retracts && subj == framing.enclosing_document
        {
            revision_stmt_ids.insert(node.id);
            if !superseded_or_retracted_ids.contains(&node.id) {
                if let DcShorthand::Long(old_id) = obj {
                    superseded_or_retracted_ids.insert(old_id);
                }
            }
        }
    }

    // Pass 2: Identify active vs. inactive statement nodes.
    let mut has_a_with_active_value: HashSet<u128> = HashSet::new();
    for node in nodes {
        if superseded_or_retracted_ids.contains(&node.id)
            || revision_stmt_ids.contains(&node.id)
        {
            continue;
        }
        if let Some((verb, DcShorthand::Long(has_a_id), _val)) =
            parse_statement_tokens_with(&node.tokens, framing)
        {
            if verb == framing.has_value
                && !superseded_or_retracted_ids.contains(&has_a_id)
            {
                has_a_with_active_value.insert(has_a_id);
            }
        }
    }

    let mut active_stmt_ids: HashSet<u128> = HashSet::new();
    let mut inactive_stmt_ids: HashSet<u128> = HashSet::new();
    let mut provenance_stmt_ids: HashSet<u128> = HashSet::new();
    let sh_data_source = DcShorthand::Short(635);
    for node in nodes {
        if let Some((inner_verb, _, inner_obj, _, _)) =
            parse_for_each_statement_spans_with(&node.tokens, framing)
        {
            if inner_verb == framing.has_a && inner_obj == sh_data_source {
                provenance_stmt_ids.insert(node.id);
            }
            let is_active = if superseded_or_retracted_ids.contains(&node.id)
                || revision_stmt_ids.contains(&node.id)
            {
                false
            } else if inner_verb == framing.has_a
                && inner_obj != framing.preferred
            {
                has_a_with_active_value.contains(&node.id)
            } else {
                true
            };
            if is_active {
                active_stmt_ids.insert(node.id);
            } else {
                inactive_stmt_ids.insert(node.id);
            }
            continue;
        }

        let Some((verb, subj, obj)) =
            parse_statement_tokens_with(&node.tokens, framing)
        else {
            continue;
        };
        if verb == framing.has_a && obj == sh_data_source {
            provenance_stmt_ids.insert(node.id);
        } else if verb == framing.has_value {
            if let DcShorthand::Long(target_id) = subj
                && provenance_stmt_ids.contains(&target_id)
            {
                provenance_stmt_ids.insert(node.id);
            }
        }
        let is_active = if superseded_or_retracted_ids.contains(&node.id)
            || revision_stmt_ids.contains(&node.id)
        {
            false
        } else if verb == framing.has_value {
            matches!(
                subj,
                DcShorthand::Long(has_a_id)
                    if !superseded_or_retracted_ids.contains(&has_a_id)
            )
        } else if verb == framing.has_a && obj == framing.preferred {
            matches!(
                subj,
                DcShorthand::Long(has_a_id)
                    if !superseded_or_retracted_ids.contains(&has_a_id)
                        && has_a_with_active_value.contains(&has_a_id)
            )
        } else if verb == framing.has_a {
            has_a_with_active_value.contains(&node.id)
        } else {
            true
        };
        if is_active {
            active_stmt_ids.insert(node.id);
        } else {
            inactive_stmt_ids.insert(node.id);
        }
    }

    // Pass 3: Compute transitive reachability of `DcShorthand::Long(id)` value nodes from
    // active domain statements and from inactive domain statements.
    // Note: Provenance metadata statements (`638` / `584 _ 635` and their `610` values)
    // do not keep otherwise-unreferenced value nodes alive when their domain statement is retracted.
    let collect_reachable = |seed_stmt_ids: &HashSet<u128>| -> HashSet<u128> {
        let mut reachable: HashSet<u128> = HashSet::new();
        let mut worklist: Vec<u128> = Vec::new();
        for &stmt_id in seed_stmt_ids {
            if provenance_stmt_ids.contains(&stmt_id) {
                continue;
            }
            if let Some(stmt_node) = node_by_id.get(&stmt_id) {
                for &tok in &stmt_node.tokens {
                    if let DcShorthand::Long(ref_id) = tok {
                        worklist.push(ref_id);
                    }
                }
            }
        }
        while let Some(ref_id) = worklist.pop() {
            if active_stmt_ids.contains(&ref_id)
                || inactive_stmt_ids.contains(&ref_id)
                || superseded_or_retracted_ids.contains(&ref_id)
                || revision_stmt_ids.contains(&ref_id)
                || provenance_stmt_ids.contains(&ref_id)
            {
                continue;
            }
            if reachable.insert(ref_id) {
                if let Some(ref_node) = node_by_id.get(&ref_id) {
                    for &tok in &ref_node.tokens {
                        if let DcShorthand::Long(inner_id) = tok {
                            worklist.push(inner_id);
                        }
                    }
                }
            }
        }
        reachable
    };

    let reachable_from_active = collect_reachable(&active_stmt_ids);
    let reachable_from_inactive = collect_reachable(&inactive_stmt_ids);

    let mut active_ids = HashSet::with_capacity(nodes.len());
    for node in nodes {
        let is_active = if active_stmt_ids.contains(&node.id) {
            true
        } else if inactive_stmt_ids.contains(&node.id)
            || superseded_or_retracted_ids.contains(&node.id)
        {
            false
        } else if reachable_from_active.contains(&node.id) {
            true
        } else {
            !reachable_from_inactive.contains(&node.id)
        };
        if is_active {
            active_ids.insert(node.id);
        }
    }
    active_ids
}

/// Filters `nodes` in place to keep only active nodes (avoiding cloning token vectors).
pub fn retain_active_nodes_in_place(
    nodes: &mut Vec<LedgerNode>,
    framing: CtbnbdlFramingDcs,
) {
    let active_ids = compute_active_node_ids_with(nodes, framing);
    nodes.retain(|node| active_ids.contains(&node.id));
}

/// Partitions `nodes` into `(active_nodes, inactive_nodes)` in ascending ID order.
#[must_use]
pub fn partition_active_and_inactive_nodes_with(
    nodes: &[LedgerNode],
    framing: CtbnbdlFramingDcs,
) -> (Vec<LedgerNode>, Vec<LedgerNode>) {
    let active_ids = compute_active_node_ids_with(nodes, framing);
    let mut active_nodes = Vec::with_capacity(active_ids.len());
    let mut inactive_nodes =
        Vec::with_capacity(nodes.len().saturating_sub(active_ids.len()));
    for node in nodes {
        if active_ids.contains(&node.id) {
            active_nodes.push(node.clone());
        } else {
            inactive_nodes.push(node.clone());
        }
    }
    (active_nodes, inactive_nodes)
}

/// Verifies an existing untouched `CTBNBDL\x03` bundle on disk against a freshly
/// generated `CTBNBDL\x03` bundle by matching preamble presence and the raw
/// post-preamble (`Dc 641` watermark + `Dc 543` node sections) body byte-for-byte,
/// and also fully unpacking and checksumming every node against the expected
/// decoded node slice when `framing` is provided.
pub(crate) fn frozen_v3_bundle_body_matches(
    existing: &[u8],
    generated: &[u8],
    framing: Option<CtbnbdlFramingDcs>,
) -> bool {
    if !existing.starts_with(&CTBNBDL_MAGIC_V3)
        || !generated.starts_with(&CTBNBDL_MAGIC_V3)
    {
        return false;
    }
    let header_len = CTBNBDL_MAGIC_V3.len().saturating_add(DCMM_HEADER_V2.len());
    if existing.len() < header_len || generated.len() < header_len {
        return false;
    }
    if existing.get(..header_len) != generated.get(..header_len) {
        return false;
    }
    if (existing.get(header_len) == Some(&b'\n'))
        != (generated.get(header_len) == Some(&b'\n'))
    {
        return false;
    }
    // Both v3 post-preamble bodies begin with either the optional `Dc 641`
    // (`f4 90 8a 81`) watermark or the first `Dc 543` (`f4 90 88 9f`) section opener.
    const DC_641_BYTES: [u8; 4] = [0xF4, 0x90, 0x8A, 0x81];
    const DC_543_BYTES: [u8; 4] = [0xF4, 0x90, 0x88, 0x9F];
    let first_body_offset = |buf: &[u8]| -> Option<usize> {
        let tail = buf.get(header_len..)?;
        let p543 = tail
            .windows(DC_543_BYTES.len())
            .position(|w| w == DC_543_BYTES)?;
        let p641 = tail
            .get(..p543)
            .and_then(|pre| {
                pre.windows(DC_641_BYTES.len())
                    .position(|w| w == DC_641_BYTES)
            });
        // Reason for fallback: unsplit bundles omit the optional `Dc 641` watermark, so their post-preamble body begins at `Dc 543`.
        Some(header_len.saturating_add(p641.unwrap_or(p543)))
    };
    let Some(gen_off) = first_body_offset(generated) else {
        return false;
    };
    let Some(ex_off) = first_body_offset(existing) else {
        return false;
    };
    if existing.get(ex_off..) != generated.get(gen_off..) {
        return false;
    }
    if let Some(f) = framing {
        let Ok((_, ex_nodes, _)) =
            decode_ctbnbdl_bundle_with_digests_inner(existing, f, false)
        else {
            return false;
        };
        let Ok((_, gen_nodes, _)) =
            decode_ctbnbdl_bundle_with_digests_inner(generated, f, false)
        else {
            return false;
        };
        if ex_nodes != gen_nodes {
            return false;
        }
    }
    true
}

pub(crate) fn write_bytes_if_changed_with_framing(
    path: &Path,
    bytes: &[u8],
    framing: Option<CtbnbdlFramingDcs>,
) -> Result<bool> {
    use std::io::Write;

    if path.is_file() {
        if let Ok(existing) = std::fs::read(path) {
            if existing == bytes
                || frozen_v3_bundle_body_matches(&existing, bytes, framing)
            {
                return Ok(false);
            }
            if let Some(tail) = bytes.strip_prefix(existing.as_slice()) {
                let mut file = std::fs::OpenOptions::new()
                    .append(true)
                    .open(path)
                    .with_context(|| {
                        format!(
                            "Failed to open {} in append mode",
                            path.display()
                        )
                    })?;
                file.write_all(tail).with_context(|| {
                    format!(
                        "Failed to append {} bytes to {}",
                        tail.len(),
                        path.display()
                    )
                })?;
                return Ok(true);
            }
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create directory {}", parent.display())
        })?;
    }
    std::fs::write(path, bytes).with_context(|| {
        format!("Failed to write .ctbnbdl file {}", path.display())
    })?;
    Ok(true)
}

pub(crate) fn write_ctbnbdl_bundles_to_dir(
    dst_dir: &Path,
    bundles: &[(u128, Vec<u8>)],
    remove_stale_ctbnodes: bool,
) -> Result<usize> {
    write_ctbnbdl_bundles_to_dir_with_framing(
        dst_dir,
        bundles,
        remove_stale_ctbnodes,
        None,
    )
}

pub(crate) fn write_ctbnbdl_bundles_to_dir_with_framing(
    dst_dir: &Path,
    bundles: &[(u128, Vec<u8>)],
    remove_stale_ctbnodes: bool,
    framing: Option<CtbnbdlFramingDcs>,
) -> Result<usize> {
    std::fs::create_dir_all(dst_dir).with_context(|| {
        format!(
            "Failed to create destination directory {}",
            dst_dir.display()
        )
    })?;

    let mut expected_bundle_names =
        std::collections::HashSet::with_capacity(bundles.len());
    let mut compiled_count = 0usize;
    for (first_id, bytes) in bundles {
        let filename = format_chunk_bundle_filename(*first_id);
        let dst_path = dst_dir.join(&filename);
        expected_bundle_names.insert(filename);
        if write_bytes_if_changed_with_framing(&dst_path, bytes, framing)? {
            compiled_count = compiled_count.saturating_add(1);
        }
    }

    for entry in std::fs::read_dir(dst_dir).with_context(|| {
        format!("Failed to read destination directory {}", dst_dir.display())
    })? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let ext = path.extension().and_then(|e| e.to_str());
        if (remove_stale_ctbnodes && ext == Some("ctbnodes"))
            || (ext == Some("ctbnbdl") && !expected_bundle_names.contains(name))
        {
            std::fs::remove_file(&path).with_context(|| {
                format!("Failed to remove stale file {}", path.display())
            })?;
        }
    }

    Ok(compiled_count)
}

/// Complete set of compiled `.ctbnbdl` bundle buffers (`unsplit`, `active`, and `history`)
/// together with each node's canonical Git-style chained `Dc 545` section SHA-256 digest.
#[derive(Debug, Clone)]
pub struct CompiledGraphBundleSets {
    /// Tracked unsplit append-friendly `.ctbnbdl` bundles (no `Dc 641` watermark; Markdown on first fragment).
    pub unsplit_bundles: Vec<(u128, Vec<u8>)>,
    /// Live active `.ctbnbdl` bundles (`Dc 641` watermark; Markdown on first fragment; canonical `PreviousSectionDigest`s).
    pub active_bundles: Vec<(u128, Vec<u8>)>,
    /// Historical inactive `.ctbnbdl` bundles (`Dc 641` watermark; no Markdown; canonical `PreviousSectionDigest`s).
    pub history_bundles: Vec<(u128, Vec<u8>)>,
    /// Canonical `(node_id, section_sha256)` list across all `nodes` in ascending ID order.
    pub node_digests: Vec<(u128, [u8; 32])>,
}

/// Encodes `nodes` once into canonical chained sections and packs them into `unsplit`,
/// `split/live`, and `split/history` `.ctbnbdl` bundle sets plus the `(node_id, sha256)` list.
pub fn encode_all_graph_bundle_sets_with_limits(
    nodes: &[LedgerNode],
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
) -> Result<CompiledGraphBundleSets> {
    if nodes.is_empty() {
        return Ok(CompiledGraphBundleSets {
            unsplit_bundles: Vec::new(),
            active_bundles: Vec::new(),
            history_bundles: Vec::new(),
            node_digests: Vec::new(),
        });
    }
    let sections = pre_encode_chained_node_sections(nodes, framing)?;
    let node_digests: Vec<(u128, [u8; 32])> = sections
        .iter()
        .map(|s| (s.id, s.section_digest))
        .collect();
    let unsplit_bundles = pack_pre_encoded_sections_into_bundles(
        sections.iter(),
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        None,
        true,
    )?;

    let most_recent_node_id = nodes.iter().map(|n| n.id).max();
    let active_ids = compute_active_node_ids_with(nodes, framing);
    let active_bundles = pack_pre_encoded_sections_into_bundles(
        sections.iter().filter(|s| active_ids.contains(&s.id)),
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        most_recent_node_id,
        true,
    )?;
    let history_bundles = pack_pre_encoded_sections_into_bundles(
        sections.iter().filter(|s| !active_ids.contains(&s.id)),
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        most_recent_node_id,
        false,
    )?;

    Ok(CompiledGraphBundleSets {
        unsplit_bundles,
        active_bundles,
        history_bundles,
        node_digests,
    })
}

/// Compiles all `.ctbnodes` chunk files in `src_dir` into:
/// 1. Unsplit append-friendly `.ctbnbdl` bundle files directly in `bundles_dir`
///    (containing all `LedgerNode`s in ascending ID order without a `Dc 641` watermark header,
///    with bootstrap Markdown on the first fragment),
/// 2. Live (active) `.ctbnbdl` bundle files in `bundles_dir/split/live/` (with `Dc 641` watermark
///    and bootstrap Markdown on the first fragment),
/// 3. Historical (inactive) `.ctbnbdl` bundle files in `bundles_dir/split/history/` (with `Dc 641`
///    watermark and no bootstrap Markdown), and
/// 4. Git-tracked append-only 100-node `.sha256` checksum lists in `graph-checksums/` (when
///    `framing.previous_section_digest.is_some()`).
///
/// Returns `(unsplit_written, live_written, history_written)`.
pub fn compile_graph_bundles_from_ctbnodes_dir_with_limits(
    src_dir: &Path,
    bundles_dir: &Path,
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
) -> Result<(usize, usize, usize)> {
    if !src_dir.is_dir() {
        return Ok((0, 0, 0));
    }
    let nodes = load_ledger_nodes_from_dir(src_dir)?;
    let sets = encode_all_graph_bundle_sets_with_limits(
        &nodes,
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
    )?;
    let unsplit_written = write_ctbnbdl_bundles_to_dir_with_framing(
        bundles_dir,
        &sets.unsplit_bundles,
        true,
        Some(framing),
    )?;

    let split_live_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR);
    let live_written = write_ctbnbdl_bundles_to_dir_with_framing(
        &split_live_dir,
        &sets.active_bundles,
        true,
        Some(framing),
    )?;
    let split_history_dir =
        bundles_dir.join(GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR);
    let history_written = write_ctbnbdl_bundles_to_dir_with_framing(
        &split_history_dir,
        &sets.history_bundles,
        true,
        Some(framing),
    )?;

    if framing.previous_section_digest.is_some() {
        let checksums_dir = checksums_dir_for_bundles_dir(bundles_dir);
        write_node_checksums_to_dir(&checksums_dir, &sets.node_digests)?;
    }

    Ok((unsplit_written, live_written, history_written))
}

/// Same as [`compile_graph_bundles_from_ctbnodes_dir_with_limits`] using default
/// `MAX_NODES_PER_BUNDLE` and `MAX_BYTES_PER_BUNDLE` limits.
pub fn compile_graph_bundles_from_ctbnodes_dir(
    src_dir: &Path,
    bundles_dir: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<(usize, usize, usize)> {
    compile_graph_bundles_from_ctbnodes_dir_with_limits(
        src_dir,
        bundles_dir,
        framing,
        MAX_NODES_PER_BUNDLE,
        MAX_BYTES_PER_BUNDLE,
    )
}

/// Compiles all `.ctbnodes` chunk files in `src_dir` into grouped active `.ctbnbdl` bundle files
/// in `dst_dir` using custom node-count and byte-size limits, removing any stale `.ctbnodes`
/// or obsolete `.ctbnbdl` files in `dst_dir`.
///
/// When `src_dir == dst_dir` (e.g., `assets/data/graph`), this delegates to
/// [`compile_graph_bundles_from_ctbnodes_dir_with_limits`] targeting
/// `bundles_dir_for_graph_dir(src_dir)` (`assets/data/graph-bundles/` and `split/{live,history}/`).
///
/// Returns the number of primary `.ctbnbdl` files written or updated.
pub fn compile_ctbnodes_dir_to_ctbnbdl_with_limits(
    src_dir: &Path,
    dst_dir: &Path,
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
) -> Result<usize> {
    if !src_dir.is_dir() {
        return Ok(0);
    }

    let is_same_dir = if let (Ok(c_src), Ok(c_dst)) =
        (src_dir.canonicalize(), dst_dir.canonicalize())
    {
        c_src == c_dst
    } else {
        src_dir == dst_dir
    };

    if is_same_dir {
        let bundles_dir = bundles_dir_for_graph_dir(src_dir);
        let (unsplit_written, _, _) =
            compile_graph_bundles_from_ctbnodes_dir_with_limits(
                src_dir,
                &bundles_dir,
                framing,
                max_nodes_per_bundle,
                max_bytes_per_bundle,
            )?;
        return Ok(unsplit_written);
    }

    std::fs::create_dir_all(dst_dir).with_context(|| {
        format!(
            "Failed to create destination directory {}",
            dst_dir.display()
        )
    })?;

    let nodes = load_ledger_nodes_from_dir(src_dir)?;
    let most_recent_node_id = nodes.iter().map(|n| n.id).max();
    let sections = pre_encode_chained_node_sections(&nodes, framing)?;
    let active_ids = compute_active_node_ids_with(&nodes, framing);
    let active_bundles = pack_pre_encoded_sections_into_bundles(
        sections.iter().filter(|s| active_ids.contains(&s.id)),
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        most_recent_node_id,
        true,
    )?;
    write_ctbnbdl_bundles_to_dir(dst_dir, &active_bundles, true)
}

/// Compiles all `.ctbnodes` chunk files in `src_dir` into grouped active `.ctbnbdl` bundle files
/// in `dst_dir` (up to `MAX_NODES_PER_BUNDLE` = 1,000,000 nodes or `MAX_BYTES_PER_BUNDLE` = 50 MB
/// per bundle), removing any stale `.ctbnodes` or obsolete `.ctbnbdl` files in `dst_dir`.
///
/// When `src_dir == dst_dir` (e.g., `assets/data/graph`), this also compiles all filtered-out
/// inactive (superseded/retracted) nodes into `dst_dir.join("system")`.
///
/// Returns the number of active `.ctbnbdl` files written or updated in `dst_dir`.
pub fn compile_ctbnodes_dir_to_ctbnbdl(
    src_dir: &Path,
    dst_dir: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<usize> {
    compile_ctbnodes_dir_to_ctbnbdl_with_limits(
        src_dir,
        dst_dir,
        framing,
        MAX_NODES_PER_BUNDLE,
        MAX_BYTES_PER_BUNDLE,
    )
}

/// Compiles all filtered-out inactive (superseded/retracted) nodes from `.ctbnodes` chunk files
/// in `src_dir` into grouped `.ctbnbdl` bundle files in `history_dst_dir` using custom
/// node-count and byte-size limits.
///
/// Returns the number of `.ctbnbdl` files written or updated in `history_dst_dir`.
pub fn compile_inactive_ctbnodes_dir_to_ctbnbdl_with_limits(
    src_dir: &Path,
    history_dst_dir: &Path,
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
) -> Result<usize> {
    if !src_dir.is_dir() {
        return Ok(0);
    }
    let nodes = load_ledger_nodes_from_dir(src_dir)?;
    let most_recent_node_id = nodes.iter().map(|n| n.id).max();
    let sections = pre_encode_chained_node_sections(&nodes, framing)?;
    let active_ids = compute_active_node_ids_with(&nodes, framing);
    let inactive_bundles = pack_pre_encoded_sections_into_bundles(
        sections.iter().filter(|s| !active_ids.contains(&s.id)),
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        most_recent_node_id,
        false,
    )?;
    write_ctbnbdl_bundles_to_dir(history_dst_dir, &inactive_bundles, true)
}

/// Compiles all filtered-out inactive (superseded/retracted) nodes from `.ctbnodes` chunk files
/// in `src_dir` into grouped `.ctbnbdl` bundle files in `history_dst_dir` (up to
/// `MAX_NODES_PER_BUNDLE` = 1,000,000 nodes or `MAX_BYTES_PER_BUNDLE` = 50 MB per bundle).
///
/// Returns the number of `.ctbnbdl` files written or updated in `history_dst_dir`.
pub fn compile_inactive_ctbnodes_dir_to_ctbnbdl(
    src_dir: &Path,
    history_dst_dir: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<usize> {
    compile_inactive_ctbnodes_dir_to_ctbnbdl_with_limits(
        src_dir,
        history_dst_dir,
        framing,
        MAX_NODES_PER_BUNDLE,
        MAX_BYTES_PER_BUNDLE,
    )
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

    fn test_framing() -> CtbnbdlFramingDcs {
        CtbnbdlFramingDcs {
            begin_node: DcShorthand::Short(617),
            end_node: DcShorthand::Short(618),
            begin_checksummed_section: DcShorthand::Short(543),
            end_checksummed_section: DcShorthand::Short(544),
            section_digest: DcShorthand::Short(545),
            previous_section_digest: Some(DcShorthand::Short(1964)),
            begin_time_moment: DcShorthand::Short(390),
            end_time_moment: DcShorthand::Short(391),
            section_node_creation_time: Some(DcShorthand::Short(1941)),
            ns_since_epoch_format: DcShorthand::Format(487),
            sha256_format: DcShorthand::Format(245),
            escape: DcShorthand::Short(255),
            evaluate_as_atom: DcShorthand::Short(616),
            has_a: DcShorthand::Short(584),
            has_value: DcShorthand::Short(610),
            preferred: DcShorthand::Short(570),
            supersedes: DcShorthand::Short(591),
            retracts: DcShorthand::Short(592),
            enclosing_document: DcShorthand::Short(615),
            is_instance_of: DcShorthand::Short(586),
            is_subtype_of: DcShorthand::Short(587),
            is_based_on: DcShorthand::Short(588),
            is_deprecated: DcShorthand::Short(589),
            is_closing_delimiter_for: DcShorthand::Short(590),
            is_associated_with: DcShorthand::Short(605),
            is_deterministic: Some(DcShorthand::Short(2736)),
        }
    }


    #[test]
    fn test_for_each_dc_643_ranges_and_quoted_delimiters_roundtrip()
    -> Result<()> {
        let framing = test_framing();
        let base = SYSTEM_REGION_START + 500;

        // 1. Single contiguous run of >= 3 Long IDs coalesces into compact 8-token `638 ... 643 640 l<s> l<e>`.
        let contiguous_longs = vec![
            DcShorthand::Long(base),
            DcShorthand::Long(base + 1),
            DcShorthand::Long(base + 2),
            DcShorthand::Long(base + 3),
        ];
        let enc_single_range = encode_for_each_statement_tokens_with(
            DcShorthand::Short(584),
            DcShorthand::Short(639),
            DcShorthand::Short(635),
            DcShorthand::Short(640),
            &contiguous_longs,
            framing,
        );
        assert_eq!(
            enc_single_range,
            vec![
                DcShorthand::Short(638),
                DcShorthand::Short(584),
                DcShorthand::Short(639),
                DcShorthand::Short(635),
                DcShorthand::Short(643),
                DcShorthand::Short(640),
                DcShorthand::Long(base),
                DcShorthand::Long(base + 3),
            ]
        );
        let (_, _, _, _, parsed_longs) =
            parse_for_each_statement_tokens_with(&enc_single_range, framing)
                .context("Failed to parse single Dc 643 range")?;
        assert_eq!(parsed_longs, contiguous_longs);

        // 2. Mixed Unicode runs + singletons + literal `Dc 643` / `Dc 311` / `Dc 312` atoms roundtrip without collision.
        let mixed_targets = vec![
            DcShorthand::Unicode(0x41),
            DcShorthand::Unicode(0x42),
            DcShorthand::Unicode(0x43),
            DcShorthand::Unicode(0x5F),
            DcShorthand::Short(643),
            DcShorthand::Short(312),
            DcShorthand::Short(311),
            DcShorthand::Format(10),
            DcShorthand::Format(11),
            DcShorthand::Format(12),
        ];
        let enc_mixed = encode_for_each_statement_tokens_with(
            DcShorthand::Short(586),
            DcShorthand::Short(639),
            DcShorthand::Long(base),
            DcShorthand::Short(640),
            &mixed_targets,
            framing,
        );
        let (_, _, _, list_ty, parsed_mixed) =
            parse_for_each_statement_tokens_with(&enc_mixed, framing)
                .context("Failed to parse mixed Dc 643 + quoted atoms list")?;
        assert_eq!(list_ty, DcShorthand::Short(640));
        assert_eq!(parsed_mixed, mixed_targets);

        // 3. Exclusive endpoints (`Dc 644`) narrow `u40..u44` open interval to `u41..=u43`.
        let excl_tokens = vec![
            DcShorthand::Short(638),
            DcShorthand::Short(586),
            DcShorthand::Short(639),
            DcShorthand::Long(base),
            DcShorthand::Short(643),
            DcShorthand::Short(640),
            DcShorthand::Short(644),
            DcShorthand::Unicode(0x40),
            DcShorthand::Short(644),
            DcShorthand::Unicode(0x44),
        ];
        let (_, _, _, _, parsed_excl) =
            parse_for_each_statement_tokens_with(&excl_tokens, framing)
                .context("Failed to parse Dc 644 exclusive range bounds")?;
        assert_eq!(
            parsed_excl,
            vec![
                DcShorthand::Unicode(0x41),
                DcShorthand::Unicode(0x42),
                DcShorthand::Unicode(0x43),
            ]
        );

        // 4. Non-`640` list type (`275` `*`) does NOT treat `643 ...` as an `Atom Dc` sub-range (no collision).
        let non_atom_list = vec![
            DcShorthand::Short(638),
            DcShorthand::Short(586),
            DcShorthand::Short(639),
            DcShorthand::Long(base),
            DcShorthand::Short(310),
            DcShorthand::Short(275),
            DcShorthand::Short(643),
            DcShorthand::Short(640),
            DcShorthand::Unicode(0x41),
            DcShorthand::Unicode(0x5A),
            DcShorthand::Short(311),
        ];
        assert!(
            parse_for_each_statement_spans_with(&non_atom_list, framing)
                .is_none()
        );
        Ok(())
    }
}
