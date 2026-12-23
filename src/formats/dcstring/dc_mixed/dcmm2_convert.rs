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

//! Lossless conversion between legacy `DcMixed2` (`f643`, frame tags `0`/`2`/`3`)
//! and canonical `DcMixed3` (continuation-byte frame tags `0x80`/`0x82`/`0x83`),
//! including headerless payload conversion and `Dc 545` section digest recomputation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

fn convert_dctf_mixed_payload(
    payload_bytes: &[u8],
    src_version: DcmmVersion,
    dst_version: DcmmVersion,
    base_offset: usize,
) -> Result<Vec<u8>> {
    ensure!(
        src_version != DcmmVersion::V1 && dst_version != DcmmVersion::V1,
        "convert_dctf_mixed_payload only supports DcMixed2/DcMixed3"
    );
    let src_is_v3 = src_version == DcmmVersion::V3;
    let dst_is_v3 = dst_version == DcmmVersion::V3;
    let (src_bin, src_meta, src_sha, src_leg1, src_leg4) = if src_is_v3 {
        (
            TYPE_BINARY,
            TYPE_BINARY_METADATA,
            TYPE_BINARY_SHA256,
            TYPE_LEGACY_TEXT,
            TYPE_LEGACY_SHA256,
        )
    } else {
        (
            LEGACY_TYPE_BINARY,
            LEGACY_TYPE_BINARY_METADATA,
            LEGACY_TYPE_BINARY_SHA256,
            LEGACY_TYPE_LEGACY_TEXT,
            LEGACY_TYPE_LEGACY_SHA256,
        )
    };
    let (dst_bin, dst_meta, dst_sha) = if dst_is_v3 {
        (TYPE_BINARY, TYPE_BINARY_METADATA, TYPE_BINARY_SHA256)
    } else {
        (
            LEGACY_TYPE_BINARY,
            LEGACY_TYPE_BINARY_METADATA,
            LEGACY_TYPE_BINARY_SHA256,
        )
    };

    let mut out = Vec::with_capacity(payload_bytes.len());
    let mut tracker = ChecksumSectionTracker::new();
    let mut tail = DcMixedTailState::Normal;
    let mut rel = 0usize;

    while rel < payload_bytes.len() {
        let abs_offset = base_offset.saturating_add(rel);
        let Some(slice) = payload_bytes.get(rel..) else {
            break;
        };
        let escaped = matches!(tail, DcMixedTailState::Escaped { .. });
        if !escaped
            && slice.starts_with(&DC_203_BYTES)
            && !is_non_encapsulating_dc203_at_version(
                slice,
                src_version,
                tracker.resolver.as_ref(),
            )
        {
            tail.advance_binary_frame(abs_offset)?;
            let closed_section = tracker.on_binary_chunk(abs_offset)?;
            let after_dc203 = rel.saturating_add(DC_203_BYTES.len());
            let Some(&type_byte) = payload_bytes.get(after_dc203) else {
                return Err(anyhow::Error::from(
                    DcMixedError::TruncatedEncapsulation {
                        offset: abs_offset,
                        expected: ENCAP_SIZE_START,
                        available: payload_bytes.len().saturating_sub(rel),
                    },
                ));
            };
            if type_byte == src_leg1 || type_byte == src_leg4 {
                return Err(anyhow::Error::from(
                    DcMixedError::UnsupportedLegacyType {
                        offset: base_offset.saturating_add(after_dc203),
                        type_byte,
                    },
                ));
            }

            let size_start = after_dc203.saturating_add(1);
            let size_end = size_start.saturating_add(16);
            let Some(size_bytes) = payload_bytes.get(size_start..size_end)
            else {
                return Err(anyhow::Error::from(
                    DcMixedError::TruncatedEncapsulation {
                        offset: abs_offset,
                        expected: ENCAP_SIZE_END,
                        available: payload_bytes.len().saturating_sub(rel),
                    },
                ));
            };
            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(size_usize) = usize::try_from(size_u128) else {
                return Err(anyhow::Error::from(DcMixedError::SizeOverflow {
                    offset: abs_offset,
                    size: size_u128,
                }));
            };

            let out_frame_start = out.len();
            let next_rel = if type_byte == src_bin {
                let Some(payload_end) = size_end.checked_add(size_usize) else {
                    return Err(anyhow::Error::from(
                        DcMixedError::SizeOverflow {
                            offset: abs_offset,
                            size: size_u128,
                        },
                    ));
                };
                let Some(payload) = payload_bytes.get(size_end..payload_end)
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::TruncatedEncapsulation {
                            offset: abs_offset,
                            expected: payload_end.saturating_sub(rel),
                            available: payload_bytes.len().saturating_sub(rel),
                        },
                    ));
                };
                out.extend_from_slice(&DC_203_BYTES);
                if let Some(section) = closed_section {
                    let digest = section.recompute_untyped_sha256_digest(
                        payload,
                        abs_offset,
                    )?;
                    out.push(dst_bin);
                    out.extend_from_slice(&32u128.to_be_bytes());
                    out.extend_from_slice(&digest);
                } else {
                    out.push(dst_bin);
                    out.extend_from_slice(size_bytes);
                    out.extend_from_slice(payload);
                }
                payload_end
            } else if type_byte == src_meta {
                let meta_len_end = size_end.saturating_add(16);
                let Some(meta_len_bytes) =
                    payload_bytes.get(size_end..meta_len_end)
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::InvalidMetadata {
                            offset: abs_offset,
                            message: "Truncated metadata length".to_owned(),
                        },
                    ));
                };
                let mut meta_len_buf = [0u8; 16];
                meta_len_buf.copy_from_slice(meta_len_bytes);
                let Ok(meta_len) =
                    usize::try_from(u128::from_be_bytes(meta_len_buf))
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::InvalidMetadata {
                            offset: abs_offset,
                            message: "Metadata length exceeds addressable memory"
                                .to_owned(),
                        },
                    ));
                };
                let Some(meta_end) = meta_len_end.checked_add(meta_len) else {
                    return Err(anyhow::Error::from(
                        DcMixedError::InvalidMetadata {
                            offset: abs_offset,
                            message: "Metadata length overflow".to_owned(),
                        },
                    ));
                };
                let Some(meta_raw) = payload_bytes.get(meta_len_end..meta_end)
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::InvalidMetadata {
                            offset: abs_offset,
                            message: "Truncated metadata".to_owned(),
                        },
                    ));
                };
                let meta_dcstr = DcStr::from_bytes(meta_raw).map_err(|e| {
                    anyhow::Error::from(DcMixedError::InvalidUtf8e128 {
                        offset: base_offset
                            .saturating_add(meta_len_end)
                            .saturating_add(e.valid_up_to()),
                        source: e,
                    })
                })?;
                let Some(payload_end) = meta_end.checked_add(size_usize) else {
                    return Err(anyhow::Error::from(
                        DcMixedError::SizeOverflow {
                            offset: abs_offset,
                            size: size_u128,
                        },
                    ));
                };
                let Some(payload) = payload_bytes.get(meta_end..payload_end)
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::TruncatedEncapsulation {
                            offset: abs_offset,
                            expected: payload_end.saturating_sub(rel),
                            available: payload_bytes.len().saturating_sub(rel),
                        },
                    ));
                };
                out.extend_from_slice(&DC_203_BYTES);
                out.push(dst_meta);
                if let Some(section) = closed_section {
                    let digest = section.recompute_typed_digest(
                        meta_dcstr,
                        payload,
                        abs_offset,
                        tracker.resolver.as_ref(),
                    )?;
                    let digest_len = u128::try_from(digest.len())?;
                    out.extend_from_slice(&digest_len.to_be_bytes());
                    out.extend_from_slice(meta_len_bytes);
                    out.extend_from_slice(meta_raw);
                    out.extend_from_slice(&digest);
                } else {
                    crate::encapsulation::validate_metadata_with_policy(
                        meta_dcstr,
                        payload,
                        &crate::DcProjectionPolicy::strict(),
                    )
                    .map_err(|error| {
                        anyhow::Error::from(DcMixedError::InvalidMetadata {
                            offset: abs_offset,
                            message: format!("{error:#}"),
                        })
                    })?;
                    out.extend_from_slice(size_bytes);
                    out.extend_from_slice(meta_len_bytes);
                    out.extend_from_slice(meta_raw);
                    out.extend_from_slice(payload);
                }
                payload_end
            } else if type_byte == src_sha {
                let sha_end = size_end.saturating_add(32);
                let Some(sha_slice) = payload_bytes.get(size_end..sha_end)
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::TruncatedEncapsulation {
                            offset: abs_offset,
                            expected: sha_end.saturating_sub(rel),
                            available: payload_bytes.len().saturating_sub(rel),
                        },
                    ));
                };
                let Some(payload_end) = sha_end.checked_add(size_usize) else {
                    return Err(anyhow::Error::from(
                        DcMixedError::SizeOverflow {
                            offset: abs_offset,
                            size: size_u128,
                        },
                    ));
                };
                let Some(payload) = payload_bytes.get(sha_end..payload_end)
                else {
                    return Err(anyhow::Error::from(
                        DcMixedError::TruncatedEncapsulation {
                            offset: abs_offset,
                            expected: payload_end.saturating_sub(rel),
                            available: payload_bytes.len().saturating_sub(rel),
                        },
                    ));
                };
                let mut expected_sha = [0u8; 32];
                expected_sha.copy_from_slice(sha_slice);
                let actual = Sha256::digest(payload);
                if actual.as_slice() != expected_sha.as_slice() {
                    let mut actual_arr = [0u8; 32];
                    actual_arr.copy_from_slice(actual.as_slice());
                    return Err(anyhow::Error::from(
                        DcMixedError::ChecksumMismatch {
                            offset: abs_offset,
                            expected: expected_sha,
                            actual: actual_arr,
                        },
                    ));
                }
                out.extend_from_slice(&DC_203_BYTES);
                if let Some(section) = closed_section {
                    let digest = section.recompute_untyped_sha256_digest(
                        payload,
                        abs_offset,
                    )?;
                    let new_sha: [u8; 32] = Sha256::digest(&digest).into();
                    out.push(dst_sha);
                    out.extend_from_slice(&32u128.to_be_bytes());
                    out.extend_from_slice(&new_sha);
                    out.extend_from_slice(&digest);
                } else {
                    out.push(dst_sha);
                    out.extend_from_slice(size_bytes);
                    out.extend_from_slice(sha_slice);
                    out.extend_from_slice(payload);
                }
                payload_end
            } else {
                return Err(anyhow::Error::from(
                    DcMixedError::InvalidEncapsulationType {
                        offset: base_offset.saturating_add(after_dc203),
                        type_byte,
                    },
                ));
            };

            if let (Some(src_frame), Some(dst_frame)) = (
                payload_bytes.get(rel..next_rel),
                out.get(out_frame_start..),
            ) {
                tracker.update_active_sections(src_frame, dst_frame);
            }
            rel = next_rel;
        } else {
            let &[first_byte, ..] = slice else {
                break;
            };
            let Some((val, char_len)) = decode_dctf_buf(slice) else {
                return Err(anyhow::Error::from(
                    DcMixedError::InvalidUtf8e128 {
                        offset: abs_offset,
                        source: DcUtfError {
                            valid_up_to: 0,
                            error_len: determine_dctf_error_len(slice),
                        },
                    },
                ));
            };
            let Some(char_bytes) = slice.get(..char_len) else {
                bail!("Invalid character slice at offset {abs_offset}");
            };
            let ch = DcChar(val);
            tail.advance_char_with_mode(
                abs_offset,
                ch,
                first_byte,
                tracker.resolver.as_ref(),
                !dst_is_v3,
            )?;
            tracker.on_char(ch, char_bytes, char_bytes, abs_offset)?;
            out.extend_from_slice(char_bytes);
            rel = rel.saturating_add(char_len);
        }
    }

    Ok(out)
}

/// Decodes headerless `DcMixed2` payload bytes into a canonical `DcMixed3` `DcMstring`.
pub fn dcmm2_payload_to_dcmstring(payload_bytes: &[u8]) -> Result<DcMstring> {
    let converted = convert_dctf_mixed_payload(
        payload_bytes,
        DcmmVersion::V2,
        DcmmVersion::V3,
        0,
    )?;
    DcMstring::from_payload_bytes(&converted).map_err(anyhow::Error::from)
}

/// Encodes a canonical `DcMstring` into headerless legacy `DcMixed2` payload bytes,
/// returning an error if any sequence cannot be unambiguously represented in `DcMixed2`.
pub fn dcmstring_to_dcmm2_payload(doc: &DcMstring) -> Result<Vec<u8>> {
    doc.validate_for_legacy_write()?;
    convert_dctf_mixed_payload(
        doc.payload_bytes(),
        DcmmVersion::V3,
        DcmmVersion::V2,
        DCMM_HEADER_LEN,
    )
}

/// Decodes legacy `DcMixed2` (`.dcmm` v2) bytes into a canonical `DcMixed3` `DcMstring`,
/// recomputing any `Dc 545` section digests.
pub fn dcmm2_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if bytes.len() < DCMM_HEADER_LEN {
        return Err(anyhow::Error::from(DcMixedError::TooShort {
            len: bytes.len(),
        }));
    }
    let Some(magic_slice) = bytes.get(..5) else {
        return Err(anyhow::Error::from(DcMixedError::TooShort {
            len: bytes.len(),
        }));
    };
    if magic_slice != DCMM_MAGIC {
        let mut found = [0u8; 5];
        found.copy_from_slice(magic_slice);
        return Err(anyhow::Error::from(DcMixedError::InvalidMagic { found }));
    }
    let Some(uuid_slice) = bytes.get(5..DCMM_HEADER_LEN) else {
        return Err(anyhow::Error::from(DcMixedError::TooShort {
            len: bytes.len(),
        }));
    };
    if uuid_slice != DCMM_UUID_V2 {
        let mut found = [0u8; 16];
        found.copy_from_slice(uuid_slice);
        return Err(anyhow::Error::from(DcMixedError::InvalidUuid { found }));
    }
    let Some(payload) = bytes.get(DCMM_HEADER_LEN..) else {
        return Err(anyhow::Error::from(DcMixedError::TooShort {
            len: bytes.len(),
        }));
    };
    let converted = convert_dctf_mixed_payload(
        payload,
        DcmmVersion::V2,
        DcmmVersion::V3,
        DCMM_HEADER_LEN,
    )?;
    let doc = DcMstring::from_payload_bytes(&converted)
        .context("Converted DcMixed2 payload failed DcMixed3 validation")?;
    Ok((doc, ctb_formats_utilities::FormatLog::default()))
}

/// Decodes legacy `DcMixed2` (`.dcmm` v2) bytes into a `DcMstring` with explicit
/// strict or permissive (`best_effort`) options.
pub fn dcmm2_to_dcmstring_with_options(
    bytes: &[u8],
    options: &DcmmStreamOptions,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if !options.best_effort {
        return dcmm2_to_dcmstring(bytes);
    }
    dcmm_to_dcmstring_with_options(bytes, options)
}

/// Encodes a canonical `DcMstring` into legacy `DcMixed2` (`.dcmm` v2) bytes,
/// erroring if any unescaped literal `Dc 203` or `Dc 255` framing cannot be
/// disambiguated in `DcMixed2`.
pub fn dcmstring_to_dcmm2(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let payload = dcmstring_to_dcmm2_payload(doc)?;
    let mut out =
        Vec::with_capacity(DCMM_HEADER_LEN.saturating_add(payload.len()));
    out.extend_from_slice(&DCMM_MAGIC);
    out.extend_from_slice(&DCMM_UUID_V2);
    out.extend_from_slice(&payload);
    Ok((out, ctb_formats_utilities::FormatLog::default()))
}
