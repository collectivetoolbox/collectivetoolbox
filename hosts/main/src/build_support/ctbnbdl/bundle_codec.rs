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

//! Binary `.ctbnbdl` (`DCMM\x02` / `DCMM\x01`) bundle record encoder and resilient decoder.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Appends `tok` as an `[atom_dc]` token to `out`, escaping `Dc 203` (`Begin encapsulated binary data`),
/// `escape` (`Dc 255`), and `evaluate_as_atom` (`Dc 616`) with a leading `escape` (`Dc 255`).
pub fn push_atom_dc_with(
    out: &mut Vec<DcShorthand>,
    tok: DcShorthand,
    framing: CtbnbdlFramingDcs,
) {
    if tok == DcShorthand::Short(203)
        || tok == framing.escape
        || tok == framing.evaluate_as_atom
    {
        out.push(framing.escape);
    }
    out.push(tok);
}

pub(crate) fn push_for_each_target_atom_with(
    out: &mut Vec<DcShorthand>,
    tok: DcShorthand,
    framing: CtbnbdlFramingDcs,
) {
    if matches!(
        tok,
        DcShorthand::Short(4 | 310 | 311 | 312 | 643 | 644)
    ) {
        out.push(framing.escape);
        out.push(tok);
    } else {
        push_atom_dc_with(out, tok, framing);
    }
}

/// Consumes an `[atom_dc]` token at `*idx` from `tokens`, unescaping `255 203`, `255 255`,
/// and `255 616`.
#[must_use]
pub fn consume_atom_dc_with(
    tokens: &[DcShorthand],
    idx: &mut usize,
    framing: CtbnbdlFramingDcs,
) -> Option<DcShorthand> {
    let tok = *tokens.get(*idx)?;
    *idx = idx.saturating_add(1);
    if tok == framing.escape {
        let escaped = *tokens.get(*idx)?;
        if escaped == DcShorthand::Short(203)
            || escaped == framing.escape
            || escaped == framing.evaluate_as_atom
        {
            *idx = idx.saturating_add(1);
            Some(escaped)
        } else {
            None
        }
    } else if tok == framing.evaluate_as_atom {
        None
    } else {
        Some(tok)
    }
}

pub(crate) fn consume_for_each_target_atom_with(
    tokens: &[DcShorthand],
    idx: &mut usize,
    framing: CtbnbdlFramingDcs,
) -> Option<DcShorthand> {
    let tok = *tokens.get(*idx)?;
    *idx = idx.saturating_add(1);
    if tok == framing.escape {
        let escaped = *tokens.get(*idx)?;
        if escaped == DcShorthand::Short(203)
            || escaped == framing.escape
            || escaped == framing.evaluate_as_atom
            || matches!(
                escaped,
                DcShorthand::Short(4 | 310 | 311 | 312 | 643 | 644)
            )
        {
            *idx = idx.saturating_add(1);
            Some(escaped)
        } else {
            None
        }
    } else if tok == framing.evaluate_as_atom
        || matches!(tok, DcShorthand::Short(311 | 312))
    {
        None
    } else {
        Some(tok)
    }
}

/// Encodes a single `GraphNode` (`id` + `tokens`) into its `Dc 617 .. Dc 618` token sequence:
/// `617 [atom_dc: l<id>] <escaped body tokens...> 618`.
#[must_use]
pub fn encode_node_definition_tokens_with(
    node: &GraphNode,
    framing: CtbnbdlFramingDcs,
) -> Vec<DcShorthand> {
    let mut out = Vec::with_capacity(node.tokens.len().saturating_add(4));
    out.push(framing.begin_node);
    push_atom_dc_with(&mut out, DcShorthand::from_global_id(node.id), framing);
    for &tok in &node.tokens {
        if tok == framing.escape || tok == framing.end_node {
            out.push(framing.escape);
        }
        out.push(tok);
    }
    out.push(framing.end_node);
    out
}

pub(crate) fn push_dctf_token(out: &mut Vec<u8>, tok: DcShorthand) -> Result<()> {
    let mut char_buf = [0u8; 24];
    let gid = tok.to_global_id()?;
    let n = encode_dctf_buf(&mut char_buf, gid);
    if let Some(slice) = char_buf.get(..n) {
        out.extend_from_slice(slice);
    }
    Ok(())
}

pub(crate) fn decode_dc_base64_payload(tokens: &[DcShorthand]) -> Result<Vec<u8>> {
    if tokens.is_empty() {
        return Ok(Vec::new());
    }
    let mut vals: Vec<u8> = Vec::with_capacity(tokens.len());
    let mut padding = 0usize;
    for &tok in tokens {
        match tok {
            DcShorthand::Short(n)
                if (BASE64_DIGIT_START..=BASE64_DIGIT_END).contains(&n) =>
            {
                ensure!(
                    padding == 0,
                    "Base64 digit {tok} after padding in Dc 203 encapsulation"
                );
                let digit = u8::try_from(n.saturating_sub(BASE64_DIGIT_START))?;
                vals.push(digit);
            }
            DcShorthand::Short(BASE64_PADDING_DC) => {
                padding = padding.saturating_add(1);
                ensure!(
                    padding <= 2,
                    "Too many base64 padding characters in Dc 203 encapsulation"
                );
            }
            _ => bail!(
                "Unexpected token {tok} inside base64 payload of Dc 203 encapsulation"
            ),
        }
    }

    let total_chars = vals.len().saturating_add(padding);
    ensure!(
        total_chars.is_multiple_of(4) && !vals.is_empty(),
        "Invalid base64 length ({total_chars} chars) in Dc 203 encapsulation"
    );

    let mut out =
        Vec::with_capacity(total_chars.saturating_div(4).saturating_mul(3));
    let mut idx = 0usize;
    while idx < vals.len() {
        let a = *vals.get(idx).context("Missing base64 char 0")?;
        let b = *vals
            .get(idx.saturating_add(1))
            .context("Missing base64 char 1")?;
        let c_opt = vals.get(idx.saturating_add(2)).copied();
        let d_opt = vals.get(idx.saturating_add(3)).copied();

        let b0 = (a << 2) | (b >> 4);
        out.push(b0);
        if let Some(c) = c_opt {
            let b1 = ((b & 0x0F) << 4) | (c >> 2);
            out.push(b1);
            if let Some(d) = d_opt {
                let b2 = ((c & 0x03) << 6) | d;
                out.push(b2);
            }
        }
        idx = idx.saturating_add(4);
    }
    Ok(out)
}

pub(crate) fn encode_dc_base64_u128(mut val: u128, out: &mut Vec<DcShorthand>) {
    if val == 0 {
        out.push(DcShorthand::Short(BASE64_DIGIT_START));
        return;
    }
    let mut digits = Vec::new();
    while val > 0 {
        let rem = u32::try_from(val & 0x3F).unwrap_or(0);
        digits.push(DcShorthand::Short(BASE64_DIGIT_START.saturating_add(rem)));
        val >>= 6;
    }
    for d in digits.into_iter().rev() {
        out.push(d);
    }
}

pub(crate) fn encode_dc_base64_payload(bytes: &[u8], out: &mut Vec<DcShorthand>) {
    let mut idx = 0usize;
    while idx < bytes.len() {
        let b0 = *bytes.get(idx).unwrap_or(&0);
        let b1_opt = bytes.get(idx.saturating_add(1)).copied();
        let b2_opt = bytes.get(idx.saturating_add(2)).copied();

        let c0 = u32::from(b0 >> 2);
        let c1 = u32::from(((b0 & 0x03) << 4) | (b1_opt.unwrap_or(0) >> 4));
        out.push(DcShorthand::Short(BASE64_DIGIT_START.saturating_add(c0)));
        out.push(DcShorthand::Short(BASE64_DIGIT_START.saturating_add(c1)));

        if let Some(b1) = b1_opt {
            let c2 = u32::from(((b1 & 0x0F) << 2) | (b2_opt.unwrap_or(0) >> 6));
            out.push(DcShorthand::Short(BASE64_DIGIT_START.saturating_add(c2)));
            if let Some(b2) = b2_opt {
                let c3 = u32::from(b2 & 0x3F);
                out.push(DcShorthand::Short(
                    BASE64_DIGIT_START.saturating_add(c3),
                ));
            } else {
                out.push(DcShorthand::Short(BASE64_PADDING_DC));
            }
        } else {
            out.push(DcShorthand::Short(BASE64_PADDING_DC));
            out.push(DcShorthand::Short(BASE64_PADDING_DC));
        }
        idx = idx.saturating_add(3);
    }
}

pub(crate) fn try_parse_textual_encapsulation(
    tokens: &[DcShorthand],
    start: usize,
) -> Result<Option<(Vec<u8>, usize)>> {
    if tokens.get(start) != Some(&DcShorthand::Short(203)) {
        return Ok(None);
    }
    let mut pos = start.saturating_add(1);
    let mut expected_len: Option<u128> = None;

    match tokens.get(pos) {
        Some(&DcShorthand::Short(6)) => {
            pos = pos.saturating_add(1);
            if tokens.get(pos) == Some(&DcShorthand::Format(199)) {
                pos = pos.saturating_add(1);
            }
            let mut len_val = 0u128;
            let mut digit_count = 0usize;
            while let Some(&DcShorthand::Short(n)) = tokens.get(pos) {
                if (BASE64_DIGIT_START..=BASE64_DIGIT_END).contains(&n) {
                    let d = u128::from(n.saturating_sub(BASE64_DIGIT_START));
                    len_val = len_val
                        .checked_mul(64)
                        .and_then(|v| v.checked_add(d))
                        .context("Length overflow in Dc 203 encapsulation")?;
                    digit_count = digit_count.saturating_add(1);
                    pos = pos.saturating_add(1);
                } else {
                    break;
                }
            }
            ensure!(
                digit_count > 0
                    && tokens.get(pos) == Some(&DcShorthand::Short(7)),
                "Malformed length block in Dc 203 textual encapsulation"
            );
            pos = pos.saturating_add(1);
            expected_len = Some(len_val);
        }
        Some(&DcShorthand::Short(n))
            if (BASE64_DIGIT_START..=BASE64_DIGIT_END).contains(&n)
                || n == BASE64_PADDING_DC
                || n == 204 => {}
        _ => return Ok(None),
    }

    let payload_start = pos;
    while let Some(&tok) = tokens.get(pos) {
        if tok == DcShorthand::Short(204) {
            let payload_slice = tokens
                .get(payload_start..pos)
                .context("Invalid textual encapsulation slice")?;
            let raw_bytes = decode_dc_base64_payload(payload_slice)?;
            if let Some(exp) = expected_len {
                ensure!(
                    u128::try_from(raw_bytes.len())? == exp,
                    "Dc 203 textual encapsulation declared length {exp} bytes, decoded {} bytes",
                    raw_bytes.len()
                );
            }
            return Ok(Some((raw_bytes, pos.saturating_add(1))));
        }
        pos = pos.saturating_add(1);
    }

    bail!("Unterminated Dc 203 textual encapsulation (missing Dc 204)");
}

pub(crate) fn push_sha256_binary_frame_for_version(
    out: &mut Vec<u8>,
    digest: &[u8; 32],
    framing: CtbnbdlFramingDcs,
    version: BundleFormatVersion,
) -> Result<()> {
    let mut meta_bytes = Vec::with_capacity(8);
    push_dctf_token(&mut meta_bytes, framing.sha256_format)?;
    out.extend_from_slice(&DC_203_DCTF_BYTES);
    out.push(if version.is_v4() {
        DCMM_V3_TYPE_BINARY_METADATA
    } else {
        DCMM_TYPE_BINARY_METADATA
    });
    out.extend_from_slice(&32u128.to_be_bytes());
    out.extend_from_slice(&u128::try_from(meta_bytes.len())?.to_be_bytes());
    out.extend_from_slice(&meta_bytes);
    out.extend_from_slice(digest);
    Ok(())
}

/// Encodes the bare `617 l<id> <escaped body...> 618 [<1941> 390 f487 <num> 391]?` payload
/// inside a node's checksummed section (prior to wrapping with `543 [<PrevDigest>]? ... 544 545`).
pub(crate) fn encode_bare_node_and_timestamp_dcmm2_bytes_with(
    node: &GraphNode,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
        node,
        framing,
        BundleFormatVersion::V4,
    )
}

pub(crate) fn encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
    node: &GraphNode,
    framing: CtbnbdlFramingDcs,
    version: BundleFormatVersion,
) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(
        node.tokens
            .len()
            .saturating_add(16)
            .saturating_mul(4)
            .saturating_add(32),
    );
    push_dctf_token(&mut out, framing.begin_node)?;

    let mut id_tokens = Vec::with_capacity(2);
    push_atom_dc_with(
        &mut id_tokens,
        DcShorthand::from_global_id(node.id),
        framing,
    );
    for tok in id_tokens {
        push_dctf_token(&mut out, tok)?;
    }

    let mut i = 0usize;
    while let Some(&tok) = node.tokens.get(i) {
        if tok == framing.escape || tok == framing.end_node {
            push_dctf_token(&mut out, framing.escape)?;
            push_dctf_token(&mut out, tok)?;
            i = i.saturating_add(1);
        } else if tok == DcShorthand::Short(203) {
            if let Some((raw_bytes, next_i)) =
                try_parse_textual_encapsulation(&node.tokens, i)?
            {
                out.extend_from_slice(&DC_203_DCTF_BYTES);
                out.push(if version.is_v4() {
                    DCMM_V3_TYPE_BINARY_METADATA
                } else {
                    DCMM_TYPE_BINARY_METADATA
                });
                let payload_len = u128::try_from(raw_bytes.len())?;
                out.extend_from_slice(&payload_len.to_be_bytes());
                out.extend_from_slice(&0u128.to_be_bytes());
                out.extend_from_slice(&raw_bytes);
                i = next_i;
            } else {
                if !version.is_v4() {
                    let next_emitted_tok =
                        match node.tokens.get(i.saturating_add(1)).copied() {
                            Some(next)
                                if next == framing.escape
                                    || next == framing.end_node =>
                            {
                                framing.escape
                            }
                            Some(next) => next,
                            None => framing.end_node,
                        };
                    let mut peek_buf = [0u8; 24];
                    let next_gid = next_emitted_tok.to_global_id()?;
                    let next_len = encode_dctf_buf(&mut peek_buf, next_gid);
                    let first_byte = peek_buf
                        .get(..next_len)
                        .and_then(|s| s.first())
                        .copied()
                        .context("Encoded DcTF token cannot be empty")?;
                    ensure!(
                        first_byte >= 0xF4
                            && !matches!(
                                next_emitted_tok,
                                DcShorthand::Short(
                                    6 | 127..=190 | 195 | 203 | 204
                                )
                            ),
                        "Cannot unambiguously encode literal Dc 203 followed by {next_emitted_tok} (first byte 0x{first_byte:02X}) in legacy DcMixed2 / .ctbnbdl node l{}",
                        node.id
                    );
                }
                push_dctf_token(&mut out, tok)?;
                i = i.saturating_add(1);
            }
        } else {
            push_dctf_token(&mut out, tok)?;
            i = i.saturating_add(1);
        }
    }

    push_dctf_token(&mut out, framing.end_node)?;

    if let Some(ts_ns) = node.created_ns {
        let ts_dc = framing.section_node_creation_time.context(
            "Cannot encode node creation timestamp in .ctbnbdl without SectionTimestampNodeCreationTime in framing Dcs",
        )?;
        push_dctf_token(&mut out, ts_dc)?;
        push_dctf_token(&mut out, framing.begin_time_moment)?;
        push_dctf_token(&mut out, framing.ns_since_epoch_format)?;
        push_dctf_token(&mut out, DcShorthand::Short(6))?;
        push_dctf_token(&mut out, DcShorthand::Format(199))?;
        if ts_ns < 0 {
            push_dctf_token(&mut out, DcShorthand::Short(11))?;
        }
        let mut digits = Vec::with_capacity(24);
        encode_dc_base64_u128(ts_ns.unsigned_abs(), &mut digits);
        for d in digits {
            push_dctf_token(&mut out, d)?;
        }
        push_dctf_token(&mut out, DcShorthand::Short(7))?;
        push_dctf_token(&mut out, framing.end_time_moment)?;
    }

    Ok(out)
}

pub(crate) fn wrap_checksummed_node_section_dcmm2_bytes_with(
    bare_node_and_ts: &[u8],
    prev_digest: Option<[u8; 32]>,
    append_newline: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<(Vec<u8>, [u8; 32])> {
    wrap_checksummed_node_section_dcmm2_bytes_with_version(
        bare_node_and_ts,
        prev_digest,
        append_newline,
        framing,
        BundleFormatVersion::V4,
    )
}

pub(crate) fn wrap_checksummed_node_section_dcmm2_bytes_with_version(
    bare_node_and_ts: &[u8],
    prev_digest: Option<[u8; 32]>,
    append_newline: bool,
    framing: CtbnbdlFramingDcs,
    version: BundleFormatVersion,
) -> Result<(Vec<u8>, [u8; 32])> {
    use crate::sha2::{Digest, Sha256};

    let mut out = Vec::with_capacity(bare_node_and_ts.len().saturating_add(160));
    push_dctf_token(&mut out, framing.begin_checksummed_section)?;
    let section_body_start = out.len();

    if let (Some(prev_dc), Some(prev_sha)) =
        (framing.previous_section_digest, prev_digest)
    {
        push_dctf_token(&mut out, prev_dc)?;
        push_sha256_binary_frame_for_version(&mut out, &prev_sha, framing, version)?;
    }

    out.extend_from_slice(bare_node_and_ts);

    let section_body_end = out.len();
    let section_body = out
        .get(section_body_start..section_body_end)
        .context("Invalid checksummed section body slice")?;
    let digest: [u8; 32] = Sha256::digest(section_body).into();

    push_dctf_token(&mut out, framing.end_checksummed_section)?;
    push_dctf_token(&mut out, framing.section_digest)?;
    push_sha256_binary_frame_for_version(&mut out, &digest, framing, version)?;
    if append_newline {
        out.push(b'\n');
    }

    Ok((out, digest))
}

/// Encodes a single `GraphNode` into `DcMixed2` checksummed-section bytes with an optional
/// leading `PreviousSectionDigest` (`Dc 1964`) inside the hashed `543..544` section and an
/// optional trailing `\n` (`0x0A`), returning `(encoded_bytes, section_sha256)`.
pub fn encode_node_definition_dcmm2_bytes_with_prev(
    node: &GraphNode,
    prev_digest: Option<[u8; 32]>,
    append_newline: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<(Vec<u8>, [u8; 32])> {
    let bare = encode_bare_node_and_timestamp_dcmm2_bytes_with(node, framing)?;
    wrap_checksummed_node_section_dcmm2_bytes_with(
        &bare,
        prev_digest,
        append_newline,
        framing,
    )
}

/// Encodes a single standalone `GraphNode` into `DcMixed2` checksummed-section bytes:
/// `543 617 [atom_dc: l<id>] <escaped body tokens...> 618 [<SectionTimestampNodeCreationTime> 390 f487 6 f199 [11?] <base64> 7 391]? 544 545 <SHA-256 checksum>\n`.
pub fn encode_node_definition_dcmm2_bytes_with(
    node: &GraphNode,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    let (bytes, _) =
        encode_node_definition_dcmm2_bytes_with_prev(node, None, true, framing)?;
    Ok(bytes)
}

/// Pre-encoded canonical `.ctbnbdl` v3/v4 node section (`543 [1964 <prev>]? 617 .. 618 [1941 ..]? 544 545 <digest>\n`)
/// along with its persistent Git-style chained SHA-256 identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreEncodedNodeSection {
    /// Global node ID (`l<id>`).
    pub id: u128,
    /// Framing version used for this node section (`V3` for frozen pre-cutover System nodes, `V4` otherwise).
    pub bundle_version: BundleFormatVersion,
    /// Full encoded section bytes including trailing `\n`.
    pub section_bytes: Vec<u8>,
    /// Canonical `PreviousSectionDigest` (`None` on the genesis node or pre-1964 framing).
    pub prev_digest: Option<[u8; 32]>,
    /// Canonical `Dc 545` SHA-256 digest of this node's `543..544` body.
    pub section_digest: [u8; 32],
}

/// Pre-encodes an ordered slice of `GraphNode` entries into chained `.ctbnbdl` sections,
/// keeping pre-cutover System graph nodes (`id < CTBNBDL_V4_START_NODE_ID`) in frozen
/// `CtbNodeBundle3` framing and encoding post-cutover (and non-system) nodes in
/// `CtbNodeBundle4` (`DcMixed3`) framing chained seamlessly onto the preceding digest.
pub fn pre_encode_chained_node_sections(
    nodes: &[GraphNode],
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<PreEncodedNodeSection>> {
    pre_encode_chained_node_sections_inner(nodes, framing, false)
}

fn pre_encode_chained_node_sections_inner(
    nodes: &[GraphNode],
    framing: CtbnbdlFramingDcs,
    force_v4: bool,
) -> Result<Vec<PreEncodedNodeSection>> {
    let is_system_graph = !force_v4
        && nodes.first().is_some_and(|first| {
            if first.id != SYSTEM_REGION_START
                || framing.previous_section_digest.is_none()
            {
                return false;
            }
            let Ok(bare) =
                encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
                    first,
                    framing,
                    BundleFormatVersion::V3,
                )
            else {
                return false;
            };
            let Ok((_, digest)) =
                wrap_checksummed_node_section_dcmm2_bytes_with_version(
                    &bare,
                    None,
                    true,
                    framing,
                    BundleFormatVersion::V3,
                )
            else {
                return false;
            };
            digest == CTBNBDL_SYSTEM_GENESIS_V3_SHA256
        });

    let bare_results: Vec<Result<(BundleFormatVersion, Vec<u8>)>> =
        super::parallel_indexed_map(nodes, |_, node| {
            let ver = if is_system_graph && node.id < CTBNBDL_V4_START_NODE_ID {
                BundleFormatVersion::V3
            } else {
                BundleFormatVersion::V4
            };
            let bare = encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
                node, framing, ver,
            )?;
            Ok((ver, bare))
        });

    let mut out = Vec::with_capacity(nodes.len());
    let mut prev_digest: Option<[u8; 32]> = None;
    for (node, bare_res) in nodes.iter().zip(bare_results) {
        let (ver, bare) = bare_res?;
        let effective_prev = if framing.previous_section_digest.is_some() {
            prev_digest
        } else {
            None
        };
        let (section_bytes, section_digest) =
            wrap_checksummed_node_section_dcmm2_bytes_with_version(
                &bare,
                effective_prev,
                true,
                framing,
                ver,
            )?;
        out.push(PreEncodedNodeSection {
            id: node.id,
            bundle_version: ver,
            section_bytes,
            prev_digest: effective_prev,
            section_digest,
        });
        prev_digest = Some(section_digest);
    }
    Ok(out)
}

/// Builds the pure-ASCII bootstrap preamble embedded in the first unsplit and
/// first live split `.ctbnbdl` fragments: `CTBNBDL_BOOTSTRAP_MARKDOWN` followed
/// by the `mini/` portable C reference implementation files with byte lengths
/// and SHA-256 digests.
#[must_use]
pub fn build_ctbnbdl_bootstrap_preamble() -> String {
    use crate::sha2::{Digest, Sha256};
    use std::fmt::Write as _;

    let extra_cap = CTBNBDL_BOOTSTRAP_MINI_FILES
        .iter()
        .map(|(name, content)| {
            content
                .len()
                .saturating_add(name.len().saturating_mul(2).saturating_add(128))
        })
        .sum::<usize>();
    let mut out = String::with_capacity(
        CTBNBDL_BOOTSTRAP_MARKDOWN
            .len()
            .saturating_add(extra_cap)
            .saturating_add(256),
    );
    out.push_str(CTBNBDL_BOOTSTRAP_MARKDOWN.trim_end_matches('\n'));
    out.push_str("\n\n## Appendix: Portable C reference implementation (mini/)\n\n");
    out.push_str(
        "The files below are verbatim pure-ASCII copies of `mini/` (including\n\
         licenses). Extract each block between the `=== BEGIN FILE: ... ===`\n\
         and `=== END FILE: ... ===` lines to a directory, then build with:\n\
         `chmod +x build.sh && ./build.sh`\n",
    );
    for (name, content) in CTBNBDL_BOOTSTRAP_MINI_FILES {
        let digest: [u8; 32] = Sha256::digest(content.as_bytes()).into();
        let _ = write!(
            out,
            "\n=== BEGIN FILE: {name} ({} bytes, sha256 ",
            content.len()
        );
        for byte in digest {
            let _ = write!(out, "{byte:02x}");
        }
        out.push_str(") ===\n");
        out.push_str(content);
        if !content.ends_with('\n') {
            out.push('\n');
        }
        let _ = writeln!(out, "=== END FILE: {name} ===");
    }
    out
}

#[derive(Debug, Clone)]
pub(crate) struct EncodedBundleHeader {
    pub bytes: Vec<u8>,
    /// `(sha_hex_offset, post_preamble_offset)` for V3/V4 headers carrying a preamble SHA-256 footer.
    pub body_sha256_slot: Option<(usize, usize)>,
}

pub(crate) fn finalize_ctbnbdl_body_sha256_footer(
    bundle: &mut [u8],
    body_sha256_slot: Option<(usize, usize)>,
) -> Result<()> {
    use crate::sha2::{Digest, Sha256};

    let Some((sha_hex_offset, post_preamble_offset)) = body_sha256_slot else {
        return Ok(());
    };
    let body = bundle
        .get(post_preamble_offset..)
        .context("Bundle post-preamble offset out of bounds")?;
    let digest: [u8; 32] = Sha256::digest(body).into();
    let mut hex_buf = [0u8; 64];
    const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";
    for (i, &byte) in digest.iter().enumerate() {
        let hi_idx = usize::from(byte >> 4);
        let lo_idx = usize::from(byte & 0x0f);
        if let (Some(&hi), Some(&lo), Some(pair)) = (
            HEX_DIGITS.get(hi_idx),
            HEX_DIGITS.get(lo_idx),
            hex_buf.get_mut(i.saturating_mul(2)..i.saturating_mul(2).saturating_add(2)),
        ) {
            pair.copy_from_slice(&[hi, lo]);
        }
    }
    let slot = bundle
        .get_mut(sha_hex_offset..sha_hex_offset.saturating_add(64))
        .context("Bundle preamble SHA-256 hex slot out of bounds")?;
    slot.copy_from_slice(&hex_buf);
    Ok(())
}

pub(crate) fn encode_ctbnbdl_header_with_footer_offsets(
    version: BundleFormatVersion,
    most_recent_node_id: Option<u128>,
    include_bootstrap_markdown: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<EncodedBundleHeader> {
    use std::borrow::Cow;

    let (magic, dcmm_hdr): (&[u8], &[u8]) = match version {
        BundleFormatVersion::V4 => (&CTBNBDL_MAGIC, &DCMM_HEADER),
        BundleFormatVersion::V3 => (&CTBNBDL_MAGIC_V3, &DCMM_HEADER_V2),
        BundleFormatVersion::V2 => (&CTBNBDL_MAGIC_V2, &DCMM_HEADER_V2),
        BundleFormatVersion::V1 => (&CTBNBDL_MAGIC_V1, &DCMM_HEADER_V1),
    };
    let preamble: Option<Cow<'static, str>> = match version {
        BundleFormatVersion::V3 | BundleFormatVersion::V4 => {
            if include_bootstrap_markdown {
                Some(Cow::Owned(build_ctbnbdl_bootstrap_preamble()))
            } else {
                Some(Cow::Borrowed(CTBNBDL_SUBSEQUENT_PREAMBLE))
            }
        }
        BundleFormatVersion::V1 | BundleFormatVersion::V2 => None,
    };
    let footer_len = CTBNBDL_BODY_SHA256_FOOTER_PREFIX
        .len()
        .saturating_add(64)
        .saturating_add(CTBNBDL_BODY_SHA256_FOOTER_SUFFIX.len())
        .saturating_add(1);
    let md_extra = match &preamble {
        Some(text) => text.len().saturating_add(2).saturating_add(footer_len),
        None => 0,
    };
    let mut header = Vec::with_capacity(
        magic
            .len()
            .saturating_add(dcmm_hdr.len())
            .saturating_add(md_extra)
            .saturating_add(18),
    );
    header.extend_from_slice(magic);
    header.extend_from_slice(dcmm_hdr);
    let mut body_sha256_slot = None;
    if let Some(text) = &preamble {
        header.push(b'\n');
        header.extend_from_slice(text.as_bytes());
        if !text.ends_with('\n') {
            header.push(b'\n');
        }
        header.push(b'\n');
        header.extend_from_slice(CTBNBDL_BODY_SHA256_FOOTER_PREFIX.as_bytes());
        let sha_hex_offset = header.len();
        header.extend_from_slice(&[b'0'; 64]);
        header.extend_from_slice(CTBNBDL_BODY_SHA256_FOOTER_SUFFIX.as_bytes());
        let post_preamble_offset = header.len();
        body_sha256_slot = Some((sha_hex_offset, post_preamble_offset));
    }
    if let Some(wm_id) = most_recent_node_id {
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&wm_id),
            "System graph most_recent node ID l{wm_id} is outside the System block ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
        );
        let mut wm_tokens = Vec::with_capacity(3);
        wm_tokens.push(DC_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        push_atom_dc_with(
            &mut wm_tokens,
            DcShorthand::from_global_id(wm_id),
            framing,
        );
        let mut char_buf = [0u8; 24];
        for tok in wm_tokens {
            let gid = tok.to_global_id()?;
            let n = encode_dctf_buf(&mut char_buf, gid);
            if let Some(slice) = char_buf.get(..n) {
                header.extend_from_slice(slice);
            }
        }
        header.push(b'\n');
    }
    Ok(EncodedBundleHeader {
        bytes: header,
        body_sha256_slot,
    })
}

pub(crate) fn encode_ctbnbdl_header_bytes_with_version_and_options(
    version: BundleFormatVersion,
    most_recent_node_id: Option<u128>,
    include_bootstrap_markdown: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    Ok(encode_ctbnbdl_header_with_footer_offsets(
        version,
        most_recent_node_id,
        include_bootstrap_markdown,
        framing,
    )?
    .bytes)
}

pub(crate) fn encode_ctbnbdl_header_bytes_with_options(
    most_recent_node_id: Option<u128>,
    include_bootstrap_markdown: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    encode_ctbnbdl_header_bytes_with_version_and_options(
        BundleFormatVersion::V4,
        most_recent_node_id,
        include_bootstrap_markdown,
        framing,
    )
}

pub(crate) fn encode_ctbnbdl_header_bytes(
    most_recent_node_id: Option<u128>,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    encode_ctbnbdl_header_bytes_with_options(most_recent_node_id, false, framing)
}

/// Compiles a slice of `GraphNode` entries into a `.ctbnbdl` (`CtbNodeBundle4`) binary buffer:
/// 8-byte `CTBNBDL\x04` magic + 21-byte `DcMixed3` header + ASCII preamble with post-newline
/// SHA-256 footer + optional `641 l<max_node_id>\n` + `DcTF` encoded
/// `543 [1964 <prev>]? 617 .. 618 [<ts>]? 544 545 <checksum>\n` chained sections.
pub fn encode_nodes_to_ctbnbdl_bytes_with(
    nodes: &[GraphNode],
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    let most_recent_node_id = nodes.iter().map(|n| n.id).max();
    let hdr = encode_ctbnbdl_header_with_footer_offsets(
        BundleFormatVersion::V4,
        most_recent_node_id,
        false,
        framing,
    )?;
    let sections = pre_encode_chained_node_sections_inner(nodes, framing, true)?;
    let body_bytes: usize =
        sections.iter().map(|s| s.section_bytes.len()).sum();
    let mut bytes =
        Vec::with_capacity(hdr.bytes.len().saturating_add(body_bytes));
    bytes.extend_from_slice(&hdr.bytes);
    for sec in &sections {
        bytes.extend_from_slice(&sec.section_bytes);
    }
    finalize_ctbnbdl_body_sha256_footer(&mut bytes, hdr.body_sha256_slot)?;
    Ok(bytes)
}

#[derive(Debug)]
pub(crate) enum StreamItem<'a> {
    Token(DcShorthand),
    Binary {
        meta_tokens: Vec<DcShorthand>,
        payload_len_u128: u128,
        bin_payload: &'a [u8],
    },
}

pub(crate) fn read_stream_item_for_version<'a>(
    payload: &'a [u8],
    pos: usize,
    version: BundleFormatVersion,
    escaped: bool,
) -> Result<(StreamItem<'a>, usize)> {
    let is_dctf = version.is_dctf();
    let is_v4 = version.is_v4();
    let rem = payload
        .get(pos..)
        .context("Stream cursor out of bounds in .ctbnbdl")?;
    let dc203_bytes: &[u8] = if is_dctf {
        &DC_203_DCTF_BYTES
    } else {
        &DC_203_UTF8E128_BYTES
    };
    let (t_bin, t_leg1, t_meta, t_sha, t_leg4) = if is_v4 {
        (
            DCMM_V3_TYPE_BINARY,
            DCMM_V3_TYPE_LEGACY_TEXT,
            DCMM_V3_TYPE_BINARY_METADATA,
            DCMM_V3_TYPE_BINARY_SHA256,
            DCMM_V3_TYPE_LEGACY_SHA256,
        )
    } else {
        (
            DCMM_TYPE_BINARY,
            DCMM_TYPE_LEGACY_TEXT,
            DCMM_TYPE_BINARY_METADATA,
            DCMM_TYPE_BINARY_SHA256,
            DCMM_TYPE_LEGACY_SHA256,
        )
    };
    if !escaped
        && let Some(after_dc203) = rem.strip_prefix(dc203_bytes)
        && let Some(&type_byte) = after_dc203.first()
        && (type_byte == t_bin
            || type_byte == t_leg1
            || type_byte == t_meta
            || type_byte == t_sha
            || type_byte == t_leg4)
    {
        let size_bytes: [u8; 16] = after_dc203
            .get(1..17)
            .context("Truncated DcMixed encapsulation size in .ctbnbdl")?
            .try_into()?;
        let payload_len_u128 = u128::from_be_bytes(size_bytes);
        let payload_len = usize::try_from(payload_len_u128).context(
            "DcMixed encapsulation payload size overflow in .ctbnbdl",
        )?;

        let mut cursor = 17usize;
        let mut meta_bytes: &[u8] = &[];
        if type_byte == t_meta {
            let meta_len_bytes: [u8; 16] = after_dc203
                .get(cursor..cursor.saturating_add(16))
                .context("Truncated DcMixed metadata length in .ctbnbdl")?
                .try_into()?;
            let meta_len = usize::try_from(u128::from_be_bytes(meta_len_bytes))
                .context("DcMixed metadata length overflow in .ctbnbdl")?;
            cursor = cursor.saturating_add(16);
            let meta_end = cursor
                .checked_add(meta_len)
                .context("DcMixed metadata offset overflow in .ctbnbdl")?;
            meta_bytes = after_dc203
                .get(cursor..meta_end)
                .context("Truncated DcMixed metadata in .ctbnbdl")?;
            cursor = meta_end;
        } else if type_byte == t_sha || type_byte == t_leg4 {
            let sha_end = cursor.saturating_add(32);
            ensure!(
                after_dc203.len() >= sha_end,
                "Truncated DcMixed SHA-256 checksum in .ctbnbdl"
            );
            cursor = sha_end;
        }

        let payload_end = cursor
            .checked_add(payload_len)
            .context("DcMixed payload offset overflow in .ctbnbdl")?;
        let bin_payload = after_dc203
            .get(cursor..payload_end)
            .context("Truncated DcMixed binary payload in .ctbnbdl")?;

        let mut meta_tokens = Vec::new();
        let mut meta_rem = meta_bytes;
        while !meta_rem.is_empty() {
            let decoded = if is_dctf {
                decode_dctf_buf(meta_rem)
            } else {
                decode_utf_8e_128_buf(meta_rem)
            };
            let Some((cp, consumed)) = decoded else {
                bail!(
                    "Invalid character sequence in .ctbnbdl encapsulation metadata"
                );
            };
            meta_tokens.push(DcShorthand::from_global_id(cp));
            // Reason for fallback: consumed <= meta_rem.len() is guaranteed by decode_dctf_buf / decode_utf_8e_128_buf.
            meta_rem = meta_rem.get(consumed..).unwrap_or_default();
        }

        let next_pos = pos
            .checked_add(dc203_bytes.len())
            .and_then(|p| p.checked_add(payload_end))
            .context("Byte offset overflow in .ctbnbdl binary encapsulation")?;
        return Ok((
            StreamItem::Binary {
                meta_tokens,
                payload_len_u128,
                bin_payload,
            },
            next_pos,
        ));
    }

    let decoded = if is_dctf {
        decode_dctf_buf(rem)
    } else {
        decode_utf_8e_128_buf(rem)
    };
    let Some((codepoint, consumed)) = decoded else {
        bail!("Invalid character sequence in .ctbnbdl stream at offset {pos}");
    };
    let next_pos = pos
        .checked_add(consumed)
        .context("Byte offset overflow in .ctbnbdl character stream")?;
    Ok((
        StreamItem::Token(DcShorthand::from_global_id(codepoint)),
        next_pos,
    ))
}

pub(crate) fn push_binary_item_as_textual_tokens(
    meta_tokens: &[DcShorthand],
    payload_len_u128: u128,
    bin_payload: &[u8],
    out: &mut Vec<DcShorthand>,
) {
    out.push(DcShorthand::Short(203));
    out.extend_from_slice(meta_tokens);
    out.push(DcShorthand::Short(6));
    out.push(DcShorthand::Format(199));
    encode_dc_base64_u128(payload_len_u128, out);
    out.push(DcShorthand::Short(7));
    encode_dc_base64_payload(bin_payload, out);
    out.push(DcShorthand::Short(204));
}

pub(crate) fn read_atom_dc_from_bytes(
    payload: &[u8],
    pos: &mut usize,
    version: BundleFormatVersion,
    framing: CtbnbdlFramingDcs,
) -> Result<DcShorthand> {
    let (item, next_pos) =
        read_stream_item_for_version(payload, *pos, version, false)?;
    let StreamItem::Token(tok) = item else {
        bail!(
            "Unexpected binary encapsulation in [atom_dc] position in .ctbnbdl"
        );
    };
    *pos = next_pos;
    if tok == framing.escape {
        let (esc_item, after_esc) =
            read_stream_item_for_version(payload, *pos, version, true)?;
        let StreamItem::Token(escaped) = esc_item else {
            bail!("Unexpected binary encapsulation after escape in [atom_dc]");
        };
        ensure!(
            escaped == DcShorthand::Short(203)
                || escaped == framing.escape
                || escaped == framing.evaluate_as_atom,
            "Invalid escaped [atom_dc] token {escaped} in .ctbnbdl"
        );
        *pos = after_esc;
        Ok(escaped)
    } else if tok == framing.evaluate_as_atom {
        bail!("Unexpected unescaped EvaluateValueAsAtom in .ctbnbdl [atom_dc]");
    } else {
        Ok(tok)
    }
}

pub(crate) fn parse_bare_node_at(
    payload: &[u8],
    pos: &mut usize,
    version: BundleFormatVersion,
    framing: CtbnbdlFramingDcs,
) -> Result<(u128, Vec<DcShorthand>)> {
    let (open_item, after_open) =
        read_stream_item_for_version(payload, *pos, version, false)?;
    let StreamItem::Token(open_tok) = open_item else {
        bail!(
            "Expected {} (Begin graph node definition), found binary encapsulation",
            framing.begin_node
        );
    };
    ensure!(
        open_tok == framing.begin_node,
        "Expected {} (Begin graph node definition), found {open_tok}",
        framing.begin_node
    );
    *pos = after_open;
    let id_sh = read_atom_dc_from_bytes(payload, pos, version, framing)
        .context(
            "Invalid or missing [atom_dc] node ID after BeginGraphNodeDefinition",
        )?;
    let id = id_sh.to_global_id()?;

    let mut body_tokens = Vec::new();
    let mut closed = false;
    while *pos < payload.len() {
        let (item, next_pos) =
            read_stream_item_for_version(payload, *pos, version, false)?;
        *pos = next_pos;
        match item {
            StreamItem::Token(tok) => {
                if tok == framing.end_node {
                    closed = true;
                    break;
                }
                if tok == framing.escape {
                    let (esc_item, after_esc) = read_stream_item_for_version(
                        payload, *pos, version, true,
                    )
                    .context(
                        "Trailing escape token at end of .ctbnbdl node body",
                    )?;
                    let StreamItem::Token(escaped) = esc_item else {
                        bail!(
                            "Unexpected binary chunk after escape in .ctbnbdl node body"
                        );
                    };
                    ensure!(
                        escaped == framing.escape
                            || escaped == framing.end_node,
                        "Unexpected escaped token {escaped} after {} in .ctbnbdl node body",
                        framing.escape
                    );
                    *pos = after_esc;
                    body_tokens.push(escaped);
                } else {
                    body_tokens.push(tok);
                }
            }
            StreamItem::Binary {
                meta_tokens,
                payload_len_u128,
                bin_payload,
            } => {
                push_binary_item_as_textual_tokens(
                    &meta_tokens,
                    payload_len_u128,
                    bin_payload,
                    &mut body_tokens,
                );
            }
        }
    }
    ensure!(
        closed,
        "Unterminated node definition for l{id} (missing {})",
        framing.end_node
    );
    Ok((id, body_tokens))
}

pub(crate) fn parse_signed_dc_i128_at(
    payload: &[u8],
    pos: &mut usize,
    version: BundleFormatVersion,
) -> Result<i128> {
    let (n_open, p1) =
        read_stream_item_for_version(payload, *pos, version, false)?;
    ensure!(
        matches!(n_open, StreamItem::Token(DcShorthand::Short(6))),
        "Expected Dc 6 (Begin number) in node creation timestamp"
    );
    let (fmt_tok, p2) =
        read_stream_item_for_version(payload, p1, version, false)?;
    ensure!(
        matches!(fmt_tok, StreamItem::Token(DcShorthand::Format(199))),
        "Expected f199 (Integer) in node creation timestamp"
    );
    *pos = p2;

    let mut is_negative = false;
    let (peek_item, p_after_sign) =
        read_stream_item_for_version(payload, *pos, version, false)?;
    if matches!(peek_item, StreamItem::Token(DcShorthand::Short(11))) {
        is_negative = true;
        *pos = p_after_sign;
    }

    let mut mag: u128 = 0;
    let mut digit_count = 0usize;
    let mut closed = false;
    while *pos < payload.len() {
        let (item, next_pos) =
            read_stream_item_for_version(payload, *pos, version, false)?;
        *pos = next_pos;
        match item {
            StreamItem::Token(DcShorthand::Short(7)) => {
                closed = true;
                break;
            }
            StreamItem::Token(DcShorthand::Short(n))
                if (BASE64_DIGIT_START..=BASE64_DIGIT_END).contains(&n) =>
            {
                let digit = u128::from(n.saturating_sub(BASE64_DIGIT_START));
                mag = mag
                    .checked_mul(64)
                    .and_then(|v| v.checked_add(digit))
                    .context(
                        "Integer magnitude overflow in node creation timestamp",
                    )?;
                digit_count = digit_count.saturating_add(1);
            }
            other => {
                bail!(
                    "Unexpected token {other:?} inside Dc 6..7 integer in node creation timestamp"
                );
            }
        }
    }
    ensure!(
        closed && digit_count > 0,
        "Malformed or unterminated Dc 6..7 integer in node creation timestamp"
    );

    if is_negative {
        let min_abs = 1u128 << 127;
        if mag == min_abs {
            Ok(i128::MIN)
        } else {
            let signed = i128::try_from(mag)
                .context("Negative timestamp magnitude exceeds i128::MIN")?;
            signed
                .checked_neg()
                .context("Negation overflow in node creation timestamp")
        }
    } else {
        i128::try_from(mag)
            .context("Positive timestamp magnitude exceeds i128::MAX")
    }
}

/// Parses a `.ctbnodes` file on disk and compiles its node definitions into `.ctbnbdl` bytes.
pub fn compile_ctbnodes_file_to_ctbnbdl_bytes(
    path: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    let nodes = load_graph_nodes_from_file(path)?;
    encode_nodes_to_ctbnbdl_bytes_with(&nodes, framing)
}

/// Splits pre-encoded [`PreEncodedNodeSection`] references into one or more `.ctbnbdl` bundle
/// buffers (`(first_node_id, bundle_bytes)`), optionally embedding `CTBNBDL_BOOTSTRAP_MARKDOWN`
/// immediately after `DCMM_HEADER` on the **first** emitted bundle fragment only.
pub fn pack_pre_encoded_sections_into_bundles<'a, I>(
    sections: I,
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
    most_recent_node_id: Option<u128>,
    include_bootstrap_markdown_on_first: bool,
) -> Result<Vec<(u128, Vec<u8>)>>
where
    I: IntoIterator<Item = &'a PreEncodedNodeSection>,
{
    ensure!(
        max_nodes_per_bundle > 0,
        "max_nodes_per_bundle must be greater than 0"
    );
    let make_headers = |ver: BundleFormatVersion| -> Result<(EncodedBundleHeader, EncodedBundleHeader)> {
        let sub = encode_ctbnbdl_header_with_footer_offsets(
            ver,
            most_recent_node_id,
            false,
            framing,
        )?;
        let first = if include_bootstrap_markdown_on_first {
            let with_md = encode_ctbnbdl_header_with_footer_offsets(
                ver,
                most_recent_node_id,
                true,
                framing,
            )?;
            if with_md.bytes.len() < max_bytes_per_bundle {
                with_md
            } else {
                sub.clone()
            }
        } else {
            sub.clone()
        };
        ensure!(
            max_bytes_per_bundle > sub.bytes.len(),
            "max_bytes_per_bundle ({max_bytes_per_bundle}) must exceed the {}-byte .ctbnbdl header",
            sub.bytes.len()
        );
        Ok((first, sub))
    };

    let (first_v3, sub_v3) = make_headers(BundleFormatVersion::V3)?;
    let (first_v4, sub_v4) = make_headers(BundleFormatVersion::V4)?;

    let max_nodes_u128 = u128::try_from(max_nodes_per_bundle)
        .context("max_nodes_per_bundle exceeds u128")?;
    let mut bundles: Vec<(u128, Vec<u8>)> = Vec::new();
    let mut current_first_id: Option<u128> = None;
    let mut current_bucket: u128 = 0;
    let mut current_version: Option<BundleFormatVersion> = None;
    let mut current_sha_slot: Option<(usize, usize)> = None;
    let mut current_bytes: Vec<u8> = Vec::new();

    for sec in sections {
        let node_bytes = sec.section_bytes.as_slice();
        let want_md = include_bootstrap_markdown_on_first
            && bundles.is_empty()
            && current_first_id.is_none();
        let active_hdr = match (sec.bundle_version, want_md) {
            (BundleFormatVersion::V4, true) => &first_v4,
            (BundleFormatVersion::V4, false) => &sub_v4,
            (_, true) => &first_v3,
            (_, false) => &sub_v3,
        };
        ensure!(
            active_hdr.bytes.len().saturating_add(node_bytes.len())
                <= max_bytes_per_bundle,
            "Single encoded node l{} ({} bytes + {}-byte header) exceeds max_bytes_per_bundle ({max_bytes_per_bundle})",
            sec.id,
            node_bytes.len(),
            active_hdr.bytes.len()
        );

        let bucket = sec
            .id
            .saturating_sub(SYSTEM_REGION_START)
            .checked_div(max_nodes_u128)
            .unwrap_or(0);

        if let Some(first_id) = current_first_id {
            let crosses_bucket = bucket != current_bucket;
            let crosses_version = current_version != Some(sec.bundle_version);
            let exceeds_bytes = current_bytes
                .len()
                .saturating_add(node_bytes.len())
                > max_bytes_per_bundle;
            if crosses_bucket || crosses_version || exceeds_bytes {
                finalize_ctbnbdl_body_sha256_footer(
                    &mut current_bytes,
                    current_sha_slot,
                )?;
                bundles.push((first_id, std::mem::take(&mut current_bytes)));
                current_first_id = None;
                current_version = None;
                current_sha_slot = None;
            }
        }

        if current_first_id.is_none() {
            current_first_id = Some(sec.id);
            current_bucket = bucket;
            current_version = Some(sec.bundle_version);
            let use_md =
                include_bootstrap_markdown_on_first && bundles.is_empty();
            let hdr = match (sec.bundle_version, use_md) {
                (BundleFormatVersion::V4, true) => &first_v4,
                (BundleFormatVersion::V4, false) => &sub_v4,
                (_, true) => &first_v3,
                (_, false) => &sub_v3,
            };
            current_sha_slot = hdr.body_sha256_slot;
            current_bytes.extend_from_slice(&hdr.bytes);
        }
        current_bytes.extend_from_slice(node_bytes);
    }

    if let Some(first_id) = current_first_id {
        finalize_ctbnbdl_body_sha256_footer(
            &mut current_bytes,
            current_sha_slot,
        )?;
        bundles.push((first_id, current_bytes));
    }

    Ok(bundles)
}

/// Splits a slice of `GraphNode` entries into one or more `.ctbnbdl` bundle buffers,
/// each paired with its starting node ID (`(first_node_id, bundle_bytes)`), stamping each
/// bundle with the provided `most_recent_node_id` (`Dc 641 l<most_recent_node_id>`).
pub fn encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
    nodes: &[GraphNode],
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
    most_recent_node_id: Option<u128>,
) -> Result<Vec<(u128, Vec<u8>)>> {
    ensure!(
        max_nodes_per_bundle > 0,
        "max_nodes_per_bundle must be greater than 0"
    );
    let base_hdr = encode_ctbnbdl_header_bytes(most_recent_node_id, framing)?;
    ensure!(
        max_bytes_per_bundle > base_hdr.len(),
        "max_bytes_per_bundle ({max_bytes_per_bundle}) must exceed the {}-byte .ctbnbdl header",
        base_hdr.len()
    );
    if nodes.is_empty() {
        return Ok(Vec::new());
    }
    let sections = pre_encode_chained_node_sections(nodes, framing)?;
    pack_pre_encoded_sections_into_bundles(
        sections.iter(),
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        most_recent_node_id,
        false,
    )
}

/// Splits a slice of `GraphNode` entries into one or more `.ctbnbdl` bundle buffers,
/// each paired with its starting node ID (`(first_node_id, bundle_bytes)`).
///
/// Bundles group up to `max_nodes_per_bundle` nodes or `max_bytes_per_bundle` bytes
/// (whichever is reached first). If a bundle must split early due to the byte limit,
/// the subsequent bundle is shortened so that bundle boundaries still align at
/// multiples of `max_nodes_per_bundle` relative to `SYSTEM_REGION_START`.
pub fn encode_nodes_to_ctbnbdl_bundles_with_limits(
    nodes: &[GraphNode],
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
) -> Result<Vec<(u128, Vec<u8>)>> {
    encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
        nodes,
        framing,
        max_nodes_per_bundle,
        max_bytes_per_bundle,
        nodes.iter().map(|n| n.id).max(),
    )
}

/// Returns `true` if `tok` is one of the canonical relationship verbs in `framing`.
#[must_use]
pub fn is_relationship_verb_with(
    tok: DcShorthand,
    framing: CtbnbdlFramingDcs,
) -> bool {
    tok == framing.has_a
        || tok == framing.is_instance_of
        || tok == framing.is_subtype_of
        || tok == framing.is_based_on
        || tok == framing.is_deprecated
        || tok == framing.is_closing_delimiter_for
        || tok == framing.supersedes
        || tok == framing.retracts
        || tok == framing.is_associated_with
        || tok == framing.has_value
        || framing.is_deterministic == Some(tok)
        || framing.is_member_of == Some(tok)
        || framing.is_license_text_of == Some(tok)
        || framing.is_licensed_under == Some(tok)
        || tok == DcShorthand::Short(645)
        || tok == DcShorthand::Short(646)
}

/// Parses a relationship statement `<verb> [atom_dc] [atom_dc]` back into `(verb, subj, obj)`.
#[must_use]
pub fn parse_statement_tokens_with(
    tokens: &[DcShorthand],
    framing: CtbnbdlFramingDcs,
) -> Option<(DcShorthand, DcShorthand, DcShorthand)> {
    let verb = *tokens.first()?;
    if !is_relationship_verb_with(verb, framing) {
        return None;
    }
    let mut idx = 1usize;
    let subj = consume_atom_dc_with(tokens, &mut idx, framing)?;
    let obj = consume_atom_dc_with(tokens, &mut idx, framing)?;
    if idx == tokens.len() {
        Some((verb, subj, obj))
    } else {
        None
    }
}

/// Compact representation of a single target or contiguous inclusive range of targets
/// inside a `Dc 638 "Distribute statement over each element"` statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ForEachTargetSpan {
    /// Single `[atom_dc]` target.
    Single(DcShorthand),
    /// Contiguous inclusive range `start..=end` within a single shorthand region
    /// (`Unicode`, `Short`, `Format`, or `Long`, with `start <= end`).
    InclusiveRange {
        /// Inclusive lower bound.
        start: DcShorthand,
        /// Inclusive upper bound.
        end: DcShorthand,
    },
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
            is_member_of: Some(DcShorthand::Short(2737)),
            is_license_text_of: Some(DcShorthand::Short(2738)),
            is_licensed_under: Some(DcShorthand::Short(2739)),
        }
    }


    #[test]
    fn test_ctbnbdl_roundtrips_standalone_and_encapsulated_dc203() -> Result<()>
    {
        let framing = test_framing();
        let node = GraphNode {
            id: SYSTEM_REGION_START + 1,
            tokens: vec![
                // Standalone Dc 203 token
                DcShorthand::Short(584),
                DcShorthand::Short(203),
                DcShorthand::Short(572),
                // Textual base64 encapsulation: b"," (length 1)
                DcShorthand::Short(203),
                DcShorthand::Short(6),
                DcShorthand::Format(199),
                DcShorthand::Short(128),
                DcShorthand::Short(7),
                DcShorthand::Short(138),
                DcShorthand::Short(127),
                DcShorthand::Short(195),
                DcShorthand::Short(195),
                DcShorthand::Short(204),
                // Empty textual base64 encapsulation: b"" (length 0)
                DcShorthand::Short(203),
                DcShorthand::Short(6),
                DcShorthand::Format(199),
                DcShorthand::Short(127),
                DcShorthand::Short(7),
                DcShorthand::Short(204),
            ],
            comment: String::new(),
            created_ns: Some(1_795_314_000_123_456_789),
        };

        let encoded =
            encode_nodes_to_ctbnbdl_bytes_with(&[node.clone()], framing)?;
        let (_, decoded) = decode_ctbnbdl_bundle_with(&encoded, framing)?;
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].id, node.id);
        assert_eq!(decoded[0].tokens, node.tokens);
        assert_eq!(decoded[0].created_ns, node.created_ns);
        Ok(())
    }

    #[test]
    fn test_ctbnbdl_checksum_and_resilient_section_recovery() -> Result<()> {
        let framing = test_framing();
        let n0 = GraphNode {
            id: SYSTEM_REGION_START + 10,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(544),
                DcShorthand::Short(572),
            ],
            comment: "legacy node without timestamp".to_string(),
            created_ns: None,
        };
        let n1 = GraphNode {
            id: SYSTEM_REGION_START + 11,
            tokens: vec![DcShorthand::Unicode(72), DcShorthand::Unicode(105)],
            comment: "timestamped node".to_string(),
            created_ns: Some(1_700_000_000_000_000_000),
        };
        let n2 = GraphNode {
            id: SYSTEM_REGION_START + 12,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(310),
                DcShorthand::Short(572),
            ],
            comment: "pre-epoch timestamped node".to_string(),
            created_ns: Some(-42_000_000_000),
        };

        for orig in [&n0, &n1, &n2] {
            let line = orig.format_line();
            let reparsed = GraphNode::parse_line(&line, "test.ctbnodes", 1)?;
            assert_eq!(&reparsed, orig);
        }
        assert_eq!(
            n0.format_line(),
            format!("l{}: 584 544 572 # legacy node without timestamp", n0.id)
        );

        let bundle = encode_nodes_to_ctbnbdl_bytes_with(
            &[n0.clone(), n1.clone(), n2.clone()],
            framing,
        )?;
        let (wm, strict_decoded) =
            decode_ctbnbdl_bundle_with(&bundle, framing)?;
        assert_eq!(wm, Some(n2.id));
        assert_eq!(strict_decoded.len(), 3);
        assert_eq!(strict_decoded[0].created_ns, None);
        assert_eq!(strict_decoded[1].created_ns, n1.created_ns);
        assert_eq!(strict_decoded[2].created_ns, n2.created_ns);

        // Corrupt a byte inside n1's checksummed section body!
        let header_bytes = encode_ctbnbdl_header_bytes(Some(n2.id), framing)?;
        let n0_bytes = encode_node_definition_dcmm2_bytes_with(&n0, framing)?;
        let corrupt_offset = header_bytes.len() + n0_bytes.len() + 10;
        let mut corrupted = bundle.clone();
        corrupted[corrupt_offset] ^= 0xFF;

        // Strict decoder MUST fail on the corrupted section.
        assert!(decode_ctbnbdl_bundle_with(&corrupted, framing).is_err());

        // Resilient decoder MUST quarantine n1 with a warning and recover n0 and n2 intact!
        let (res_wm, res_nodes, warnings) =
            decode_ctbnbdl_bundle_resilient_with(&corrupted, framing)?;
        assert_eq!(res_wm, Some(n2.id));
        assert!(!warnings.is_empty());
        assert_eq!(res_nodes.len(), 2);
        assert_eq!(res_nodes[0].id, n0.id);
        assert_eq!(res_nodes[0].tokens, n0.tokens);
        assert_eq!(res_nodes[0].created_ns, None);
        assert_eq!(res_nodes[1].id, n2.id);
        assert_eq!(res_nodes[1].tokens, n2.tokens);
        assert_eq!(res_nodes[1].created_ns, n2.created_ns);
        Ok(())
    }
}
