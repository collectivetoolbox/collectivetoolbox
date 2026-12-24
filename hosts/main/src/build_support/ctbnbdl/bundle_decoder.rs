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

//! `.ctbnbdl` (`CtbNodeBundle1`, `CtbNodeBundle2`, and `CtbNodeBundle3`) recursive
//! checksummed-section and resilient stream decoder.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Single decoded node from a `.ctbnbdl` bundle together with its verified `Dc 545`
/// section digest and optional `Dc 1964` (`PreviousSectionDigest`) link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedBundleNode {
    /// Decoded graph node (`id`, `tokens`, `created_ns`).
    pub node: GraphNode,
    /// Verified 32-byte `Dc 545` SHA-256 digest of the node's `543..544` section (`None` on bare unchecksummed v1 nodes).
    pub section_digest: Option<[u8; 32]>,
    /// Recorded 32-byte `PreviousSectionDigest` inside `543..544`, if present.
    pub previous_section_digest: Option<[u8; 32]>,
}

const MAX_SECTION_NESTING_DEPTH: usize = 64;

const fn is_ascii_whitespace_shorthand(tok: DcShorthand) -> bool {
    matches!(tok, DcShorthand::Unicode(0x09 | 0x0A | 0x0D | 0x20))
}

fn skip_ascii_whitespace_at(
    payload: &[u8],
    pos: &mut usize,
    version: BundleFormatVersion,
) {
    while *pos < payload.len() {
        if let Ok((StreamItem::Token(tok), next_pos)) =
            read_stream_item_for_version(payload, *pos, version, false)
            && is_ascii_whitespace_shorthand(tok)
        {
            *pos = next_pos;
        } else {
            break;
        }
    }
}

fn parse_sha256_checksum_item_at(
    payload: &[u8],
    pos: &mut usize,
    version: BundleFormatVersion,
    framing: CtbnbdlFramingDcs,
    context_label: &str,
) -> Result<[u8; 32]> {
    let (ck_item, after_ck) =
        read_stream_item_for_version(payload, *pos, version, false)
            .with_context(|| {
                format!("Missing [checksum] payload in {context_label}")
            })?;
    *pos = after_ck;

    match ck_item {
        StreamItem::Binary {
            meta_tokens,
            bin_payload,
            ..
        } => {
            ensure!(
                meta_tokens.as_slice() == [framing.sha256_format]
                    && bin_payload.len() == 32,
                "Expected 32-byte {} checksum in {context_label}, found meta={meta_tokens:?} len={}",
                framing.sha256_format,
                bin_payload.len()
            );
            let mut out = [0u8; 32];
            out.copy_from_slice(bin_payload);
            Ok(out)
        }
        StreamItem::Token(DcShorthand::Short(203)) => {
            let mut ck_tokens = vec![DcShorthand::Short(203)];
            let mut closed_204 = false;
            while *pos < payload.len() {
                let (it, np) = read_stream_item_for_version(payload, *pos, version, false)?;
                *pos = np;
                let StreamItem::Token(t) = it else {
                    bail!(
                        "Unexpected binary chunk inside textual checksum in {context_label}"
                    );
                };
                ck_tokens.push(t);
                if t == DcShorthand::Short(204) {
                    closed_204 = true;
                    break;
                }
            }
            ensure!(
                closed_204,
                "Unterminated textual checksum in {context_label}"
            );
            ensure!(
                ck_tokens.get(1) == Some(&framing.sha256_format),
                "Unsupported textual checksum format in {context_label}"
            );
            let mut synth = Vec::with_capacity(ck_tokens.len());
            synth.push(DcShorthand::Short(203));
            if let Some(rest) = ck_tokens.get(2..) {
                synth.extend_from_slice(rest);
            }
            let (decoded_ck, consumed_ck) =
                try_parse_textual_encapsulation(&synth, 0)?
                    .context("Malformed textual checksum encapsulation")?;
            ensure!(
                consumed_ck == synth.len() && decoded_ck.len() == 32,
                "Expected 32-byte textual SHA-256 digest in {context_label}"
            );
            let mut out = [0u8; 32];
            out.copy_from_slice(&decoded_ck);
            Ok(out)
        }
        StreamItem::Token(other) => {
            bail!(
                "Expected Dc 203 [checksum] in {context_label}, found {other}"
            );
        }
    }
}

/// Parses a bare `617..618` node, a leaf `543 [1964 <prev>]? 617..618 [1941..]? 544 545 <sha>`
/// checksummed node section, or a nested outer `543 [1964 <prev>]? <child sections...> 544 545 <sha>`
/// checksummed region.
///
/// Returns `Ok(Some((is_leaf_node, recorded_prev_digest, verified_section_digest)))` for checksummed
/// sections, or `Ok(None)` for bare `617..618` nodes.
#[allow(
    clippy::too_many_lines,
    reason = "Single recursive checksummed-section parser handles leaf nodes, timestamps, optional PreviousSectionDigest links, and nested outer regions together"
)]
pub(crate) fn parse_record_or_region_at(
    payload: &[u8],
    pos: &mut usize,
    version: BundleFormatVersion,
    framing: CtbnbdlFramingDcs,
    depth: usize,
    last_leaf_digest: &mut Option<(u128, [u8; 32])>,
    out_nodes: &mut Vec<DecodedBundleNode>,
) -> Result<Option<(bool, Option<[u8; 32]>, [u8; 32])>> {
    use crate::sha2::{Digest, Sha256};

    ensure!(
        depth <= MAX_SECTION_NESTING_DEPTH,
        "Exceeded maximum nested checksummed section depth ({MAX_SECTION_NESTING_DEPTH}) in .ctbnbdl"
    );

    let (first_item, after_first) =
        read_stream_item_for_version(payload, *pos, version, false)?;
    let StreamItem::Token(first_tok) = first_item else {
        bail!(
            "Expected section opener or node opener in .ctbnbdl, found binary encapsulation"
        );
    };

    if first_tok == framing.begin_node {
        let (id, tokens) = parse_bare_node_at(payload, pos, version, framing)?;
        out_nodes.push(DecodedBundleNode {
            node: GraphNode {
                id,
                tokens,
                comment: String::new(),
                created_ns: None,
            },
            section_digest: None,
            previous_section_digest: None,
        });
        return Ok(None);
    }

    ensure!(
        first_tok == framing.begin_checksummed_section,
        "Expected {} (Begin checksummed section) or {} (Begin graph node definition), found {first_tok}",
        framing.begin_checksummed_section,
        framing.begin_node
    );
    let section_body_start = after_first;
    *pos = after_first;

    skip_ascii_whitespace_at(payload, pos, version);

    let mut recorded_prev_digest: Option<[u8; 32]> = None;
    if let Some(prev_dc) = framing.previous_section_digest
        && let Ok((StreamItem::Token(peek_tok), after_prev_tag)) =
            read_stream_item_for_version(payload, *pos, version, false)
        && peek_tok == prev_dc
    {
        *pos = after_prev_tag;
        let prev_sha = parse_sha256_checksum_item_at(
            payload,
            pos,
            version,
            framing,
            "PreviousSectionDigest",
        )?;
        recorded_prev_digest = Some(prev_sha);
        skip_ascii_whitespace_at(payload, pos, version);
    }

    let (inner_peek, _) = read_stream_item_for_version(payload, *pos, version, false)
        .context("Truncated checksummed section in .ctbnbdl")?;
    let StreamItem::Token(inner_tok) = inner_peek else {
        bail!(
            "Unexpected binary encapsulation at start of checksummed section body in .ctbnbdl"
        );
    };

    if inner_tok == framing.begin_node {
        let (id, tokens) = parse_bare_node_at(payload, pos, version, framing)?;

        let before_meta_or_end = *pos;
        let (after_node_item, after_meta_tok_pos) =
            read_stream_item_for_version(
                payload,
                before_meta_or_end,
                version,
                false,
            )
        .with_context(|| {
            format!(
                "Truncated checksummed section after node l{id} (missing {})",
                framing.end_checksummed_section
            )
        })?;
        let StreamItem::Token(after_node_tok) = after_node_item else {
            bail!(
                "Unexpected binary chunk after node l{id} inside checksummed section"
            );
        };

        let (created_ns, section_body_end) = if after_node_tok
            == framing.end_checksummed_section
        {
            *pos = after_meta_tok_pos;
            (None, before_meta_or_end)
        } else {
            if let Some(expected_ts_dc) = framing.section_node_creation_time {
                ensure!(
                    after_node_tok == expected_ts_dc,
                    "Expected {} (SectionTimestampNodeCreationTime) or {} after node l{id}, found {after_node_tok}",
                    expected_ts_dc,
                    framing.end_checksummed_section
                );
            }
            *pos = after_meta_tok_pos;
            let (tm_open, after_tm_open) =
                read_stream_item_for_version(payload, *pos, version, false)?;
            ensure!(
                matches!(tm_open, StreamItem::Token(t) if t == framing.begin_time_moment),
                "Expected {} (Begin time moment) after SectionTimestampNodeCreationTime for l{id}",
                framing.begin_time_moment
            );
            let (tm_fmt, after_tm_fmt) =
                read_stream_item_for_version(payload, after_tm_open, version, false)?;
            ensure!(
                matches!(tm_fmt, StreamItem::Token(t) if t == framing.ns_since_epoch_format),
                "Expected {} (NsSinceEpoch) in creation timestamp for l{id}",
                framing.ns_since_epoch_format
            );
            *pos = after_tm_fmt;
            let ts_ns = parse_signed_dc_i128_at(payload, pos, version)?;
            let (tm_close, after_tm_close) =
                read_stream_item_for_version(payload, *pos, version, false)?;
            ensure!(
                matches!(tm_close, StreamItem::Token(t) if t == framing.end_time_moment),
                "Expected {} (End time moment) after creation timestamp integer for l{id}",
                framing.end_time_moment
            );
            let sec_end = after_tm_close;
            let (sec_close, after_sec_close) =
                read_stream_item_for_version(payload, sec_end, version, false)?;
            ensure!(
                matches!(sec_close, StreamItem::Token(t) if t == framing.end_checksummed_section),
                "Expected {} (End checksummed section) after creation timestamp for l{id}",
                framing.end_checksummed_section
            );
            *pos = after_sec_close;
            (Some(ts_ns), sec_end)
        };

        let (digest_tag_item, after_digest_tag) =
            read_stream_item_for_version(payload, *pos, version, false).with_context(
                || {
                    format!(
                        "Missing {} (Section digest) after checksummed section for l{id}",
                        framing.section_digest
                    )
                },
            )?;
        ensure!(
            matches!(digest_tag_item, StreamItem::Token(t) if t == framing.section_digest),
            "Expected {} (Section digest) after {} for l{id}",
            framing.section_digest,
            framing.end_checksummed_section
        );
        *pos = after_digest_tag;

        let label = format!("SectionDigest for l{id}");
        let expected_digest = parse_sha256_checksum_item_at(
            payload, pos, version, framing, &label,
        )?;
        let section_slice = payload
            .get(section_body_start..section_body_end)
            .context("Invalid checksummed section byte span")?;
        let actual_digest: [u8; 32] = Sha256::digest(section_slice).into();
        ensure!(
            actual_digest == expected_digest,
            "Checksum mismatch in .ctbnbdl section for node l{id}"
        );

        if let (Some((prev_id, prev_sha)), Some(rec_prev)) =
            (*last_leaf_digest, recorded_prev_digest)
            && prev_id.checked_add(1) == Some(id)
        {
            ensure!(
                rec_prev == prev_sha,
                "PreviousSectionDigest mismatch in .ctbnbdl section for node l{id} (does not match contiguous predecessor l{prev_id})"
            );
        }
        *last_leaf_digest = Some((id, actual_digest));

        out_nodes.push(DecodedBundleNode {
            node: GraphNode {
                id,
                tokens,
                comment: String::new(),
                created_ns,
            },
            section_digest: Some(actual_digest),
            previous_section_digest: recorded_prev_digest,
        });
        return Ok(Some((true, recorded_prev_digest, actual_digest)));
    }

    // Nested outer checksummed region wrapping zero or more child sections / nodes
    let mut prev_child_region_digest: Option<[u8; 32]> = None;
    let mut section_body_end: Option<usize> = None;
    while *pos < payload.len() {
        skip_ascii_whitespace_at(payload, pos, version);
        let item_pos = *pos;
        let (child_item, after_child_tok) =
            read_stream_item_for_version(payload, item_pos, version, false)?;
        let StreamItem::Token(child_tok) = child_item else {
            bail!(
                "Unexpected binary encapsulation inside nested .ctbnbdl checksummed region"
            );
        };
        if child_tok == framing.end_checksummed_section {
            section_body_end = Some(item_pos);
            *pos = after_child_tok;
            break;
        }
        if child_tok == framing.begin_checksummed_section
            || child_tok == framing.begin_node
        {
            if let Some((is_leaf, child_rec_prev, child_sha)) =
                parse_record_or_region_at(
                    payload,
                    pos,
                    version,
                    framing,
                    depth.saturating_add(1),
                    last_leaf_digest,
                    out_nodes,
                )?
                && !is_leaf
            {
                if let (Some(exp_prev), Some(rec_prev)) =
                    (prev_child_region_digest, child_rec_prev)
                {
                    ensure!(
                        rec_prev == exp_prev,
                        "PreviousSectionDigest mismatch between sibling nested .ctbnbdl regions"
                    );
                }
                prev_child_region_digest = Some(child_sha);
            }
        } else {
            bail!(
                "Unexpected token {child_tok} inside nested .ctbnbdl checksummed region"
            );
        }
    }

    let sec_end = section_body_end.with_context(|| {
        format!(
            "Unterminated nested checksummed region in .ctbnbdl (missing {})",
            framing.end_checksummed_section
        )
    })?;
    let (digest_tag_item, after_digest_tag) =
        read_stream_item_for_version(payload, *pos, version, false).with_context(|| {
            format!(
                "Missing {} (Section digest) after nested checksummed region",
                framing.section_digest
            )
        })?;
    ensure!(
        matches!(digest_tag_item, StreamItem::Token(t) if t == framing.section_digest),
        "Expected {} (Section digest) after {} on nested checksummed region",
        framing.section_digest,
        framing.end_checksummed_section
    );
    *pos = after_digest_tag;

    let expected_outer_digest = parse_sha256_checksum_item_at(
        payload,
        pos,
        version,
        framing,
        "nested region SectionDigest",
    )?;
    let section_slice = payload
        .get(section_body_start..sec_end)
        .context("Invalid nested checksummed region byte span")?;
    let actual_outer_digest: [u8; 32] = Sha256::digest(section_slice).into();
    ensure!(
        actual_outer_digest == expected_outer_digest,
        "Checksum mismatch in nested .ctbnbdl region section"
    );

    Ok(Some((false, recorded_prev_digest, actual_outer_digest)))
}

pub(crate) fn find_next_record_resync_offset(
    payload: &[u8],
    from_pos: usize,
    is_dctf: bool,
    framing: CtbnbdlFramingDcs,
    checksummed_only: bool,
) -> usize {
    if !is_dctf || from_pos >= payload.len() {
        return payload.len();
    }
    let mut sec_marker = Vec::with_capacity(8);
    if push_dctf_token(&mut sec_marker, framing.begin_checksummed_section)
        .is_err()
        || sec_marker.is_empty()
    {
        return payload.len();
    }
    let mut node_marker = Vec::with_capacity(8);
    if !checksummed_only {
        let _ = push_dctf_token(&mut node_marker, framing.begin_node);
    }

    let mut cur = from_pos;
    while cur < payload.len() {
        // Reason for fallback: cur < payload.len() guarantees cur.. is in-bounds.
        let tail = payload.get(cur..).unwrap_or_default();
        if tail.starts_with(&sec_marker)
            || (!node_marker.is_empty() && tail.starts_with(&node_marker))
        {
            return cur;
        }
        cur = cur.saturating_add(1);
    }
    payload.len()
}

/// Extracts `(expected_sha256, post_preamble_offset)` from a v3/v4 `.ctbnbdl` bundle's
/// ASCII preamble SHA-256 footer if present, verifying that `Sha256(bytes[post_preamble_offset..])`
/// equals `expected_sha256`.
///
/// Returns `Ok(None)` for v1/v2 bundles or older v3/v4 buffers that do not end their ASCII
/// preamble with `CTBNBDL_BODY_SHA256_FOOTER_SUFFIX`.
pub fn verify_ctbnbdl_preamble_body_sha256(
    bytes: &[u8],
) -> Result<Option<([u8; 32], usize)>> {
    use crate::sha2::{Digest, Sha256};

    let header_len = CTBNBDL_MAGIC.len().saturating_add(DCMM_HEADER.len());
    if bytes.len() < header_len {
        return Ok(None);
    }
    if !bytes.starts_with(&CTBNBDL_MAGIC)
        && !bytes.starts_with(&CTBNBDL_MAGIC_V3)
    {
        return Ok(None);
    }
    let Some(after_hdr) = bytes.get(header_len..) else {
        return Ok(None);
    };
    // Reason for fallback: an empty v3/v4 bundle with zero nodes contains no non-ASCII DcTF bytes, so its ASCII preamble spans to EOF.
    let ascii_len = after_hdr
        .iter()
        .position(|&b| b >= 0x80)
        .unwrap_or(after_hdr.len());
    let Some(ascii_preamble) = after_hdr.get(..ascii_len) else {
        return Ok(None);
    };
    let Some(before_suffix) = ascii_preamble
        .strip_suffix(CTBNBDL_BODY_SHA256_FOOTER_SUFFIX.as_bytes())
    else {
        return Ok(None);
    };
    ensure!(
        before_suffix.len()
            >= 64usize.saturating_add(CTBNBDL_BODY_SHA256_FOOTER_PREFIX.len()),
        "Truncated preamble SHA-256 footer in .ctbnbdl buffer"
    );
    let hex_start = before_suffix.len().saturating_sub(64);
    let (before_hex, hex_bytes) = before_suffix.split_at(hex_start);
    ensure!(
        before_hex.ends_with(CTBNBDL_BODY_SHA256_FOOTER_PREFIX.as_bytes()),
        "Malformed preamble SHA-256 footer prefix before 64-byte hex digest in .ctbnbdl buffer"
    );
    let decode_nibble = |b: u8| -> Option<u8> {
        char::from(b)
            .to_digit(16)
            .and_then(|d| u8::try_from(d).ok())
    };
    let mut expected_sha = [0u8; 32];
    for (idx, slot) in expected_sha.iter_mut().enumerate() {
        let hi_b = hex_bytes
            .get(idx.saturating_mul(2))
            .copied()
            .and_then(decode_nibble)
            .context("Non-hex digit in .ctbnbdl preamble SHA-256 footer")?;
        let lo_b = hex_bytes
            .get(idx.saturating_mul(2).saturating_add(1))
            .copied()
            .and_then(decode_nibble)
            .context("Non-hex digit in .ctbnbdl preamble SHA-256 footer")?;
        *slot = (hi_b << 4) | lo_b;
    }

    let post_preamble_offset = header_len.saturating_add(ascii_len);
    let body = bytes
        .get(post_preamble_offset..)
        .context("Bundle post-preamble offset out of bounds")?;
    let actual_sha: [u8; 32] = Sha256::digest(body).into();
    if actual_sha != expected_sha {
        let fmt_hex = |d: &[u8; 32]| -> String {
            use std::fmt::Write as _;
            let mut s = String::with_capacity(64);
            for byte in d {
                let _ = write!(s, "{byte:02x}");
            }
            s
        };
        bail!(
            "Post-preamble SHA-256 mismatch in .ctbnbdl footer: expected {}, found {}",
            fmt_hex(&expected_sha),
            fmt_hex(&actual_sha)
        );
    }
    Ok(Some((actual_sha, post_preamble_offset)))
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle1`, `CtbNodeBundle2`, `CtbNodeBundle3`, or `CtbNodeBundle4`) binary buffer
/// into its optional leading `Dc 641` watermark, decoded [`DecodedBundleNode`] records (including
/// verified `Dc 545` and `PreviousSectionDigest` SHA-256 digests), and any non-fatal warnings.
#[allow(
    clippy::too_many_lines,
    reason = "Handles v1/v2/v3 header detection, Markdown/noise preamble tolerance, watermark extraction, and resilient section recovery"
)]
pub fn decode_ctbnbdl_bundle_with_digests_inner(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
    resilient: bool,
) -> Result<(Option<u128>, Vec<DecodedBundleNode>, Vec<String>)> {
    let header_len = CTBNBDL_MAGIC.len().saturating_add(DCMM_HEADER.len());
    ensure!(
        bytes.len() >= header_len,
        ".ctbnbdl buffer is shorter than the {header_len}-byte header ({} bytes)",
        bytes.len()
    );
    // Reason for fallback: bytes.len() >= header_len was just verified above.
    let magic_part = bytes.get(..CTBNBDL_MAGIC.len()).unwrap_or_default();
    // Reason for fallback: bytes.len() >= header_len was just verified above.
    let dcmm_part = bytes
        .get(CTBNBDL_MAGIC.len()..header_len)
        .unwrap_or_default();
    let (version, is_dctf) = if magic_part == CTBNBDL_MAGIC {
        ensure!(
            dcmm_part == DCMM_HEADER,
            "Invalid DcMixed3 header in v4 .ctbnbdl buffer"
        );
        (BundleFormatVersion::V4, true)
    } else if magic_part == CTBNBDL_MAGIC_V3 {
        ensure!(
            dcmm_part == DCMM_HEADER_V2,
            "Invalid DcMixed2 header in v3 .ctbnbdl buffer"
        );
        (BundleFormatVersion::V3, true)
    } else if magic_part == CTBNBDL_MAGIC_V2 {
        ensure!(
            dcmm_part == DCMM_HEADER_V2,
            "Invalid DcMixed2 header in v2 .ctbnbdl buffer"
        );
        (BundleFormatVersion::V2, true)
    } else if magic_part == CTBNBDL_MAGIC_V1 {
        ensure!(
            dcmm_part == DCMM_HEADER_V1,
            "Invalid DcMixed1 header in v1 .ctbnbdl buffer"
        );
        (BundleFormatVersion::V1, false)
    } else {
        bail!(
            "Invalid .ctbnbdl magic bytes: expected {CTBNBDL_MAGIC:?}, {CTBNBDL_MAGIC_V3:?}, {CTBNBDL_MAGIC_V2:?}, or {CTBNBDL_MAGIC_V1:?}, found {magic_part:?}"
        );
    };

    // Reason for fallback: bytes.len() >= header_len was verified above.
    let payload = bytes.get(header_len..).unwrap_or_default();
    let mut pos = 0usize;
    let mut most_recent_node_id = None;
    let mut warnings = Vec::new();
    let mut warned_preamble_noise = false;

    while pos < payload.len() {
        match read_stream_item_for_version(payload, pos, version, false) {
            Ok((StreamItem::Token(tok), next_pos)) => {
                if tok == framing.begin_checksummed_section
                    || tok == framing.begin_node
                {
                    break;
                }
                if tok == DC_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
                    && most_recent_node_id.is_none()
                {
                    let mut wm_pos = next_pos;
                    match read_atom_dc_from_bytes(
                        payload, &mut wm_pos, version, framing,
                    )
                    .and_then(|wm_sh| wm_sh.to_global_id())
                    {
                        Ok(wm_id)
                            if (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                                .contains(&wm_id) =>
                        {
                            most_recent_node_id = Some(wm_id);
                            pos = wm_pos;
                        }
                        Ok(wm_id) => {
                            let msg = format!(
                                "System graph most_recent node ID l{wm_id} in .ctbnbdl is outside the System block ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
                            );
                            if !resilient {
                                bail!("{msg}");
                            }
                            warnings.push(msg);
                            pos = find_next_record_resync_offset(
                                payload, next_pos, is_dctf, framing, false,
                            );
                        }
                        Err(err) => {
                            if !resilient {
                                return Err(err.context(
                                    "Invalid or missing [atom_dc] node ID after Dc 641 in .ctbnbdl",
                                ));
                            }
                            warnings.push(format!(
                                "Corrupted Dc 641 header pin at byte offset {}: {err:#}",
                                header_len.saturating_add(pos)
                            ));
                            pos = find_next_record_resync_offset(
                                payload, next_pos, is_dctf, framing, false,
                            );
                        }
                    }
                    continue;
                }
                let is_expected_preamble = is_ascii_whitespace_shorthand(tok)
                    || (matches!(
                        version,
                        BundleFormatVersion::V3 | BundleFormatVersion::V4
                    ) && matches!(tok, DcShorthand::Unicode(_)));
                if !is_expected_preamble && !warned_preamble_noise {
                    warnings.push(format!(
                        "Ignored unexpected preamble token {tok} before first node at byte offset {}",
                        header_len.saturating_add(pos)
                    ));
                    warned_preamble_noise = true;
                }
                pos = next_pos;
            }
            Ok((StreamItem::Binary { .. }, next_pos)) => {
                if !warned_preamble_noise {
                    warnings.push(format!(
                        "Ignored unexpected binary encapsulation before first node at byte offset {}",
                        header_len.saturating_add(pos)
                    ));
                    warned_preamble_noise = true;
                }
                pos = next_pos;
            }
            Err(err) => {
                if !resilient {
                    return Err(err);
                }
                warnings.push(format!(
                    "Skipped invalid preamble bytes at byte offset {}: {err:#}",
                    header_len.saturating_add(pos)
                ));
                pos = find_next_record_resync_offset(
                    payload,
                    pos.saturating_add(1),
                    is_dctf,
                    framing,
                    false,
                );
            }
        }
    }

    let mut sec_marker = Vec::with_capacity(8);
    if is_dctf {
        let _ =
            push_dctf_token(&mut sec_marker, framing.begin_checksummed_section);
    }
    let mut saw_checksummed_section = false;
    let mut decoded_nodes = Vec::new();
    let mut last_leaf_digest: Option<(u128, [u8; 32])> = None;
    let mut prev_top_region_digest: Option<[u8; 32]> = None;

    while pos < payload.len() {
        skip_ascii_whitespace_at(payload, &mut pos, version);
        if pos >= payload.len() {
            break;
        }
        let rec_start = pos;
        // Reason for fallback: rec_start < payload.len() guarantees rec_start.. is in-bounds.
        let starts_with_sec = !sec_marker.is_empty()
            && payload
                .get(rec_start..)
                .unwrap_or_default()
                .starts_with(&sec_marker);
        if starts_with_sec {
            saw_checksummed_section = true;
        }
        let saved_len = decoded_nodes.len();
        let saved_leaf = last_leaf_digest;
        match parse_record_or_region_at(
            payload,
            &mut pos,
            version,
            framing,
            0,
            &mut last_leaf_digest,
            &mut decoded_nodes,
        ) {
            Ok(Some((false, rec_prev, region_sha))) => {
                if let (Some(exp_prev), Some(rp)) =
                    (prev_top_region_digest, rec_prev)
                    && rp != exp_prev
                {
                    let err = anyhow::anyhow!(
                        "PreviousSectionDigest mismatch between top-level .ctbnbdl regions at byte offset {}",
                        header_len.saturating_add(rec_start)
                    );
                    if !resilient {
                        return Err(err);
                    }
                    decoded_nodes.truncate(saved_len);
                    last_leaf_digest = saved_leaf;
                    warnings.push(format!(
                        "Quarantined corrupted .ctbnbdl region at byte offset {}: {err:#}",
                        header_len.saturating_add(rec_start)
                    ));
                    continue;
                }
                prev_top_region_digest = Some(region_sha);
            }
            Ok(_) => {}
            Err(err) => {
                if !resilient {
                    return Err(err);
                }
                decoded_nodes.truncate(saved_len);
                last_leaf_digest = saved_leaf;
                warnings.push(format!(
                    "Quarantined corrupted .ctbnbdl node section at byte offset {}: {err:#}",
                    header_len.saturating_add(rec_start)
                ));
                pos = find_next_record_resync_offset(
                    payload,
                    rec_start.saturating_add(1),
                    is_dctf,
                    framing,
                    saw_checksummed_section,
                );
            }
        }
    }

    if let Err(err) = verify_ctbnbdl_preamble_body_sha256(bytes) {
        if !resilient {
            return Err(err);
        }
        warnings.push(format!(
            "Preamble post-newline SHA-256 footer mismatch: {err:#}"
        ));
    }

    Ok((most_recent_node_id, decoded_nodes, warnings))
}

pub(crate) fn decode_ctbnbdl_bundle_inner(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
    resilient: bool,
) -> Result<(Option<u128>, Vec<GraphNode>, Vec<String>)> {
    let (wm, decoded, warnings) =
        decode_ctbnbdl_bundle_with_digests_inner(bytes, framing, resilient)?;
    let nodes = decoded.into_iter().map(|d| d.node).collect();
    Ok((wm, nodes, warnings))
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle1`, `CtbNodeBundle2`, `CtbNodeBundle3`, or `CtbNodeBundle4`) binary buffer
/// into its optional leading `Dc 641` system block most recent node ID and its list of
/// `GraphNode` entries, strictly verifying every `Dc 543..544 545` section digest and
/// contiguous `PreviousSectionDigest` link (while emitting warnings rather than failing on
/// stray preamble noise before the first node).
pub fn decode_ctbnbdl_bundle_with(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<(Option<u128>, Vec<GraphNode>)> {
    let (most_recent_node_id, nodes, _) =
        decode_ctbnbdl_bundle_inner(bytes, framing, false)?;
    Ok((most_recent_node_id, nodes))
}

/// Same as [`decode_ctbnbdl_bundle_with`], also returning per-node verified `Dc 545` /
/// `PreviousSectionDigest` digests and any non-fatal preamble warnings.
pub fn decode_ctbnbdl_bundle_with_digests(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<(Option<u128>, Vec<DecodedBundleNode>, Vec<String>)> {
    decode_ctbnbdl_bundle_with_digests_inner(bytes, framing, false)
}

/// Resiliently decodes a `.ctbnbdl` (`CtbNodeBundle1`, `CtbNodeBundle2`, or `CtbNodeBundle3`)
/// binary buffer, quarantining any corrupted or checksum-mismatched node section while recovering
/// all remaining valid nodes and returning diagnostic warnings for every skipped section.
pub fn decode_ctbnbdl_bundle_resilient_with(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<(Option<u128>, Vec<GraphNode>, Vec<String>)> {
    decode_ctbnbdl_bundle_inner(bytes, framing, true)
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle1`, `CtbNodeBundle2`, `CtbNodeBundle3`, or `CtbNodeBundle4`) binary buffer
/// back into a list of `GraphNode` entries (with empty comments, as `.ctbnbdl` stores only the
/// semantic Dc stream).
pub fn decode_nodes_from_ctbnbdl_bytes_with(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<GraphNode>> {
    let (_most_recent, nodes) = decode_ctbnbdl_bundle_with(bytes, framing)?;
    Ok(nodes)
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
    use crate::sha2::{Digest, Sha256};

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
            is_associated_with: DcShorthand::Short(598),
            is_deterministic: Some(DcShorthand::Short(2736)),
            is_member_of: Some(DcShorthand::Short(2737)),
            is_license_text_of: Some(DcShorthand::Short(2738)),
            is_licensed_under: Some(DcShorthand::Short(2739)),
        }
    }

    #[test]
    fn test_v3_bootstrap_markdown_placement_and_cross_fragment_digest_chain()
    -> Result<()> {
        assert!(
            CTBNBDL_BOOTSTRAP_MARKDOWN.is_ascii(),
            "Bootstrap Markdown header must remain 100% pure ASCII"
        );
        for (name, content) in CTBNBDL_BOOTSTRAP_MINI_FILES {
            assert!(
                name.is_ascii() && content.is_ascii(),
                "Embedded mini/{name} must remain 100% pure ASCII"
            );
        }
        let framing = test_framing();
        let base = SYSTEM_REGION_START;
        // Build 6 nodes:
        // l0: value node "old" (will become inactive when l2 is superseded by l4)
        // l1: 584 543 572 (Has a CanonicalName)
        // l2: 610 l1 l0 (Has value -> l0)
        // l3: value node "new"
        // l4: 610 l1 l3 (new Has value -> l3)
        // l5: 591 l4 l2 (Supersedes l4 over l2 -> marks l2, l5, l0 inactive!)
        let nodes = vec![
            GraphNode {
                id: base,
                tokens: vec![DcShorthand::Unicode(111)],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_001),
            },
            GraphNode {
                id: base + 1,
                tokens: vec![
                    DcShorthand::Short(584),
                    DcShorthand::Short(543),
                    DcShorthand::Short(572),
                ],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_002),
            },
            GraphNode {
                id: base + 2,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base),
                ],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_003),
            },
            GraphNode {
                id: base + 3,
                tokens: vec![DcShorthand::Unicode(110)],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_004),
            },
            GraphNode {
                id: base + 4,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base + 3),
                ],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_005),
            },
            GraphNode {
                id: base + 5,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(base + 4),
                    DcShorthand::Long(base + 2),
                ],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_006),
            },
        ];

        // Force 2 nodes per bundle bucket (with plenty of byte room for Markdown)
        // so unsplit produces 3 fragments, active produces 2 fragments, history produces 2 fragments!
        let sets = encode_all_graph_bundle_sets_with_limits(
            &nodes,
            framing,
            2,
            MAX_BYTES_PER_BUNDLE,
        )?;
        assert_eq!(sets.unsplit_bundles.len(), 3);
        assert!(sets.active_bundles.len() >= 2);
        assert!(sets.history_bundles.len() >= 2);

        let expected_md_prefix = {
            let preamble = build_ctbnbdl_bootstrap_preamble();
            assert!(
                preamble.is_ascii(),
                "Combined bootstrap preamble must remain 100% pure ASCII"
            );
            let mut p = Vec::new();
            p.extend_from_slice(&CTBNBDL_MAGIC);
            p.extend_from_slice(&DCMM_HEADER);
            p.push(b'\n');
            p.extend_from_slice(preamble.as_bytes());
            if !preamble.ends_with('\n') {
                p.push(b'\n');
            }
            p
        };

        let expected_subsequent_prefix = {
            assert!(
                CTBNBDL_SUBSEQUENT_PREAMBLE.is_ascii(),
                "Subsequent bundle pointer notice must remain 100% pure ASCII"
            );
            let mut p = Vec::new();
            p.extend_from_slice(&CTBNBDL_MAGIC);
            p.extend_from_slice(&DCMM_HEADER);
            p.push(b'\n');
            p.extend_from_slice(CTBNBDL_SUBSEQUENT_PREAMBLE.as_bytes());
            if !CTBNBDL_SUBSEQUENT_PREAMBLE.ends_with('\n') {
                p.push(b'\n');
            }
            p
        };

        // 1. First unsplit fragment & first active fragment start with exact pure-ASCII Markdown block;
        //    subsequent unsplit/active fragments and ALL history fragments start with the short
        //    `CTBNBDL_SUBSEQUENT_PREAMBLE` pointer notice instead!
        assert!(sets.unsplit_bundles[0].1.starts_with(&expected_md_prefix));
        assert!(
            sets.unsplit_bundles[1]
                .1
                .starts_with(&expected_subsequent_prefix)
        );
        assert!(
            sets.unsplit_bundles[2]
                .1
                .starts_with(&expected_subsequent_prefix)
        );

        assert!(sets.active_bundles[0].1.starts_with(&expected_md_prefix));
        assert!(
            sets.active_bundles[1]
                .1
                .starts_with(&expected_subsequent_prefix)
        );

        for (_, hist_bytes) in &sets.history_bundles {
            assert!(hist_bytes.starts_with(&expected_subsequent_prefix));
        }

        // 1b. Also verify a V3 -> V4 version cutover within the same bundle set:
        //     only the very first (V3) bundle gets the full bootstrap preamble, while
        //     the V4 cutover bundle gets `CTBNBDL_SUBSEQUENT_PREAMBLE`!
        {
            let mut mixed_secs = pre_encode_chained_node_sections(&nodes[..2], framing)?;
            mixed_secs[0].bundle_version = BundleFormatVersion::V3;
            mixed_secs[1].bundle_version = BundleFormatVersion::V4;
            let cutover_bundles = pack_pre_encoded_sections_into_bundles(
                mixed_secs.iter(),
                framing,
                MAX_NODES_PER_BUNDLE,
                MAX_BYTES_PER_BUNDLE,
                None,
                true,
            )?;
            assert_eq!(cutover_bundles.len(), 2);
            let mut v3_boot_prefix = Vec::new();
            v3_boot_prefix.extend_from_slice(&CTBNBDL_MAGIC_V3);
            v3_boot_prefix.extend_from_slice(&DCMM_HEADER_V2);
            v3_boot_prefix.push(b'\n');
            v3_boot_prefix.extend_from_slice(
                build_ctbnbdl_bootstrap_preamble().as_bytes(),
            );
            assert!(cutover_bundles[0].1.starts_with(&v3_boot_prefix));
            assert!(
                cutover_bundles[1]
                    .1
                    .starts_with(&expected_subsequent_prefix),
                "V4 cutover fragment must carry short pointer notice, not duplicate full bootstrap preamble"
            );
            assert!(
                verify_ctbnbdl_preamble_body_sha256(&cutover_bundles[0].1)?
                    .is_some()
            );
            assert!(
                verify_ctbnbdl_preamble_body_sha256(&cutover_bundles[1].1)?
                    .is_some()
            );
        }

        // Every bundle ends with `\n` and carries a valid post-newline SHA-256 footer!
        for (_, b) in sets
            .unsplit_bundles
            .iter()
            .chain(sets.active_bundles.iter())
            .chain(sets.history_bundles.iter())
        {
            assert_eq!(b.last(), Some(&b'\n'));
            let Some((expected_sha, post_off)) =
                verify_ctbnbdl_preamble_body_sha256(b)?
            else {
                panic!("Expected every v3/v4 bundle to carry post-newline SHA-256 footer");
            };
            let actual_sha: [u8; 32] = Sha256::digest(&b[post_off..]).into();
            assert_eq!(expected_sha, actual_sha);

            // Tampering with trailing whitespace after the last section (outside `Dc 543..544`)
            // must be caught by the post-newline SHA-256 footer in strict mode and emit a
            // warning while recovering all nodes in resilient mode!
            let mut extra_ws = b.clone();
            extra_ws.push(b'\n');
            let footer_err =
                decode_ctbnbdl_bundle_with(&extra_ws, framing).unwrap_err();
            assert!(
                format!("{footer_err:#}")
                    .contains("Post-preamble SHA-256 mismatch"),
                "Expected Post-preamble SHA-256 mismatch error, got: {footer_err:#}"
            );
            let (_, res_nodes, res_warnings) =
                decode_ctbnbdl_bundle_resilient_with(&extra_ws, framing)?;
            assert!(!res_nodes.is_empty());
            assert!(
                res_warnings
                    .iter()
                    .any(|w| w.contains("Post-preamble SHA-256 mismatch")),
                "Expected resilient footer warning, got: {res_warnings:?}"
            );
        }

        // 2. Decode all unsplit fragments with zero warnings and verify unbroken cross-fragment hash chain!
        let mut all_unsplit_decoded = Vec::new();
        for (_, b) in &sets.unsplit_bundles {
            let (wm, dec, warnings) =
                decode_ctbnbdl_bundle_with_digests(b, framing)?;
            assert_eq!(wm, None);
            assert!(warnings.is_empty(), "Unexpected warnings: {warnings:?}");
            all_unsplit_decoded.extend(dec);
        }
        assert_eq!(all_unsplit_decoded.len(), 6);
        assert_eq!(all_unsplit_decoded[0].previous_section_digest, None);
        for i in 1..all_unsplit_decoded.len() {
            assert_eq!(
                all_unsplit_decoded[i].previous_section_digest,
                all_unsplit_decoded[i - 1].section_digest,
                "Node {i} must chain directly to node {}'s section digest (even across .ctbnbdl fragment boundaries)",
                i - 1
            );
        }

        // 3. Decode active + history splits: each node keeps its exact canonical `(prev_digest, section_digest)`!
        let mut split_union = Vec::new();
        for (_, b) in sets.active_bundles.iter().chain(sets.history_bundles.iter())
        {
            let (wm, dec, warnings) =
                decode_ctbnbdl_bundle_with_digests(b, framing)?;
            assert_eq!(wm, Some(base + 5));
            assert!(warnings.is_empty());
            split_union.extend(dec);
        }
        split_union.sort_by_key(|d| d.node.id);
        assert_eq!(split_union, all_unsplit_decoded);

        // 4. Verify tamper detection on `PreviousSectionDigest` even when current node's `Dc 545` is recomputed!
        let (_, forged_n1_bytes) = {
            let wrong_prev = [0xAAu8; 32];
            let (bytes, sha) = encode_node_definition_dcmm2_bytes_with_prev(
                &nodes[1],
                Some(wrong_prev),
                true,
                framing,
            )?;
            (sha, bytes)
        };
        let mut tampered_bundle =
            encode_ctbnbdl_header_bytes(Some(base + 1), framing)?;
        let (n0_bytes, _) = encode_node_definition_dcmm2_bytes_with_prev(
            &nodes[0], None, true, framing,
        )?;
        tampered_bundle.extend_from_slice(&n0_bytes);
        tampered_bundle.extend_from_slice(&forged_n1_bytes);
        let err = decode_ctbnbdl_bundle_with(&tampered_bundle, framing)
            .unwrap_err();
        assert!(
            format!("{err:#}").contains("PreviousSectionDigest mismatch"),
            "Expected PreviousSectionDigest mismatch error, got: {err:#}"
        );

        Ok(())
    }

    #[test]
    fn test_nested_checksummed_regions_and_preamble_noise_warning() -> Result<()>
    {
        let framing = test_framing();
        let base = SYSTEM_REGION_START;
        let n0 = GraphNode {
            id: base,
            tokens: vec![DcShorthand::Unicode(65)],
            comment: String::new(),
            created_ns: Some(100),
        };
        let n1 = GraphNode {
            id: base + 1,
            tokens: vec![DcShorthand::Unicode(66)],
            comment: String::new(),
            created_ns: Some(200),
        };
        let (s0, d0) = encode_node_definition_dcmm2_bytes_with_prev(
            &n0, None, true, framing,
        )?;
        let (s1, _d1) = encode_node_definition_dcmm2_bytes_with_prev(
            &n1,
            Some(d0),
            true,
            framing,
        )?;

        // Wrap s0 and s1 inside two chained outer `543 .. 544 545` regions!
        let push_sha256_binary_frame =
            |out: &mut Vec<u8>,
             digest: &[u8; 32],
             framing: CtbnbdlFramingDcs|
             -> Result<()> {
                push_sha256_binary_frame_for_version(
                    out,
                    digest,
                    framing,
                    BundleFormatVersion::V4,
                )
            };
        let build_outer_region =
            |prev_reg: Option<[u8; 32]>, inner: &[u8]| -> Result<(Vec<u8>, [u8; 32])> {
                let mut reg = Vec::new();
                push_dctf_token(&mut reg, framing.begin_checksummed_section)?;
                let body_start = reg.len();
                if let Some(p) = prev_reg {
                    push_dctf_token(
                        &mut reg,
                        framing.previous_section_digest.unwrap(),
                    )?;
                    push_sha256_binary_frame(&mut reg, &p, framing)?;
                }
                reg.push(b'\n');
                reg.extend_from_slice(inner);
                let reg_sha: [u8; 32] =
                    Sha256::digest(&reg[body_start..]).into();
                push_dctf_token(&mut reg, framing.end_checksummed_section)?;
                push_dctf_token(&mut reg, framing.section_digest)?;
                push_sha256_binary_frame(&mut reg, &reg_sha, framing)?;
                reg.push(b'\n');
                Ok((reg, reg_sha))
            };

        let (outer0, outer0_sha) = build_outer_region(None, &s0)?;
        let (outer1, _) = build_outer_region(Some(outer0_sha), &s1)?;

        // Also inject a legacy v2 header with unexpected Short(517) noise before Dc 641 / first node:
        // decoder must warn rather than rejecting!
        let mut buf = Vec::new();
        buf.extend_from_slice(&CTBNBDL_MAGIC);
        buf.extend_from_slice(&DCMM_HEADER);
        push_dctf_token(&mut buf, DcShorthand::Short(517))?; // stray noise token before first node
        buf.extend_from_slice(&outer0);
        buf.extend_from_slice(&outer1);

        let (_, decoded, warnings) =
            decode_ctbnbdl_bundle_with_digests(&buf, framing)?;
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[0].node, n0);
        assert_eq!(decoded[1].node, n1);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("Ignored unexpected preamble token"));

        // Corrupting a byte inside outer1 (e.g. its newline before s1) must fail outer region digest verification!
        let corrupt_idx = buf.len() - outer1.len() + 65;
        let mut bad_outer = buf.clone();
        bad_outer[corrupt_idx] ^= 0x01;
        assert!(decode_ctbnbdl_bundle_with(&bad_outer, framing).is_err());

        Ok(())
    }

    #[test]
    fn test_node_checksums_sharded_subfolders_and_append_only() -> Result<()> {
        // Verify chunk 0..998 stay at root and chunk 999+ mirror `.ctbnodes` `85900/` subfolder!
        assert_eq!(
            format_checksum_chunk_rel_path(SYSTEM_REGION_START),
            "85899_34592.sha256"
        );
        let chunk_998_id = SYSTEM_REGION_START + 998 * 100;
        assert_eq!(
            format_checksum_chunk_rel_path(chunk_998_id),
            "85900_34392.sha256"
        );
        let chunk_999_id = SYSTEM_REGION_START + 999 * 100;
        assert_eq!(
            format_checksum_chunk_rel_path(chunk_999_id),
            "85900/85900_34492.sha256"
        );
        assert_eq!(
            format_chunk_rel_path(chunk_999_id).replace(".ctbnodes", ".sha256"),
            format_checksum_chunk_rel_path(chunk_999_id)
        );

        let dir = std::env::temp_dir().join(format!(
            "ctb_node_checksums_test_{}",
            std::process::id()
        ));
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        let mut digests = vec![
            (SYSTEM_REGION_START, [0x11u8; 32]),
            (SYSTEM_REGION_START + 1, [0x22u8; 32]),
        ];
        assert_eq!(write_node_checksums_to_dir(&dir, &digests)?, 1);
        assert_eq!(load_node_checksums_from_dir(&dir)?, digests);

        // Appending a 3rd node succeeds via O_APPEND
        digests.push((SYSTEM_REGION_START + 2, [0x33u8; 32]));
        assert_eq!(write_node_checksums_to_dir(&dir, &digests)?, 1);
        assert_eq!(load_node_checksums_from_dir(&dir)?, digests);

        // Mutating an existing node's checksum MUST fail the append-only check!
        let mut mutated = digests.clone();
        mutated[0].1 = [0xFFu8; 32];
        assert!(write_node_checksums_to_dir(&dir, &mutated).is_err());

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn test_encode_rejects_ambiguous_literal_dc203_followers() -> Result<()> {
        let framing = test_framing();

        // Literal Dc 203 followed by U+0000..=U+0004 (or any < 0xF4 byte, even after
        // a node-body 255 which doubles to 255 255 on the wire) cannot be disambiguated
        // in legacy CtbNodeBundle3 / DcMixed2 and must fail when writing V3, while
        // CtbNodeBundle4 / DcMixed3 encodes and decodes them losslessly!
        for cp in [0u32, 1, 2, 3, 4, u32::from(b'A'), 0x0080, 0x1000] {
            let mut direct_tokens = vec![
                DcShorthand::Short(203),
                DcShorthand::Unicode(cp),
            ];
            // Pad with 16 NULs so it would otherwise silently mimic a valid binary frame header in V3.
            direct_tokens.resize(18, DcShorthand::Unicode(0));
            let direct_node = GraphNode {
                id: SYSTEM_REGION_START,
                tokens: direct_tokens,
                comment: String::new(),
                created_ns: None,
            };
            assert!(
                encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
                    &direct_node,
                    framing,
                    BundleFormatVersion::V3,
                )
                .is_err(),
                "Expected V3 error encoding literal Dc 203 followed by U+{cp:04X}"
            );

            // V4 (CtbNodeBundle4 / DcMixed3) round-trips losslessly!
            let v4_bytes = encode_nodes_to_ctbnbdl_bytes_with(
                std::slice::from_ref(&direct_node),
                framing,
            )?;
            let (_, v4_decoded) = decode_ctbnbdl_bundle_with(&v4_bytes, framing)?;
            assert_eq!(v4_decoded, vec![direct_node]);

            let escaped_in_body = GraphNode {
                id: SYSTEM_REGION_START,
                tokens: vec![
                    DcShorthand::Short(255),
                    DcShorthand::Short(203),
                    DcShorthand::Unicode(cp),
                ],
                comment: String::new(),
                created_ns: None,
            };
            assert!(
                encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
                    &escaped_in_body,
                    framing,
                    BundleFormatVersion::V3,
                )
                .is_err(),
                "Expected V3 error encoding 255 203 U+{cp:04X} (which writes 255 255 203 on wire)"
            );
            let v4_esc_bytes = encode_nodes_to_ctbnbdl_bytes_with(
                std::slice::from_ref(&escaped_in_body),
                framing,
            )?;
            let (_, v4_esc_decoded) =
                decode_ctbnbdl_bundle_with(&v4_esc_bytes, framing)?;
            assert_eq!(v4_esc_decoded, vec![escaped_in_body]);
        }

        // Adjacent literal Dc 203 followed by Dc 203 is also ambiguous in V3 and rejected.
        let double_203 = GraphNode {
            id: SYSTEM_REGION_START,
            tokens: vec![DcShorthand::Short(203), DcShorthand::Short(203)],
            comment: String::new(),
            created_ns: None,
        };
        assert!(
            encode_bare_node_and_timestamp_dcmm2_bytes_with_version(
                &double_203,
                framing,
                BundleFormatVersion::V3,
            )
            .is_err()
        );

        // Unambiguous standalone Dc 203 (at end of node body or followed by >= 0xF4 non-encap Dc) still succeeds.
        let valid_node = GraphNode {
            id: SYSTEM_REGION_START,
            tokens: vec![
                DcShorthand::Short(298),
                DcShorthand::Short(203),
                DcShorthand::Short(299),
                DcShorthand::Short(203),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let encoded =
            encode_nodes_to_ctbnbdl_bytes_with(std::slice::from_ref(&valid_node), framing)?;
        let (_, decoded) = decode_ctbnbdl_bundle_with(&encoded, framing)?;
        assert_eq!(decoded, vec![valid_node]);

        Ok(())
    }
}
