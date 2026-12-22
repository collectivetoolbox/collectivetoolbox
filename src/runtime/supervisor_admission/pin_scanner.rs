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

//! Frozen `BootstrapKernelVersion::V1` privilege-elevation and `Dc 641` pin framing scanners.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl SystemSupervisorAdmission {
    /// Verifies that an ordinary user document does not attempt to claim System supervisor
    /// privilege.
    ///
    /// An ordinary document's leading `Dc 641` graph pin or reference to `supervisor_entry_dc`
    /// is **not** an elevation attempt: valid pinned ordinary documents and ordinary documents
    /// referencing `supervisor_entry_dc` execute normally without supervisor authority.
    /// Actual attempts by an ordinary document to assert workspace supervisor role
    /// (`Dc 527 "Execution environment process role is workspace supervisor"` = `Dc 517 "Boolean true"`)
    /// or inline bundled seed-graph provenance (`Dc 635` = `Dc 636`) are denied.
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc_tokens` explicitly claims supervisor privilege.
    pub fn verify_ordinary_document_cannot_elevate(
        ordinary_doc_tokens: &[DcShorthand],
        _supervisor_entry_dc: DcChar,
    ) -> Result<()> {
        let role_supervisor = DcShorthand::Short(527);
        let bool_true =
            DcShorthand::from_global_id(dc::DC_BOOLEAN_TRUE.to_u128());
        let seed_source = DcShorthand::from_global_id(
            dc::DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE.to_u128(),
        );
        let bundled_csv = DcShorthand::from_global_id(
            dc::DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE.to_u128(),
        );
        let mut idx = 0usize;
        while let Some(&a) = ordinary_doc_tokens.get(idx) {
            if a == DcShorthand::Short(255) {
                idx = idx.saturating_add(2);
                continue;
            }
            if a == DcShorthand::Short(2239) {
                let step = if ordinary_doc_tokens.get(idx.saturating_add(1))
                    == Some(&DcShorthand::Short(255))
                {
                    3
                } else {
                    2
                };
                idx = idx.saturating_add(step);
                continue;
            }
            if a == DcShorthand::Short(203) {
                idx = idx.saturating_add(1);
                let mut depth = 1usize;
                while let Some(&inner) = ordinary_doc_tokens.get(idx) {
                    if inner == DcShorthand::Short(255) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    if inner == DcShorthand::Short(203) {
                        depth = depth.saturating_add(1);
                    } else if inner == DcShorthand::Short(204) {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            idx = idx.saturating_add(1);
                            break;
                        }
                    }
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            let closer = match a {
                DcShorthand::Short(260) => Some(DcShorthand::Short(261)),
                DcShorthand::Short(270) => Some(DcShorthand::Short(271)),
                DcShorthand::Short(246 | 247) => Some(DcShorthand::Short(248)),
                DcShorthand::Short(249 | 250) => Some(DcShorthand::Short(251)),
                _ => None,
            };
            if let Some(end_sh) = closer {
                idx = idx.saturating_add(1);
                while let Some(&inner) = ordinary_doc_tokens.get(idx) {
                    if inner == DcShorthand::Short(255) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    if inner == DcShorthand::Short(2239) {
                        let step = if ordinary_doc_tokens
                            .get(idx.saturating_add(1))
                            == Some(&DcShorthand::Short(255))
                        {
                            3
                        } else {
                            2
                        };
                        idx = idx.saturating_add(step);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if inner == end_sh {
                        break;
                    }
                }
                continue;
            }
            if let Some(&b) = ordinary_doc_tokens.get(idx.saturating_add(1)) {
                if a == role_supervisor && b == bool_true {
                    bail!(
                        "Ordinary user document cannot elevate privilege by asserting Dc 527 (Execution environment process role is workspace supervisor) = true"
                    );
                }
                if a == seed_source && b == bundled_csv {
                    bail!(
                        "Ordinary user document cannot elevate privilege by asserting inline Dc 635/636 bundled seed-graph provenance"
                    );
                }
            }
            idx = idx.saturating_add(1);
        }
        Ok(())
    }

    /// Verifies that a raw [`DcMstr`] ordinary document does not attempt to claim System
    /// supervisor privilege.
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc` contains an inline supervisor privilege claim.
    pub fn verify_ordinary_dc_document_cannot_elevate(
        ordinary_doc: &DcMstr,
        supervisor_entry_dc: DcChar,
    ) -> Result<()> {
        use ctb_formats_dcstring::DcMixedChunk;

        let mut tokens = Vec::new();
        for chunk in ordinary_doc.chunks() {
            match chunk {
                DcMixedChunk::Text(text) => {
                    for ch in text.chars() {
                        tokens
                            .push(DcShorthand::from_global_id(ch.to_u128()));
                    }
                }
                DcMixedChunk::Binary { .. }
                | DcMixedChunk::BinaryWithMetadata { .. } => {
                    tokens.push(DcShorthand::Short(203));
                    tokens.push(DcShorthand::Short(204));
                }
            }
        }
        Self::verify_ordinary_document_cannot_elevate(
            &tokens,
            supervisor_entry_dc,
        )
    }

    fn extract_frozen_pin_atom_at(
        chars: &[DcChar],
        tag_idx: usize,
        tag_label: &str,
    ) -> Result<(usize, u128)> {
        let second = chars
            .get(tag_idx.saturating_add(1))
            .copied()
            .with_context(|| {
                format!("Missing node ID operand after {tag_label}")
            })?;
        match second.to_short_dc() {
            Some(255) => {
                let third = chars
                    .get(tag_idx.saturating_add(2))
                    .copied()
                    .with_context(|| {
                        format!("Dangling escape in {tag_label} pin clause")
                    })?;
                Ok((3usize, third.to_u128()))
            }
            Some(2239) => {
                let third = chars
                    .get(tag_idx.saturating_add(2))
                    .copied()
                    .with_context(|| {
                        format!(
                            "Dangling Dc 2239 atom quote in {tag_label} pin clause"
                        )
                    })?;
                if third.to_short_dc() == Some(255) {
                    let fourth = chars
                        .get(tag_idx.saturating_add(3))
                        .copied()
                        .with_context(|| {
                            format!(
                                "Dangling escape after Dc 2239 in {tag_label} pin clause"
                            )
                        })?;
                    Ok((4usize, fourth.to_u128()))
                } else {
                    Ok((3usize, third.to_u128()))
                }
            }
            Some(203 | 613 | 616 | 1966) => {
                bail!(
                    "Malformed [pin_description] at {tag_label} in document: non-atomic or missing operand"
                );
            }
            _ => Ok((2usize, second.to_u128())),
        }
    }

    /// Scans `doc` Dc-by-Dc under the permanently frozen
    /// `BootstrapKernelVersion::V1` Short-Dc framing rules (skipping escaped
    /// tokens, atom quotes, literal strings, identifiers, binary payloads, and
    /// source comments without consulting `HEAD` syntax roles) to locate the
    /// first unquoted `Dc 1965..1966` `[pin_description]` or standalone `Dc 641`
    /// System-block revision pin, returning `(canonical_pin_tokens, pin_node_id)`.
    ///
    /// # Errors
    /// Returns an error if `doc` contains invalid DcTF bytes, an unrecognized
    /// clause inside `Dc 1965..1966`, or a malformed pin watermark.
    pub fn scan_first_pin_description(
        doc: &DcMstr,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
    ) -> Result<Option<(Vec<DcChar>, u128)>> {
        use ctb_formats_dcstring::DcMixedChunk;
        use ctb_formats_dcstring::global_graph_layout::{
            SYSTEM_REGION_END, SYSTEM_REGION_START,
            unsupported_graph_block_description,
        };
        use ctb_formats_dcstring::syntax::CharTarget;

        let mut chars: Vec<DcChar> = Vec::new();
        for chunk in doc.chunks() {
            match chunk {
                DcMixedChunk::Text(text) => {
                    chars.extend(text.chars());
                }
                DcMixedChunk::Binary { .. }
                | DcMixedChunk::BinaryWithMetadata { .. } => {
                    chars.push(DcChar::from_short(203));
                    chars.push(DcChar::from_short(204));
                }
            }
        }
        let resolver_has_1965 = resolver
            .closer_for_opener(&CharTarget::Dc(1965))
            .is_some();
        let mut idx = 0usize;
        while let Some(&ch) = chars.get(idx) {
            match ch.to_short_dc() {
                Some(255) => {
                    idx = idx.saturating_add(2);
                    continue;
                }
                Some(2239) => {
                    let step = if chars
                        .get(idx.saturating_add(1))
                        .and_then(|nx| nx.to_short_dc())
                        == Some(255)
                    {
                        3
                    } else {
                        2
                    };
                    idx = idx.saturating_add(step);
                    continue;
                }
                Some(203) => {
                    idx = idx.saturating_add(1);
                    let mut depth = 1usize;
                    while let Some(&inner_ch) = chars.get(idx) {
                        match inner_ch.to_short_dc() {
                            Some(255) => {
                                idx = idx.saturating_add(2);
                                continue;
                            }
                            Some(203) => {
                                depth = depth.saturating_add(1);
                            }
                            Some(204) => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    idx = idx.saturating_add(1);
                                    break;
                                }
                            }
                            _ => {}
                        }
                        idx = idx.saturating_add(1);
                    }
                    continue;
                }
                Some(open_short @ (260 | 270 | 246 | 247 | 249 | 250)) => {
                    let closer_short = match open_short {
                        260 => 261,
                        270 => 271,
                        246 | 247 => 248,
                        _ => 251,
                    };
                    idx = idx.saturating_add(1);
                    while let Some(&inner_ch) = chars.get(idx) {
                        match inner_ch.to_short_dc() {
                            Some(255) => {
                                idx = idx.saturating_add(2);
                                continue;
                            }
                            Some(2239) => {
                                let step = if chars
                                    .get(idx.saturating_add(1))
                                    .and_then(|nx| nx.to_short_dc())
                                    == Some(255)
                                {
                                    3
                                } else {
                                    2
                                };
                                idx = idx.saturating_add(step);
                                continue;
                            }
                            Some(s) if s == closer_short => {
                                idx = idx.saturating_add(1);
                                break;
                            }
                            _ => {
                                idx = idx.saturating_add(1);
                            }
                        }
                    }
                    continue;
                }
                Some(1965) => {
                    let start_idx = idx;
                    idx = idx.saturating_add(1);
                    let mut sys_pin: Option<u128> = None;
                    let mut glob_pin: Option<u128> = None;
                    let mut closed = false;
                    while let Some(&inner_ch) = chars.get(idx) {
                        match inner_ch.to_short_dc() {
                            Some(1966) => {
                                idx = idx.saturating_add(1);
                                closed = true;
                                break;
                            }
                            Some(641) => {
                                ensure!(
                                    sys_pin.is_none(),
                                    "Duplicate Dc 641 clause in Dc 1965..Dc 1966 pin_description"
                                );
                                let (clause_len, pin_id) =
                                    Self::extract_frozen_pin_atom_at(
                                        &chars, idx, "Dc 641",
                                    )?;
                                if let Some(block_desc) =
                                    unsupported_graph_block_description(pin_id)
                                {
                                    bail!(
                                        "Unsupported graph block pin in Dc 641: node ID l{pin_id} targets {block_desc}"
                                    );
                                }
                                ensure!(
                                    (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                                        .contains(&pin_id),
                                    "Invalid System-block most recent node ID {pin_id} for Dc 641: expected System block range {SYSTEM_REGION_START}..={SYSTEM_REGION_END}"
                                );
                                sys_pin = Some(pin_id);
                                idx = idx.saturating_add(clause_len);
                            }
                            Some(1967) => {
                                ensure!(
                                    glob_pin.is_none(),
                                    "Duplicate Dc 1967 clause in Dc 1965..Dc 1966 pin_description"
                                );
                                let (clause_len, glob_id) =
                                    Self::extract_frozen_pin_atom_at(
                                        &chars, idx, "Dc 1967",
                                    )?;
                                ensure!(
                                    glob_id >= SYSTEM_REGION_START,
                                    "Invalid global-graph most recent node ID {glob_id} for Dc 1967: expected global graph node ID >= {SYSTEM_REGION_START}"
                                );
                                ensure!(
                                    glob_id <= SYSTEM_REGION_END,
                                    "Global-graph pin l{glob_id} in Dc 1967 targets blocks above System block ({SYSTEM_REGION_END}) not available in current graph snapshot"
                                );
                                glob_pin = Some(glob_id);
                                idx = idx.saturating_add(clause_len);
                            }
                            _ => {
                                bail!(
                                    "Unrecognized pin clause {inner_ch} in Dc 1965..Dc 1966 pin_description: execution fails closed when active pin constraints cannot be enforced"
                                );
                            }
                        }
                    }
                    ensure!(
                        closed,
                        "Unclosed Dc 1965..Dc 1966 pin_description in document"
                    );
                    if let (Some(s), Some(g)) = (sys_pin, glob_pin) {
                        ensure!(
                            s <= g,
                            "System-block pin l{s} exceeds global-graph pin l{g} in Dc 1965..Dc 1966 pin_description"
                        );
                    }
                    let eff_pin = sys_pin.or(glob_pin).context(
                        "Empty Dc 1965..Dc 1966 pin_description in document",
                    )?;
                    let pin_tokens = if resolver_has_1965 {
                        chars
                            .get(start_idx..idx)
                            .context("Dc 1965..Dc 1966 slice out of bounds")?
                            .to_vec()
                    } else {
                        vec![
                            dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                            DcChar::from_u128(eff_pin),
                        ]
                    };
                    return Ok(Some((pin_tokens, eff_pin)));
                }
                Some(641) => {
                    let preceded_by_1938 = idx > 0
                        && chars
                            .get(idx.saturating_sub(1))
                            .copied()
                            .and_then(DcChar::to_short_dc)
                            == Some(1938);
                    let (pin_len, pin_id) =
                        Self::extract_frozen_pin_atom_at(&chars, idx, "Dc 641")?;
                    if let Some(block_desc) =
                        unsupported_graph_block_description(pin_id)
                    {
                        bail!(
                            "Unsupported graph block pin in Dc 641: node ID l{pin_id} targets {block_desc}"
                        );
                    }
                    ensure!(
                        (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                            .contains(&pin_id),
                        "Invalid System-block most recent node ID {pin_id} for Dc 641: expected System block range {SYSTEM_REGION_START}..={SYSTEM_REGION_END}"
                    );
                    if preceded_by_1938 {
                        let predates_1965 = resolver
                            .seed_graph()
                            .is_none_or(|sg| {
                                sg.query_raw_nodes_containing_all_tokens_at(
                                    &[DcShorthand::Short(1965)],
                                    None,
                                    1,
                                    Some(pin_id),
                                )
                                .is_empty()
                            });
                        ensure!(
                            predates_1965 || !resolver_has_1965,
                            "Bare Dc 641 is not a valid [pin_description] after Dc 1938; wrap pin clauses in Dc 1965..Dc 1966"
                        );
                    }
                    let pin_tokens = if resolver_has_1965 {
                        vec![
                            dc::DC_BEGIN_PIN_DESCRIPTION,
                            dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                            DcChar::from_u128(pin_id),
                            dc::DC_END_PIN_DESCRIPTION,
                        ]
                    } else {
                        chars
                            .get(idx..idx.saturating_add(pin_len))
                            .context("Truncated Dc 641 pin_description slice")?
                            .to_vec()
                    };
                    return Ok(Some((pin_tokens, pin_id)));
                }
                _ => {
                    idx = idx.saturating_add(1);
                }
            }
        }
        Ok(None)
    }

    /// Quotes `doc` as a typed Dc `[string]` literal (`Dc 260 "Begin literal value"`,
    /// `Dc 262 "Begin type definition"`, `Dc 264 "Built-in type identifier: String"`,
    /// `Dc 263 "End type definition"`, escaped payload, `Dc 261 "End literal value"`).
    ///
    /// # Errors
    /// Returns an error if `doc` contains malformed DcTF bytes.
    pub fn quote_dc_document_as_string_literal(
        doc: &DcMstr,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
    ) -> Result<Vec<DcChar>> {
        use ctb_formats_dcstring::DcCharExt;
        use ctb_formats_dcstring::syntax::DcRole;

        let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
        let mut out = Vec::with_capacity(chars.len().saturating_add(6));
        out.push(dc::DC_BEGIN_LITERAL);
        out.push(dc::DC_BEGIN_TYPE_DEF);
        out.push(dc::DC_TYPE_STRING);
        out.push(dc::DC_END_TYPE_DEF);
        for ch in chars {
            if ch.fills_role_with(DcRole::Escape, resolver)
                || ch.fills_role_with(DcRole::EndLiteral, resolver)
                || ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            {
                out.push(dc::DC_ESCAPE);
            }
            out.push(ch);
        }
        out.push(dc::DC_END_LITERAL);
        Ok(out)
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
mod tests {
    use super::*;
    use ctb_formats_dcstring::syntax::{
        CharTarget, DcRole, DcSyntaxRule, SyntaxPattern,
        default_syntax_resolver,
    };

    struct MutatedFramingRoleResolver;

    impl ctb_formats_dcstring::SyntaxRuleResolver for MutatedFramingRoleResolver {
        fn resolve_rule(&self, target: &CharTarget) -> Option<&DcSyntaxRule> {
            default_syntax_resolver().resolve_rule(target)
        }

        fn resolve_named_type(&self, name: &str) -> Option<&SyntaxPattern> {
            default_syntax_resolver().resolve_named_type(name)
        }

        fn matches_script(&self, script_name: &str, token: u128) -> bool {
            default_syntax_resolver().matches_script(script_name, token)
        }

        fn token_fills_role(&self, token: u128, role: DcRole) -> bool {
            // Reassign `'A'` (`0x41`) to `Escape` and `BeginBlockComment`: a HEAD-dependent
            // pin scanner would swallow or comment-out the immediately following `Dc 641`!
            if token == u128::from(b'A')
                && matches!(
                    role,
                    DcRole::Escape | DcRole::BeginBlockComment
                )
            {
                return true;
            }
            default_syntax_resolver().token_fills_role(token, role)
        }
    }

    #[crate::ctb_test]
    fn test_frozen_v1_pin_scanner_ignores_custom_resolver_role_overrides()
    -> Result<()> {
        let pin_id: u128 = 8_589_979_364;
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_char('A'));
        doc.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc.push_char(DcChar::from_u128(pin_id));
        doc.push_char(DcChar::from_char('Z'));

        let mutated = MutatedFramingRoleResolver;
        let scanned = SystemSupervisorAdmission::scan_first_pin_description(
            &doc,
            &mutated,
        )?;
        assert_eq!(
            scanned.map(|(_, id)| id),
            Some(pin_id),
            "Frozen V1 bootstrap pin scanner must not depend on HEAD DcRole mutations"
        );
        Ok(())
    }
}
