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

/// Encodes a single `LedgerNode` (`id` + `tokens`) into its `Dc 617 .. Dc 618` token sequence:
/// `617 [atom_dc: l<id>] <escaped body tokens...> 618`.
#[must_use]
pub fn encode_node_definition_tokens_with(
    node: &LedgerNode,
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

/// Encodes a single `LedgerNode` into `DcMixed2` checksummed-section bytes:
/// `543 617 [atom_dc: l<id>] <escaped body tokens...> 618 [<SectionTimestampNodeCreationTime> 390 f487 6 f199 [11?] <base64> 7 391]? 544 545 <SHA-256 checksum>`.
pub fn encode_node_definition_dcmm2_bytes_with(
    node: &LedgerNode,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    use crate::sha2::{Digest, Sha256};

    let mut out = Vec::with_capacity(
        node.tokens
            .len()
            .saturating_add(16)
            .saturating_mul(4)
            .saturating_add(80),
    );
    push_dctf_token(&mut out, framing.begin_checksummed_section)?;
    let section_body_start = out.len();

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
        } else if tok == DcShorthand::Short(203)
            && let Some((raw_bytes, next_i)) =
                try_parse_textual_encapsulation(&node.tokens, i)?
        {
            out.extend_from_slice(&DC_203_DCTF_BYTES);
            out.push(DCMM_TYPE_BINARY_METADATA);
            let payload_len = u128::try_from(raw_bytes.len())?;
            out.extend_from_slice(&payload_len.to_be_bytes());
            out.extend_from_slice(&0u128.to_be_bytes());
            out.extend_from_slice(&raw_bytes);
            i = next_i;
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

    let section_body_end = out.len();
    let section_body = out
        .get(section_body_start..section_body_end)
        .context("Invalid checksummed section body slice")?;
    let digest: [u8; 32] = Sha256::digest(section_body).into();

    push_dctf_token(&mut out, framing.end_checksummed_section)?;
    push_dctf_token(&mut out, framing.section_digest)?;

    let mut meta_bytes = Vec::with_capacity(8);
    push_dctf_token(&mut meta_bytes, framing.sha256_format)?;
    out.extend_from_slice(&DC_203_DCTF_BYTES);
    out.push(DCMM_TYPE_BINARY_METADATA);
    out.extend_from_slice(&32u128.to_be_bytes());
    out.extend_from_slice(&u128::try_from(meta_bytes.len())?.to_be_bytes());
    out.extend_from_slice(&meta_bytes);
    out.extend_from_slice(&digest);

    Ok(out)
}

pub(crate) fn encode_ctbnbdl_header_bytes(
    most_recent_node_id: Option<u128>,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    let mut header = Vec::with_capacity(
        CTBNBDL_MAGIC
            .len()
            .saturating_add(DCMM_HEADER.len())
            .saturating_add(16),
    );
    header.extend_from_slice(&CTBNBDL_MAGIC);
    header.extend_from_slice(&DCMM_HEADER);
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
    }
    Ok(header)
}

/// Compiles a slice of `LedgerNode` entries into a `.ctbnbdl` (`CtbNodeBundle2`) binary buffer:
/// 8-byte `CTBNBDL\x02` magic + 21-byte `DcMixed2` header + optional `641 l<max_node_id>` most_recent
/// + `DcTF` encoded `543 617 .. 618 [<ts>]? 544 545 <checksum>` checksummed node sections.
pub fn encode_nodes_to_ctbnbdl_bytes_with(
    nodes: &[LedgerNode],
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    let most_recent_node_id = nodes.iter().map(|n| n.id).max();
    let header_bytes =
        encode_ctbnbdl_header_bytes(most_recent_node_id, framing)?;
    let mut bytes = Vec::with_capacity(
        header_bytes
            .len()
            .saturating_add(nodes.len().saturating_mul(96)),
    );
    bytes.extend_from_slice(&header_bytes);
    for node in nodes {
        let node_bytes =
            encode_node_definition_dcmm2_bytes_with(node, framing)?;
        bytes.extend_from_slice(&node_bytes);
    }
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

pub(crate) fn read_stream_item<'a>(
    payload: &'a [u8],
    pos: usize,
    is_v2: bool,
    escaped: bool,
) -> Result<(StreamItem<'a>, usize)> {
    let rem = payload
        .get(pos..)
        .context("Stream cursor out of bounds in .ctbnbdl")?;
    let dc203_bytes: &[u8] = if is_v2 {
        &DC_203_DCTF_BYTES
    } else {
        &DC_203_UTF8E128_BYTES
    };
    if !escaped
        && let Some(after_dc203) = rem.strip_prefix(dc203_bytes)
        && let Some(&type_byte) = after_dc203.first()
        && matches!(
            type_byte,
            DCMM_TYPE_BINARY
                | DCMM_TYPE_LEGACY_TEXT
                | DCMM_TYPE_BINARY_METADATA
                | DCMM_TYPE_BINARY_SHA256
                | DCMM_TYPE_LEGACY_SHA256
        )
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
        if type_byte == DCMM_TYPE_BINARY_METADATA {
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
        } else if type_byte == DCMM_TYPE_BINARY_SHA256
            || type_byte == DCMM_TYPE_LEGACY_SHA256
        {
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
            let decoded = if is_v2 {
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

    let decoded = if is_v2 {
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
    is_v2: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<DcShorthand> {
    let (item, next_pos) = read_stream_item(payload, *pos, is_v2, false)?;
    let StreamItem::Token(tok) = item else {
        bail!(
            "Unexpected binary encapsulation in [atom_dc] position in .ctbnbdl"
        );
    };
    *pos = next_pos;
    if tok == framing.escape {
        let (esc_item, after_esc) =
            read_stream_item(payload, *pos, is_v2, true)?;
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
    is_v2: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<(u128, Vec<DcShorthand>)> {
    let (open_item, after_open) =
        read_stream_item(payload, *pos, is_v2, false)?;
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
    let id_sh = read_atom_dc_from_bytes(payload, pos, is_v2, framing).context(
        "Invalid or missing [atom_dc] node ID after BeginGraphNodeDefinition",
    )?;
    let id = id_sh.to_global_id()?;

    let mut body_tokens = Vec::new();
    let mut closed = false;
    while *pos < payload.len() {
        let (item, next_pos) = read_stream_item(payload, *pos, is_v2, false)?;
        *pos = next_pos;
        match item {
            StreamItem::Token(tok) => {
                if tok == framing.end_node {
                    closed = true;
                    break;
                }
                if tok == framing.escape {
                    let (esc_item, after_esc) = read_stream_item(
                        payload, *pos, is_v2, true,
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
    is_v2: bool,
) -> Result<i128> {
    let (n_open, p1) = read_stream_item(payload, *pos, is_v2, false)?;
    ensure!(
        matches!(n_open, StreamItem::Token(DcShorthand::Short(6))),
        "Expected Dc 6 (Begin number) in node creation timestamp"
    );
    let (fmt_tok, p2) = read_stream_item(payload, p1, is_v2, false)?;
    ensure!(
        matches!(fmt_tok, StreamItem::Token(DcShorthand::Format(199))),
        "Expected f199 (Integer) in node creation timestamp"
    );
    *pos = p2;

    let mut is_negative = false;
    let (peek_item, p_after_sign) =
        read_stream_item(payload, *pos, is_v2, false)?;
    if matches!(peek_item, StreamItem::Token(DcShorthand::Short(11))) {
        is_negative = true;
        *pos = p_after_sign;
    }

    let mut mag: u128 = 0;
    let mut digit_count = 0usize;
    let mut closed = false;
    while *pos < payload.len() {
        let (item, next_pos) = read_stream_item(payload, *pos, is_v2, false)?;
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

pub(crate) fn parse_node_record_at(
    payload: &[u8],
    pos: &mut usize,
    is_v2: bool,
    framing: CtbnbdlFramingDcs,
) -> Result<LedgerNode> {
    use crate::sha2::{Digest, Sha256};

    let (first_item, after_first) =
        read_stream_item(payload, *pos, is_v2, false)?;
    let StreamItem::Token(first_tok) = first_item else {
        bail!(
            "Expected section opener or node opener in .ctbnbdl, found binary encapsulation"
        );
    };

    if first_tok == framing.begin_node {
        let (id, tokens) = parse_bare_node_at(payload, pos, is_v2, framing)?;
        return Ok(LedgerNode {
            id,
            tokens,
            comment: String::new(),
            created_ns: None,
        });
    }

    ensure!(
        first_tok == framing.begin_checksummed_section,
        "Expected {} (Begin checksummed section) or {} (Begin graph node definition), found {first_tok}",
        framing.begin_checksummed_section,
        framing.begin_node
    );
    let section_body_start = after_first;
    *pos = after_first;

    let (id, tokens) = parse_bare_node_at(payload, pos, is_v2, framing)?;

    let before_meta_or_end = *pos;
    let (after_node_item, after_meta_tok_pos) = read_stream_item(
        payload,
        before_meta_or_end,
        is_v2,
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
            read_stream_item(payload, *pos, is_v2, false)?;
        ensure!(
            matches!(tm_open, StreamItem::Token(t) if t == framing.begin_time_moment),
            "Expected {} (Begin time moment) after SectionTimestampNodeCreationTime for l{id}",
            framing.begin_time_moment
        );
        let (tm_fmt, after_tm_fmt) =
            read_stream_item(payload, after_tm_open, is_v2, false)?;
        ensure!(
            matches!(tm_fmt, StreamItem::Token(t) if t == framing.ns_since_epoch_format),
            "Expected {} (NsSinceEpoch) in creation timestamp for l{id}",
            framing.ns_since_epoch_format
        );
        *pos = after_tm_fmt;
        let ts_ns = parse_signed_dc_i128_at(payload, pos, is_v2)?;
        let (tm_close, after_tm_close) =
            read_stream_item(payload, *pos, is_v2, false)?;
        ensure!(
            matches!(tm_close, StreamItem::Token(t) if t == framing.end_time_moment),
            "Expected {} (End time moment) after creation timestamp integer for l{id}",
            framing.end_time_moment
        );
        let sec_end = after_tm_close;
        let (sec_close, after_sec_close) =
            read_stream_item(payload, sec_end, is_v2, false)?;
        ensure!(
            matches!(sec_close, StreamItem::Token(t) if t == framing.end_checksummed_section),
            "Expected {} (End checksummed section) after creation timestamp for l{id}",
            framing.end_checksummed_section
        );
        *pos = after_sec_close;
        (Some(ts_ns), sec_end)
    };

    let (digest_tag_item, after_digest_tag) = read_stream_item(
        payload, *pos, is_v2, false,
    )
    .with_context(|| {
        format!(
            "Missing {} (Section digest) after checksummed section for l{id}",
            framing.section_digest
        )
    })?;
    ensure!(
        matches!(digest_tag_item, StreamItem::Token(t) if t == framing.section_digest),
        "Expected {} (Section digest) after {} for l{id}",
        framing.section_digest,
        framing.end_checksummed_section
    );
    *pos = after_digest_tag;

    let (ck_item, after_ck) = read_stream_item(payload, *pos, is_v2, false)
        .with_context(|| {
            format!("Missing [checksum] payload after SectionDigest for l{id}")
        })?;
    *pos = after_ck;

    let expected_digest_bytes: &[u8] = match ck_item {
        StreamItem::Binary {
            meta_tokens,
            bin_payload,
            ..
        } => {
            ensure!(
                meta_tokens.as_slice() == [framing.sha256_format]
                    && bin_payload.len() == 32,
                "Expected 32-byte {} checksum for node l{id}, found meta={meta_tokens:?} len={}",
                framing.sha256_format,
                bin_payload.len()
            );
            bin_payload
        }
        StreamItem::Token(DcShorthand::Short(203)) => {
            // Also accept textual Dc 203 [sha256_format] [6 f199 ... 7]? <base64> 204 checksums
            let mut ck_tokens = vec![DcShorthand::Short(203)];
            let mut closed_204 = false;
            while *pos < payload.len() {
                let (it, np) = read_stream_item(payload, *pos, is_v2, false)?;
                *pos = np;
                let StreamItem::Token(t) = it else {
                    bail!(
                        "Unexpected binary chunk inside textual checksum for l{id}"
                    );
                };
                ck_tokens.push(t);
                if t == DcShorthand::Short(204) {
                    closed_204 = true;
                    break;
                }
            }
            ensure!(closed_204, "Unterminated textual checksum for l{id}");
            ensure!(
                ck_tokens.get(1) == Some(&framing.sha256_format),
                "Unsupported textual checksum format for l{id}"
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
                "Expected 32-byte textual SHA-256 digest for l{id}"
            );
            let section_slice = payload
                .get(section_body_start..section_body_end)
                .context("Invalid checksummed section byte span")?;
            let actual_digest: [u8; 32] = Sha256::digest(section_slice).into();
            ensure!(
                actual_digest.as_slice() == decoded_ck.as_slice(),
                "Checksum mismatch in .ctbnbdl section for node l{id}"
            );
            return Ok(LedgerNode {
                id,
                tokens,
                comment: String::new(),
                created_ns,
            });
        }
        StreamItem::Token(other) => {
            bail!(
                "Expected Dc 203 [checksum] after SectionDigest for l{id}, found {other}"
            );
        }
    };

    let section_slice = payload
        .get(section_body_start..section_body_end)
        .context("Invalid checksummed section byte span")?;
    let actual_digest: [u8; 32] = Sha256::digest(section_slice).into();
    ensure!(
        actual_digest.as_slice() == expected_digest_bytes,
        "Checksum mismatch in .ctbnbdl section for node l{id}"
    );

    Ok(LedgerNode {
        id,
        tokens,
        comment: String::new(),
        created_ns,
    })
}

pub(crate) fn find_next_record_resync_offset(
    payload: &[u8],
    from_pos: usize,
    is_v2: bool,
    framing: CtbnbdlFramingDcs,
    checksummed_only: bool,
) -> usize {
    if !is_v2 || from_pos >= payload.len() {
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

pub(crate) fn decode_ctbnbdl_bundle_inner(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
    resilient: bool,
) -> Result<(Option<u128>, Vec<LedgerNode>, Vec<String>)> {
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
    let is_v2 = if magic_part == CTBNBDL_MAGIC {
        ensure!(
            dcmm_part == DCMM_HEADER,
            "Invalid DcMixed2 header in v2 .ctbnbdl buffer"
        );
        true
    } else if magic_part == CTBNBDL_MAGIC_V1 {
        ensure!(
            dcmm_part == DCMM_HEADER_V1,
            "Invalid DcMixed1 header in v1 .ctbnbdl buffer"
        );
        false
    } else {
        bail!(
            "Invalid .ctbnbdl magic bytes: expected {CTBNBDL_MAGIC:?} or {CTBNBDL_MAGIC_V1:?}, found {magic_part:?}"
        );
    };

    // Reason for fallback: bytes.len() >= header_len was verified above.
    let payload = bytes.get(header_len..).unwrap_or_default();
    let mut pos = 0usize;
    let mut most_recent_node_id = None;
    let mut warnings = Vec::new();

    if pos < payload.len() {
        if let Ok((
            StreamItem::Token(DC_SYSTEM_BLOCK_MOST_RECENT_NODE_ID),
            after_641,
        )) = read_stream_item(payload, pos, is_v2, false)
        {
            let mut wm_pos = after_641;
            match read_atom_dc_from_bytes(payload, &mut wm_pos, is_v2, framing)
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
                        payload, after_641, is_v2, framing, false,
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
                        payload, after_641, is_v2, framing, false,
                    );
                }
            }
        }
    }

    let mut sec_marker = Vec::with_capacity(8);
    if is_v2 {
        let _ =
            push_dctf_token(&mut sec_marker, framing.begin_checksummed_section);
    }
    let mut saw_checksummed_section = false;
    let mut nodes = Vec::new();
    while pos < payload.len() {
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
        match parse_node_record_at(payload, &mut pos, is_v2, framing) {
            Ok(node) => nodes.push(node),
            Err(err) => {
                if !resilient {
                    return Err(err);
                }
                warnings.push(format!(
                    "Quarantined corrupted .ctbnbdl node section at byte offset {}: {err:#}",
                    header_len.saturating_add(rec_start)
                ));
                pos = find_next_record_resync_offset(
                    payload,
                    rec_start.saturating_add(1),
                    is_v2,
                    framing,
                    saw_checksummed_section,
                );
            }
        }
    }

    Ok((most_recent_node_id, nodes, warnings))
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle1` or `CtbNodeBundle2`) binary buffer into its optional
/// leading `Dc 641` system block most recent node ID and its list of `LedgerNode` entries,
/// strictly verifying every `Dc 543..544 545` section digest.
pub fn decode_ctbnbdl_bundle_with(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<(Option<u128>, Vec<LedgerNode>)> {
    let (most_recent_node_id, nodes, _) =
        decode_ctbnbdl_bundle_inner(bytes, framing, false)?;
    Ok((most_recent_node_id, nodes))
}

/// Resiliently decodes a `.ctbnbdl` (`CtbNodeBundle1` or `CtbNodeBundle2`) binary buffer,
/// quarantining any corrupted or checksum-mismatched node section while recovering all
/// remaining valid nodes and returning diagnostic warnings for every skipped section.
pub fn decode_ctbnbdl_bundle_resilient_with(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<(Option<u128>, Vec<LedgerNode>, Vec<String>)> {
    decode_ctbnbdl_bundle_inner(bytes, framing, true)
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle1` or `CtbNodeBundle2`) binary buffer back into a list of
/// `LedgerNode` entries (with empty comments, as `.ctbnbdl` stores only the semantic Dc stream).
pub fn decode_nodes_from_ctbnbdl_bytes_with(
    bytes: &[u8],
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<LedgerNode>> {
    let (_most_recent, nodes) = decode_ctbnbdl_bundle_with(bytes, framing)?;
    Ok(nodes)
}

/// Parses a `.ctbnodes` file on disk and compiles its node definitions into `.ctbnbdl` bytes.
pub fn compile_ctbnodes_file_to_ctbnbdl_bytes(
    path: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<u8>> {
    let nodes = load_ledger_nodes_from_file(path)?;
    encode_nodes_to_ctbnbdl_bytes_with(&nodes, framing)
}

/// Splits a slice of `LedgerNode` entries into one or more `.ctbnbdl` bundle buffers,
/// each paired with its starting node ID (`(first_node_id, bundle_bytes)`), stamping each
/// bundle with the provided `most_recent_node_id` (`Dc 641 l<most_recent_node_id>`).
pub fn encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
    nodes: &[LedgerNode],
    framing: CtbnbdlFramingDcs,
    max_nodes_per_bundle: usize,
    max_bytes_per_bundle: usize,
    most_recent_node_id: Option<u128>,
) -> Result<Vec<(u128, Vec<u8>)>> {
    ensure!(
        max_nodes_per_bundle > 0,
        "max_nodes_per_bundle must be greater than 0"
    );
    let header_bytes =
        encode_ctbnbdl_header_bytes(most_recent_node_id, framing)?;
    let header_len = header_bytes.len();
    ensure!(
        max_bytes_per_bundle > header_len,
        "max_bytes_per_bundle ({max_bytes_per_bundle}) must exceed the {header_len}-byte .ctbnbdl header"
    );
    if nodes.is_empty() {
        return Ok(Vec::new());
    }

    let max_nodes_u128 =
        u128::try_from(max_nodes_per_bundle).unwrap_or(1_000_000);
    let mut bundles: Vec<(u128, Vec<u8>)> = Vec::new();
    let mut current_first_id: Option<u128> = None;
    let mut current_bucket: u128 = 0;
    let mut current_bytes: Vec<u8> = Vec::new();

    for node in nodes {
        let node_bytes =
            encode_node_definition_dcmm2_bytes_with(node, framing)?;
        ensure!(
            header_len.saturating_add(node_bytes.len()) <= max_bytes_per_bundle,
            "Single encoded node l{} ({} bytes + {header_len}-byte header) exceeds max_bytes_per_bundle ({max_bytes_per_bundle})",
            node.id,
            node_bytes.len()
        );

        let bucket = node
            .id
            .saturating_sub(SYSTEM_REGION_START)
            .checked_div(max_nodes_u128)
            .unwrap_or(0);

        if let Some(first_id) = current_first_id {
            let crosses_bucket = bucket != current_bucket;
            let exceeds_bytes =
                current_bytes.len().saturating_add(node_bytes.len())
                    > max_bytes_per_bundle;
            if crosses_bucket || exceeds_bytes {
                bundles.push((first_id, std::mem::take(&mut current_bytes)));
                current_first_id = None;
            }
        }

        if current_first_id.is_none() {
            current_first_id = Some(node.id);
            current_bucket = bucket;
            current_bytes.extend_from_slice(&header_bytes);
        }
        current_bytes.extend_from_slice(&node_bytes);
    }

    if let Some(first_id) = current_first_id {
        bundles.push((first_id, current_bytes));
    }

    Ok(bundles)
}

/// Splits a slice of `LedgerNode` entries into one or more `.ctbnbdl` bundle buffers,
/// each paired with its starting node ID (`(first_node_id, bundle_bytes)`).
///
/// Bundles group up to `max_nodes_per_bundle` nodes or `max_bytes_per_bundle` bytes
/// (whichever is reached first). If a bundle must split early due to the byte limit,
/// the subsequent bundle is shortened so that bundle boundaries still align at
/// multiples of `max_nodes_per_bundle` relative to `SYSTEM_REGION_START`.
pub fn encode_nodes_to_ctbnbdl_bundles_with_limits(
    nodes: &[LedgerNode],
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
    fn test_ctbnbdl_roundtrips_standalone_and_encapsulated_dc203() -> Result<()>
    {
        let framing = test_framing();
        let node = LedgerNode {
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
        let n0 = LedgerNode {
            id: SYSTEM_REGION_START + 10,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(544),
                DcShorthand::Short(572),
            ],
            comment: "legacy node without timestamp".to_string(),
            created_ns: None,
        };
        let n1 = LedgerNode {
            id: SYSTEM_REGION_START + 11,
            tokens: vec![DcShorthand::Unicode(72), DcShorthand::Unicode(105)],
            comment: "timestamped node".to_string(),
            created_ns: Some(1_700_000_000_000_000_000),
        };
        let n2 = LedgerNode {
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
            let reparsed = LedgerNode::parse_line(&line, "test.ctbnodes", 1)?;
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
