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

//! Open, self-delimited [`DcPinDescription`] (`Dc 1965`..`Dc 1966`) and
//! [`DcOptionalPinDescription`] projection and fail-closed enforcement.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Self-delimited, extensible graph and environment revision pin description
/// (`Dc 1965` `"Begin pin description"` .. `Dc 1966` `"End pin description"`).
#[derive(Debug, Clone, PartialEq, Eq, Default, crate::DcMixed)]
#[dc(begin = 1965, end = 1966)]
pub struct DcPinDescription {
    /// Optional System-block watermark (`Dc 641`).
    #[dc(641, omit_default)]
    pub system_block_most_recent_node_id: Option<DcChar>,
    /// Optional global-graph watermark (`Dc 1967`).
    #[dc(1967, omit_default)]
    pub global_graph_most_recent_node_id: Option<DcChar>,
    /// Unrecognized or future pin clauses (such as repeatable local/team graph pins)
    /// preserved losslessly on decode/encode and failing closed on enforcement.
    #[dc(extra)]
    pub extra_clauses: Vec<crate::DcOpaqueNode>,
}

impl DcPinDescription {
    /// Constructs a `DcPinDescription` pinning the System block to `l<node_id>`.
    #[must_use]
    pub const fn from_system_node_id(node_id: u128) -> Self {
        Self {
            system_block_most_recent_node_id: Some(DcChar::from_u128(node_id)),
            global_graph_most_recent_node_id: None,
            extra_clauses: Vec::new(),
        }
    }

    /// Returns `true` when no known or extension pin clauses are present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.system_block_most_recent_node_id.is_none()
            && self.global_graph_most_recent_node_id.is_none()
            && self.extra_clauses.is_empty()
    }

    /// Validates all clauses in `self` against `seed_graph`, failing closed on
    /// any unrecognized `extra_clauses`, out-of-range block IDs, inconsistent
    /// `system > global` watermarks, or watermarks exceeding `seed_graph`.
    ///
    /// Returns the effective System-block watermark ceiling when present.
    ///
    /// # Errors
    /// Returns an error if any pin clause is invalid, unrecognized, or cannot
    /// be satisfied by `seed_graph`.
    pub fn validate_enforceable(
        &self,
        seed_graph: Option<&ctb_formats_dcdata::seed_graph::SeedGraphIndex>,
    ) -> Result<Option<u128>> {
        use ctb_formats_dcdata::global_graph_layout::{
            SYSTEM_REGION_END, SYSTEM_REGION_START,
            unsupported_graph_block_description,
        };

        if let Some(first_extra) = self.extra_clauses.first() {
            bail!(
                "Unrecognized pin clause {} in Dc 1965..Dc 1966 pin_description: execution fails closed when active pin constraints cannot be enforced",
                first_extra.head_dc
            );
        }

        let sys_id = if let Some(sys_dc) = self.system_block_most_recent_node_id
        {
            let id = sys_dc.to_u128();
            if let Some(block_desc) = unsupported_graph_block_description(id) {
                bail!(
                    "Unsupported graph block pin in Dc 641: node ID l{id} targets {block_desc}"
                );
            }
            ensure!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&id),
                "Invalid System-block most recent node ID l{id} for Dc 641: expected System block range {SYSTEM_REGION_START}..={SYSTEM_REGION_END}"
            );
            if let Some(sg) = seed_graph
                && let Some(wm) = sg.system_block_most_recent_node_id()
            {
                ensure!(
                    id <= wm,
                    "Dc 641 System-block pin l{id} exceeds active System graph snapshot l{wm}"
                );
            }
            Some(id)
        } else {
            None
        };

        let glob_id = if let Some(glob_dc) =
            self.global_graph_most_recent_node_id
        {
            let id = glob_dc.to_u128();
            ensure!(
                id >= SYSTEM_REGION_START,
                "Invalid global-graph most recent node ID l{id} for Dc 1967: expected global graph node ID >= {SYSTEM_REGION_START}"
            );
            ensure!(
                id <= SYSTEM_REGION_END,
                "Global-graph pin l{id} in Dc 1967 targets global-graph blocks above System block ({SYSTEM_REGION_END}) that are not available in the current graph snapshot"
            );
            if let Some(s) = sys_id {
                ensure!(
                    s <= id,
                    "System-block pin l{s} exceeds global-graph pin l{id} in Dc 1965..Dc 1966 pin_description"
                );
            }
            if let Some(sg) = seed_graph
                && let Some(wm) = sg.system_block_most_recent_node_id()
            {
                ensure!(
                    id <= wm,
                    "Dc 1967 global-graph pin l{id} exceeds active System graph snapshot l{wm}"
                );
            }
            Some(id)
        } else {
            None
        };

        Ok(sys_id.or(glob_id))
    }

    /// Encodes `self` as Document Characters suitable for `target_resolver`:
    /// `[Dc 1965, ..., Dc 1966]` whenever `target_resolver` defines `Dc 1965`,
    /// or historical `[Dc 641, l<sys_id>]` strictly when targeting a frozen
    /// pre-cutover snapshot that predates `Dc 1965`.
    ///
    /// # Errors
    /// Returns an error if `self` is empty or fails enforcement against
    /// `target_resolver`, or if a frozen pre-cutover snapshot is given non-641
    /// clauses.
    pub fn encode_tokens_for_resolver(
        &self,
        target_resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Vec<DcChar>> {
        let eff_sys =
            self.validate_enforceable(target_resolver.seed_graph())?;
        let Some(sys_id) = eff_sys else {
            bail!(
                "Cannot encode empty DcPinDescription as an active [pin_description]"
            );
        };
        if target_resolver
            .closer_for_opener(&CharTarget::Dc(1965))
            .is_some()
        {
            let mut mstr = DcMstring::new();
            crate::DcMixedEncode::encode_dc_mixed(self, &mut mstr)?;
            Ok(mstr.to_dc_string()?.chars().collect())
        } else {
            ensure!(
                self.global_graph_most_recent_node_id.is_none()
                    && self.extra_clauses.is_empty(),
                "Pre-cutover target snapshot does not support Dc 1967 or extension clauses in [pin_description]"
            );
            Ok(vec![
                ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar::from_u128(sys_id),
            ])
        }
    }
}

/// Optional [`DcPinDescription`] encoded without `Dc 315` (`OptionalPresent`),
/// matching `: ~ ([pin_description] | [absent])` (such as `Dc 1946`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DcOptionalPinDescription(pub Option<DcPinDescription>);

impl crate::DcForgivingDefault for DcOptionalPinDescription {
    fn dc_forgiving_default() -> Self {
        Self(None)
    }
}

impl crate::DcMixedEncode for DcOptionalPinDescription {
    fn encode_dc_mixed_to(
        &self,
        mst: &mut crate::DcWriter<'_>,
    ) -> Result<()> {
        match &self.0 {
            Some(pin) => pin.encode_dc_mixed_to(mst),
            None => mst.push_char(ctb_formats_dcdata::dc::DC_OPTIONAL_ABSENT),
        }
    }

    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &SharedValueContext,
    ) -> Result<()> {
        match &self.0 {
            Some(pin) => pin.encode_dc_mixed_to_with_context(mst, context),
            None => mst.push_char(ctb_formats_dcdata::dc::DC_OPTIONAL_ABSENT),
        }
    }
}

impl crate::DcMixedDecode for DcOptionalPinDescription {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let node = ctx.node(node_id)?;
        match &node.kind {
            DcSyntaxKind::Atom(ch)
                if ctx.token_fills_role(*ch, DcRole::OptionalAbsent) =>
            {
                Ok(Self(None))
            }
            DcSyntaxKind::Tagged { tag, args }
                if ctx.token_fills_role(*tag, DcRole::OptionalPresent) =>
            {
                let Some(&inner_id) = args.first() else {
                    bail!(
                        "OptionalPresent missing inner [pin_description] operand"
                    );
                };
                Ok(Self(Some(DcPinDescription::decode_dc_node(ctx, inner_id)?)))
            }
            _ => Ok(Self(Some(DcPinDescription::decode_dc_node(
                ctx, node_id,
            )?))),
        }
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
    use crate::DcMixedEncode;

    #[crate::ctb_test]
    fn test_dc_pin_description_roundtrip_header_and_fail_closed_clauses()
    -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let sg = ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?;
        let head_wm = sg
            .system_block_most_recent_node_id()
            .context("Expected System-block watermark")?;

        // 1. Canonical System + Global pin roundtrip and strict document decode.
        let pin = DcPinDescription {
            system_block_most_recent_node_id: Some(DcChar::from_u128(head_wm)),
            global_graph_most_recent_node_id: Some(DcChar::from_u128(head_wm)),
            extra_clauses: Vec::new(),
        };
        let mut encoded = DcMstring::new();
        pin.encode_dc_mixed(&mut encoded)?;
        let decoded: DcPinDescription = encoded.decode(&strict)?;
        assert_eq!(decoded, pin);
        assert_eq!(decoded.validate_enforceable(Some(sg))?, Some(head_wm));

        // 2. Typed single-value document stamped with leading `1965..1966` header strips cleanly.
        let mut stamped = DcMstring::new();
        stamped.push_pin_description(&DcPinDescription::from_system_node_id(
            head_wm,
        ))?;
        77u32.encode_dc_mixed(&mut stamped)?;
        let val: u32 = stamped.decode(&strict)?;
        assert_eq!(val, 77u32);

        // 3. Unknown future pin clauses round-trip losslessly under strict projection,
        //    and fail closed on enforcement and header-pin binding.
        let mut with_extra_raw = DcMstring::new();
        with_extra_raw.push_char(ctb_formats_dcdata::dc::DC_BEGIN_PIN_DESCRIPTION);
        with_extra_raw.push_char(
            ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        );
        with_extra_raw.push_char(DcChar::from_u128(head_wm));
        // Future/repeatable extra clause inside open 1965..1966 container:
        with_extra_raw.push_char(DcChar::from_short(327));
        42u64.encode_dc_mixed(&mut with_extra_raw)?;
        with_extra_raw.push_char(DcChar::from_short(327));
        99u64.encode_dc_mixed(&mut with_extra_raw)?;
        with_extra_raw.push_char(ctb_formats_dcdata::dc::DC_END_PIN_DESCRIPTION);

        let decoded_extra: DcPinDescription = with_extra_raw.decode(&strict)?;
        assert_eq!(decoded_extra.extra_clauses.len(), 2);
        assert!(decoded_extra.validate_enforceable(Some(sg)).is_err());

        let mut reencoded_extra = DcMstring::new();
        decoded_extra.encode_dc_mixed(&mut reencoded_extra)?;
        assert_eq!(reencoded_extra.as_bytes(), with_extra_raw.as_bytes());

        // Header position with unknown clause remains syntactically valid for lossless CST/struct
        // inspection while `extract_pin_node_id_from_pin_description` (`Dc 1938`) and
        // `validate_enforceable` fail closed on enforcement.
        let mut doc_with_unknown_header_pin = with_extra_raw.clone();
        doc_with_unknown_header_pin.push_char(DcChar::from_short(517));
        let mut header_nav =
            DcDocumentNavigator::from_mstr(&doc_with_unknown_header_pin);
        assert_eq!(header_nav.document_most_recent_node_id(), Some(head_wm));
        header_nav.validate_document(&strict)?;
        let extra_pin_chars: Vec<DcChar> =
            with_extra_raw.to_dc_string()?.chars().collect();
        assert!(
            crate::navigator::extract_pin_node_id_from_pin_description(
                &extra_pin_chars,
                default_syntax_resolver().as_ref(),
                None,
            )
            .is_err()
        );

        Ok(())
    }
}
