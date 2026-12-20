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

//! Header, encapsulation region, and best-effort `DcMixed` slice validation and chunk iteration.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Trailing escape / literal `Dc 203` state of a `DcMixed` byte stream writer,
/// used to detect and reject character or frame sequences that legacy
/// `DcMixed1`/`DcMixed2` readers cannot disambiguate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum DcMixedTailState {
    #[default]
    Normal,
    Escaped {
        offset: usize,
    },
    PendingUnescapedDc203 {
        offset: usize,
    },
}

impl DcMixedTailState {
    pub(crate) fn advance_char(
        &mut self,
        char_offset: usize,
        ch: DcChar,
        first_byte: u8,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<(), DcMixedError> {
        self.advance_char_with_mode(char_offset, ch, first_byte, resolver, false)
    }

    pub(crate) fn advance_char_with_mode(
        &mut self,
        char_offset: usize,
        ch: DcChar,
        first_byte: u8,
        resolver: &dyn crate::SyntaxRuleResolver,
        reject_legacy_lead_bytes: bool,
    ) -> Result<(), DcMixedError> {
        match *self {
            Self::PendingUnescapedDc203 {
                offset: dc203_offset,
            } => {
                let bad_lead = reject_legacy_lead_bytes && first_byte < 0xF4;
                if bad_lead || is_textual_encapsulation_follower(ch, resolver) {
                    return Err(DcMixedError::AmbiguousEncapsulationFraming {
                        offset: dc203_offset,
                        message: format!(
                            "Unescaped literal Dc 203 followed by U+{:04X} (first byte 0x{first_byte:02X}) cannot be disambiguated from an encapsulation frame in DcMixed",
                            ch.0
                        ),
                    });
                }
            }
            Self::Escaped { .. } => {
                *self = Self::Normal;
                return Ok(());
            }
            Self::Normal => {}
        }

        if ch.fills_role_with(DcRole::Escape, resolver) {
            *self = Self::Escaped {
                offset: char_offset,
            };
        } else if ch == DC_START_ENCAPSULATION_BINARY
            || ch.fills_role_with(DcRole::StartEncapsulationBinary, resolver)
        {
            *self = Self::PendingUnescapedDc203 {
                offset: char_offset,
            };
        } else {
            *self = Self::Normal;
        }
        Ok(())
    }

    pub(crate) fn advance_utf8_str(
        &mut self,
        str_offset: usize,
        s: &str,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<(), DcMixedError> {
        let Some(first_char) = s.chars().next() else {
            return Ok(());
        };
        let first_byte = s.as_bytes().first().copied().unwrap_or(0);
        if matches!(*self, Self::PendingUnescapedDc203 { .. }) {
            self.advance_char(
                str_offset,
                DcChar::from(first_char),
                first_byte,
                resolver,
            )?;
        }
        *self = Self::Normal;
        Ok(())
    }

    pub(crate) fn advance_dc_str(
        &mut self,
        base_offset: usize,
        s: &DcStr,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<(), DcMixedError> {
        let raw = s.as_bytes();
        if raw.is_empty() {
            return Ok(());
        }
        if *self == Self::Normal && !raw.iter().any(|&b| b >= 0xF4) {
            return Ok(());
        }
        let mut rel = 0usize;
        while rel < raw.len() {
            let Some(rem) = raw.get(rel..) else {
                break;
            };
            let first_byte = rem.first().copied().unwrap_or(0);
            let Some((val, char_len)) = decode_dctf_buf(rem) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset: base_offset.saturating_add(rel),
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_dctf_error_len(rem),
                    },
                });
            };
            self.advance_char(
                base_offset.saturating_add(rel),
                DcChar(val),
                first_byte,
                resolver,
            )?;
            rel = rel.saturating_add(char_len);
        }
        Ok(())
    }

    pub(crate) fn advance_binary_frame(
        &mut self,
        frame_offset: usize,
    ) -> Result<(), DcMixedError> {
        match *self {
            Self::Escaped { offset: esc_offset } => {
                Err(DcMixedError::AmbiguousEncapsulationFraming {
                    offset: esc_offset,
                    message: format!(
                        "Binary encapsulation frame at offset {frame_offset} immediately follows unescaped Dc 255 escape character and would be misread as literal Dc 203"
                    ),
                })
            }
            Self::PendingUnescapedDc203 {
                offset: dc203_offset,
            } => Err(DcMixedError::AmbiguousEncapsulationFraming {
                offset: dc203_offset,
                message: format!(
                    "Unescaped literal Dc 203 followed immediately by binary encapsulation frame at offset {frame_offset} cannot be disambiguated in legacy DcMixed"
                ),
            }),
            Self::Normal => Ok(()),
        }
    }
}

/// Returns true if `ch` can immediately follow `Dc 203` (`StartEncapsulationBinary`)
/// in a textual base64 encapsulation (`203 [type]? (6..7)? [checksum]? 127..190* 195* 204`).
pub(crate) fn is_textual_encapsulation_follower(
    ch: DcChar,
    resolver: &dyn crate::SyntaxRuleResolver,
) -> bool {
    let val = ch.to_u128();
    ch.fills_role_with(DcRole::BeginTypeDef, resolver)
        || ch.fills_role_with(DcRole::TypeUnion, resolver)
        || ch.fills_role_with(DcRole::TypeIntersection, resolver)
        || ch.fills_role_with(DcRole::FormatParamApplication, resolver)
        || resolver.token_satisfies_type(val, "type", None)
        || ch.fills_role_with(DcRole::BeginNumber, resolver)
        || ch.fills_role_with(DcRole::StartEncapsulationBinary, resolver)
        || ch.fills_role_with(DcRole::Base64Digit, resolver)
        || ch.fills_role_with(DcRole::Base64Padding, resolver)
        || ch.fills_role_with(DcRole::EndEncapsulationBinary, resolver)
        || resolver.matches_named_type_starter("base64_transport_control", val)
}

/// Returns `true` if `byte` is in the `DcTF` continuation-byte range (`0x80..=0xBF`),
/// which is structurally disjoint from every valid `DcTF` character lead byte.
#[inline]
#[must_use]
pub const fn is_dctf_continuation_byte(byte: u8) -> bool {
    (byte & 0xC0) == 0x80
}

/// Returns true if `slice` starts with a raw `DcMixed3` binary encapsulation header
/// (`DC_203_BYTES` followed by a valid continuation-byte frame type tag `0x80`, `0x82`, or `0x83`).
pub(crate) fn is_binary_encapsulation_at(slice: &[u8]) -> bool {
    slice.starts_with(&DC_203_BYTES)
        && matches!(
            slice.get(ENCAP_TYPE_IDX).copied(),
            Some(TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256)
        )
}

/// Returns true if `slice` starts with `Dc 203` (`DC_203_BYTES` or `DC_203_BYTES_V1`)
/// acting as a standalone character token rather than a binary or textual encapsulation.
pub(crate) fn is_non_encapsulating_dc203_at(
    slice: &[u8],
    is_v1: bool,
    resolver: &dyn crate::SyntaxRuleResolver,
) -> bool {
    is_non_encapsulating_dc203_at_version(
        slice,
        if is_v1 {
            DcmmVersion::V1
        } else {
            DcmmVersion::V3
        },
        resolver,
    )
}

/// Returns true if `slice` starts with `Dc 203` acting as a standalone character token
/// under the given `DcmmVersion` framing rules.
pub(crate) fn is_non_encapsulating_dc203_at_version(
    slice: &[u8],
    version: DcmmVersion,
    resolver: &dyn crate::SyntaxRuleResolver,
) -> bool {
    let dc203_bytes: &[u8] = if version == DcmmVersion::V1 {
        &DC_203_BYTES_V1
    } else {
        &DC_203_BYTES
    };
    let Some(after) = slice.strip_prefix(dc203_bytes) else {
        return false;
    };
    let Some(&first_byte) = after.first() else {
        return true;
    };
    match version {
        DcmmVersion::V3 => {
            if is_dctf_continuation_byte(first_byte) {
                return false;
            }
        }
        DcmmVersion::V1 | DcmmVersion::V2 => {
            if first_byte < 0xF4 {
                return false;
            }
        }
    }
    let decoded = if version == DcmmVersion::V1 {
        decode_utf_8e_128_buf(after)
    } else {
        decode_dctf_buf(after)
    };
    let Some((next_val, _)) = decoded else {
        return false;
    };
    !is_textual_encapsulation_follower(DcChar(next_val), resolver)
}

/// An iterator yielding `DcMixed` chunks from payload bytes.
#[derive(Clone, Debug)]
pub struct DcMixedChunks<'a> {
    pub(crate) slice: &'a [u8],
}

impl<'a> Iterator for DcMixedChunks<'a> {
    type Item = DcMixed<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.slice.is_empty() {
            return None;
        }

        // Check if current position starts with a raw Dc 203 binary encapsulation
        if is_binary_encapsulation_at(self.slice) {
            let type_byte = *self.slice.get(ENCAP_TYPE_IDX)?;
            let size_bytes =
                self.slice.get(ENCAP_SIZE_START..ENCAP_SIZE_END)?;
            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_usize =
                usize::try_from(u128::from_be_bytes(size_buf)).ok()?;
            let metadata = if type_byte == TYPE_BINARY_METADATA {
                Some(metadata_region(self.slice, ENCAP_SIZE_END).ok()?)
            } else {
                None
            };

            let (payload_start, sha256) = match type_byte {
                TYPE_BINARY => (ENCAP_SIZE_END, None),
                TYPE_BINARY_METADATA => {
                    let (payload_start, _) = metadata?;
                    (payload_start, None)
                }
                TYPE_BINARY_SHA256 => {
                    let sha_slice =
                        self.slice.get(ENCAP_SIZE_END..ENCAP_SHA256_END)?;
                    let mut sha = [0u8; 32];
                    sha.copy_from_slice(sha_slice);
                    (ENCAP_SHA256_END, Some(sha))
                }
                _ => return None,
            };

            let payload_end = payload_start.checked_add(size_usize)?;
            let payload = self.slice.get(payload_start..payload_end)?;
            self.slice = self.slice.get(payload_end..)?;

            return match type_byte {
                TYPE_BINARY | TYPE_BINARY_SHA256 => Some(DcMixed::Binary {
                    data: payload,
                    sha256,
                }),
                TYPE_BINARY_METADATA => {
                    let (_, metadata) = metadata?;
                    Some(DcMixed::BinaryWithMetadata {
                        data: payload,
                        metadata,
                    })
                }
                _ => None,
            };
        }

        // Scan ahead for the next binary encapsulation chunk or end of slice
        let mut end = 0usize;
        let mut escaped = false;
        while end < self.slice.len() {
            if let Some(sub) = self.slice.get(end..) {
                if !escaped && is_binary_encapsulation_at(sub) {
                    break;
                }
                if let Some((val, char_len)) = decode_dctf_buf(sub) {
                    escaped =
                        !escaped && DcChar(val).fills_role(DcRole::Escape);
                    end = end.saturating_add(char_len);
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        if end == 0 {
            return None;
        }

        let text_slice = self.slice.get(..end)?;
        self.slice = self.slice.get(end..)?;
        #[expect(
            unsafe_code,
            reason = "Text slice consists of validated DcTF character sequences"
        )]
        // Safety: text_slice was validated as valid DcTF.
        let dc_str = unsafe { DcStr::from_bytes_unchecked(text_slice) };
        Some(DcMixed::Text(dc_str))
    }
}

impl std::iter::FusedIterator for DcMixedChunks<'_> {}

fn validate_header(bytes: &[u8]) -> Result<(), DcMixedError> {
    if bytes.len() < DCMM_HEADER_LEN {
        return Err(DcMixedError::TooShort { len: bytes.len() });
    }

    let Some(magic_slice) = bytes.get(..5) else {
        return Err(DcMixedError::TooShort { len: bytes.len() });
    };
    if magic_slice != DCMM_MAGIC {
        let mut found = [0u8; 5];
        found.copy_from_slice(magic_slice);
        return Err(DcMixedError::InvalidMagic { found });
    }

    let Some(uuid_slice) = bytes.get(5..21) else {
        return Err(DcMixedError::TooShort { len: bytes.len() });
    };
    if uuid_slice != DCMM_UUID {
        let mut found = [0u8; 16];
        found.copy_from_slice(uuid_slice);
        return Err(DcMixedError::InvalidUuid { found });
    }

    Ok(())
}

fn validate_encapsulation_region(
    bytes: &[u8],
    enc_start: usize,
    policy: &crate::DcProjectionPolicy,
) -> Result<usize, DcMixedError> {
    let after_dc203 = enc_start.saturating_add(ENCAP_TYPE_IDX);
    let Some(&type_byte) = bytes.get(after_dc203) else {
        return Err(DcMixedError::TruncatedEncapsulation {
            offset: enc_start,
            expected: ENCAP_SIZE_START,
            available: bytes.len().saturating_sub(enc_start),
        });
    };
    if matches!(type_byte, TYPE_LEGACY_TEXT | TYPE_LEGACY_SHA256) {
        return Err(DcMixedError::UnsupportedLegacyType {
            offset: after_dc203,
            type_byte,
        });
    }
    if !matches!(
        type_byte,
        TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256
    ) {
        return Err(DcMixedError::InvalidEncapsulationType {
            offset: after_dc203,
            type_byte,
        });
    }

    let size_start = after_dc203.saturating_add(1);
    let size_end = size_start.saturating_add(16);
    let Some(size_bytes) = bytes.get(size_start..size_end) else {
        return Err(DcMixedError::TruncatedEncapsulation {
            offset: enc_start,
            expected: ENCAP_SIZE_END,
            available: bytes.len().saturating_sub(enc_start),
        });
    };

    let mut size_buf = [0u8; 16];
    size_buf.copy_from_slice(size_bytes);
    let size_u128 = u128::from_be_bytes(size_buf);
    let Ok(size_usize) = usize::try_from(size_u128) else {
        return Err(DcMixedError::SizeOverflow {
            offset: enc_start,
            size: size_u128,
        });
    };

    let (payload_start, expected_sha) =
        match type_byte {
            TYPE_BINARY => (size_end, None),
            TYPE_BINARY_METADATA => {
                let (payload_start, _) = metadata_region(bytes, size_end)
                    .map_err(|error| DcMixedError::InvalidMetadata {
                        offset: enc_start,
                        message: error.to_string(),
                    })?;
                (payload_start, None)
            }
            TYPE_BINARY_SHA256 => {
                let sha_end = size_end.saturating_add(32);
                let Some(sha_slice) = bytes.get(size_end..sha_end) else {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: sha_end.saturating_sub(enc_start),
                        available: bytes.len().saturating_sub(enc_start),
                    });
                };
                let mut sha = [0u8; 32];
                sha.copy_from_slice(sha_slice);
                (sha_end, Some(sha))
            }
            _ => {
                return Err(DcMixedError::InvalidEncapsulationType {
                    offset: after_dc203,
                    type_byte,
                });
            }
        };

    let payload_end = payload_start.checked_add(size_usize).ok_or(
        DcMixedError::SizeOverflow {
            offset: enc_start,
            size: size_u128,
        },
    )?;

    let Some(payload) = bytes.get(payload_start..payload_end) else {
        return Err(DcMixedError::TruncatedEncapsulation {
            offset: enc_start,
            expected: payload_end.saturating_sub(enc_start),
            available: bytes.len().saturating_sub(enc_start),
        });
    };

    if type_byte == TYPE_BINARY_METADATA {
        let (_, metadata) = metadata_region(bytes, size_end)?;
        crate::encapsulation::validate_metadata_with_policy(
            metadata, payload, policy,
        )
        .map_err(|error| DcMixedError::InvalidMetadata {
            offset: enc_start,
            message: format!("{error:#}"),
        })?;
    }

    if let Some(expected_checksum) = expected_sha {
        let actual = Sha256::digest(payload);
        if actual.as_slice() != expected_checksum.as_slice() {
            let mut actual_arr = [0u8; 32];
            actual_arr.copy_from_slice(actual.as_slice());
            return Err(DcMixedError::ChecksumMismatch {
                offset: enc_start,
                expected: expected_checksum,
                actual: actual_arr,
            });
        }
    }

    Ok(payload_end)
}

fn metadata_region(
    bytes: &[u8],
    start: usize,
) -> Result<(usize, &DcStr), DcMixedError> {
    let invalid = |message: &str| DcMixedError::InvalidMetadata {
        offset: start,
        message: message.to_owned(),
    };
    let length_end = start
        .checked_add(16)
        .ok_or_else(|| invalid("Metadata length overflow"))?;
    let length = bytes
        .get(start..length_end)
        .ok_or_else(|| invalid("Truncated metadata length"))?;
    let mut encoded = [0u8; 16];
    encoded.copy_from_slice(length);
    let length = usize::try_from(u128::from_be_bytes(encoded))
        .map_err(|_| invalid("Metadata exceeds addressable memory"))?;
    let end = length_end
        .checked_add(length)
        .ok_or_else(|| invalid("Metadata length overflow"))?;
    let metadata = bytes
        .get(length_end..end)
        .ok_or_else(|| invalid("Truncated metadata"))?;
    let metadata = DcStr::from_bytes(metadata).map_err(|source| {
        DcMixedError::InvalidUtf8e128 {
            offset: length_end.saturating_add(source.valid_up_to()),
            source,
        }
    })?;
    Ok((end, metadata))
}

/// Validates that `bytes` contains valid `DcMixed3` format data.
///
/// # Errors
/// Returns `DcMixedError` describing the first encountered validation error.
pub fn validate_dcmst(bytes: &[u8]) -> Result<(), DcMixedError> {
    let _ = validate_dcmst_with_policy(
        bytes,
        &crate::DcProjectionPolicy::strict(),
    )?;
    Ok(())
}

/// Validates that a `DcMixed3` document contains no unescaped literal `Dc 203`
/// or `Dc 255` sequences that legacy `DcMixed1`/`DcMixed2` writers cannot
/// disambiguate.
pub(super) fn validate_dcmst_for_legacy_write(
    bytes: &[u8],
) -> Result<(), DcMixedError> {
    let _ = validate_dcmst_with_policy_and_mode(
        bytes,
        &crate::DcProjectionPolicy::strict(),
        true,
    )?;
    Ok(())
}

pub(super) fn validate_dcmst_with_policy(
    bytes: &[u8],
    policy: &crate::DcProjectionPolicy,
) -> Result<DcMixedTailState, DcMixedError> {
    validate_dcmst_with_policy_and_mode(bytes, policy, false)
}

fn validate_dcmst_with_policy_and_mode(
    bytes: &[u8],
    policy: &crate::DcProjectionPolicy,
    reject_legacy_lead_bytes: bool,
) -> Result<DcMixedTailState, DcMixedError> {
    validate_header(bytes)?;
    let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();

    let mut offset = DCMM_HEADER_LEN;
    let mut tail_state = DcMixedTailState::Normal;
    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };
        let escaped = matches!(tail_state, DcMixedTailState::Escaped { .. });
        if !escaped
            && slice.starts_with(&DC_203_BYTES)
            && !is_non_encapsulating_dc203_at_version(
                slice,
                DcmmVersion::V3,
                resolver.as_ref(),
            )
        {
            tail_state.advance_binary_frame(offset)?;
            offset = validate_encapsulation_region(bytes, offset, policy)?;
        } else {
            let first_byte = slice.first().copied().unwrap_or(0);
            let Some((val, char_len)) = decode_dctf_buf(slice) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset,
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_dctf_error_len(slice),
                    },
                });
            };
            tail_state.advance_char_with_mode(
                offset,
                DcChar(val),
                first_byte,
                resolver.as_ref(),
                reject_legacy_lead_bytes,
            )?;
            offset = offset.saturating_add(char_len);
        }
    }

    Ok(tail_state)
}

/// Slice alias for consistency.
pub type DcMstSlice = DcMstr;

/// Decodes in-memory `.dcmm` bytes (`DcMixed3`, legacy `DcMixed2`, or legacy `DcMixed1`) into a `DcMstring`.
#[must_use]
pub fn dcmm_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    dcmm_to_dcmstring_with_options(bytes, &DcmmStreamOptions::default())
}

/// Decodes in-memory `.dcmm` bytes (`DcMixed3`, legacy `DcMixed2`, or legacy `DcMixed1`) into a `DcMstring`
/// with explicit strict or permissive (`best_effort`) options.
pub fn dcmm_to_dcmstring_with_options(
    bytes: &[u8],
    options: &DcmmStreamOptions,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if !options.best_effort {
        if bytes.len() >= DCMM_HEADER_LEN
            && bytes.get(..5) == Some(DCMM_MAGIC.as_slice())
        {
            if bytes.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
                return dcmm1_to_dcmstring(bytes);
            }
            if bytes.get(5..21) == Some(DCMM_UUID_V2.as_slice()) {
                return dcmm2_to_dcmstring(bytes);
            }
        }
        return dcmm3_to_dcmstring(bytes);
    }
    decode_dcmm_slice_best_effort(bytes, false)
}

/// Decodes in-memory `DcMixed3` (`.dcmm`) bytes into a `DcMstring`.
pub fn dcmm3_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let doc = DcMstring::from_slice(bytes).context(
        "Input bytes do not conform to valid DcMixed3 (.dcmm) format",
    )?;
    Ok((doc, ctb_formats_utilities::FormatLog::default()))
}

/// Decodes in-memory `DcMixed3` (`.dcmm`) bytes into a `DcMstring` with explicit
/// strict or permissive (`best_effort`) options.
pub fn dcmm3_to_dcmstring_with_options(
    bytes: &[u8],
    options: &DcmmStreamOptions,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if !options.best_effort {
        return dcmm3_to_dcmstring(bytes);
    }
    decode_dcmm_slice_best_effort(bytes, false)
}

/// Decodes legacy `DcMixed1` (`.dcmm` v1, using `DcUtf`) bytes into a `DcMstring`
/// with explicit strict or permissive (`best_effort`) options.
pub fn dcmm1_to_dcmstring_with_options(
    bytes: &[u8],
    options: &DcmmStreamOptions,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if !options.best_effort {
        return dcmm1_to_dcmstring(bytes);
    }
    decode_dcmm_slice_best_effort(bytes, true)
}

fn decode_dcmm_slice_best_effort(
    bytes: &[u8],
    default_v1: bool,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut mst =
        DcMstring::with_capacity(bytes.len().saturating_add(DCMM_HEADER_LEN));
    let mut version = if default_v1 {
        DcmmVersion::V1
    } else {
        DcmmVersion::V3
    };
    let mut offset = 0usize;
    let mut had_valid_initial_header = false;

    if bytes.len() >= DCMM_HEADER_LEN
        && bytes.get(..5) == Some(DCMM_MAGIC.as_slice())
    {
        if bytes.get(5..21) == Some(DCMM_UUID_V3.as_slice()) {
            if default_v1 {
                log.warn("Expected DcMixed1 UUID at offset 5, found DcMixed3 UUID; decoding as DcMixed3");
            }
            version = DcmmVersion::V3;
            had_valid_initial_header = true;
        } else if bytes.get(5..21) == Some(DCMM_UUID_V2.as_slice()) {
            if default_v1 {
                log.warn("Expected DcMixed1 UUID at offset 5, found DcMixed2 UUID; decoding as DcMixed2");
            }
            version = DcmmVersion::V2;
            had_valid_initial_header = true;
        } else if bytes.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
            version = DcmmVersion::V1;
            had_valid_initial_header = true;
        } else {
            log.warn("Corrupted DcMixed header UUID at offset 5; synthesizing valid header");
        }
        offset = DCMM_HEADER_LEN;
    } else {
        log.warn("Missing or invalid DcMixed magic header at offset 0; reading in permissive mode");
    }

    let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
    let mut escaped = false;

    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };

        if !had_valid_initial_header
            && slice.len() >= DCMM_HEADER_LEN
            && slice.get(..5) == Some(DCMM_MAGIC.as_slice())
        {
            if slice.get(5..21) == Some(DCMM_UUID_V3.as_slice()) {
                log.warn(&format!(
                    "Found embedded DcMixed3 header at offset {offset}; aligning stream"
                ));
                version = DcmmVersion::V3;
                escaped = false;
                offset = offset.saturating_add(DCMM_HEADER_LEN);
                continue;
            } else if slice.get(5..21) == Some(DCMM_UUID_V2.as_slice()) {
                log.warn(&format!(
                    "Found embedded DcMixed2 header at offset {offset}; aligning stream"
                ));
                version = DcmmVersion::V2;
                escaped = false;
                offset = offset.saturating_add(DCMM_HEADER_LEN);
                continue;
            } else if slice.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
                log.warn(&format!(
                    "Found embedded DcMixed1 header at offset {offset}; aligning stream"
                ));
                version = DcmmVersion::V1;
                escaped = false;
                offset = offset.saturating_add(DCMM_HEADER_LEN);
                continue;
            }
        }

        let is_v1 = version == DcmmVersion::V1;
        let dc203_bytes: &[u8] = if is_v1 {
            &DC_203_BYTES_V1
        } else {
            &DC_203_BYTES
        };

        if !escaped
            && slice.starts_with(dc203_bytes)
            && !is_non_encapsulating_dc203_at_version(
                slice,
                version,
                resolver.as_ref(),
            )
        {
            let dc203_len = dc203_bytes.len();
            let after_dc203 = offset.saturating_add(dc203_len);
            let size_start = after_dc203.saturating_add(1);
            let size_end = size_start.saturating_add(16);

            let Some(&type_byte) = bytes.get(after_dc203) else {
                log.warn(&format!(
                    "Truncated binary encapsulation header at offset {offset}; substituting replacement character"
                ));
                mst.push_char(DcChar::from('\u{FFFD}'));
                offset = after_dc203.min(bytes.len());
                continue;
            };

            let effective_type = match version {
                DcmmVersion::V3 => {
                    if matches!(type_byte, TYPE_LEGACY_TEXT | TYPE_LEGACY_SHA256)
                    {
                        log.warn(&format!(
                            "Unsupported legacy encapsulation type 0x{type_byte:02X} at offset {after_dc203}; treating as binary"
                        ));
                        if type_byte == TYPE_LEGACY_SHA256 {
                            TYPE_BINARY_SHA256
                        } else {
                            TYPE_BINARY
                        }
                    } else if matches!(
                        type_byte,
                        TYPE_BINARY
                            | TYPE_BINARY_METADATA
                            | TYPE_BINARY_SHA256
                    ) {
                        type_byte
                    } else {
                        log.warn(&format!(
                            "Invalid encapsulation type byte 0x{type_byte:02X} at offset {after_dc203}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    }
                }
                DcmmVersion::V1 | DcmmVersion::V2 => {
                    if matches!(
                        type_byte,
                        LEGACY_TYPE_LEGACY_TEXT | LEGACY_TYPE_LEGACY_SHA256
                    ) {
                        log.warn(&format!(
                            "Unsupported legacy encapsulation type {type_byte} at offset {after_dc203}; treating as binary"
                        ));
                        if type_byte == LEGACY_TYPE_LEGACY_SHA256 {
                            TYPE_BINARY_SHA256
                        } else {
                            TYPE_BINARY
                        }
                    } else if type_byte == LEGACY_TYPE_BINARY {
                        TYPE_BINARY
                    } else if type_byte == LEGACY_TYPE_BINARY_METADATA {
                        TYPE_BINARY_METADATA
                    } else if type_byte == LEGACY_TYPE_BINARY_SHA256 {
                        TYPE_BINARY_SHA256
                    } else {
                        log.warn(&format!(
                            "Invalid encapsulation type byte {type_byte} at offset {after_dc203}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    }
                }
            };

            let Some(size_bytes) = bytes.get(size_start..size_end) else {
                log.warn(&format!(
                    "Truncated binary encapsulation header at offset {offset}; substituting replacement character"
                ));
                mst.push_char(DcChar::from('\u{FFFD}'));
                offset = after_dc203.min(bytes.len());
                continue;
            };

            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(size_usize) = usize::try_from(size_u128) else {
                log.warn(&format!(
                    "Binary encapsulation size {size_u128} overflows memory at offset {offset}; substituting replacement character"
                ));
                mst.push_char(DcChar::from('\u{FFFD}'));
                offset = after_dc203;
                continue;
            };

            match effective_type {
                TYPE_BINARY => {
                    let available = bytes.len().saturating_sub(size_end);
                    let actual_size = if size_usize > available {
                        log.warn(&format!(
                            "Truncated binary encapsulation at offset {offset}: expected {size_usize} bytes, found {available}"
                        ));
                        available
                    } else {
                        size_usize
                    };
                    let payload_end = size_end.saturating_add(actual_size);
                    if let Some(payload) = bytes.get(size_end..payload_end) {
                        let _ = mst.push_chunk(&DcMixed::Binary {
                            data: payload,
                            sha256: None,
                        });
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_SHA256 => {
                    let sha_end = size_end.saturating_add(32);
                    let Some(sha_slice) = bytes.get(size_end..sha_end) else {
                        log.warn(&format!(
                            "Truncated SHA-256 encapsulation header at offset {offset}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    };
                    let mut expected_sha = [0u8; 32];
                    expected_sha.copy_from_slice(sha_slice);
                    let available = bytes.len().saturating_sub(sha_end);
                    let actual_size = if size_usize > available {
                        log.warn(&format!(
                            "Truncated SHA-256 encapsulation payload at offset {offset}: expected {size_usize} bytes, found {available}"
                        ));
                        available
                    } else {
                        size_usize
                    };
                    let payload_end = sha_end.saturating_add(actual_size);
                    if let Some(payload) = bytes.get(sha_end..payload_end) {
                        let actual = Sha256::digest(payload);
                        if actual.as_slice() == expected_sha.as_slice() {
                            let _ = mst.push_chunk(&DcMixed::Binary {
                                data: payload,
                                sha256: Some(expected_sha),
                            });
                        } else {
                            log.warn(&format!(
                                "SHA-256 checksum mismatch at offset {offset}; preserving payload"
                            ));
                            let _ = mst.push_chunk(&DcMixed::Binary {
                                data: payload,
                                sha256: None,
                            });
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_METADATA => {
                    let meta_len_end = size_end.saturating_add(16);
                    let Some(meta_len_bytes) =
                        bytes.get(size_end..meta_len_end)
                    else {
                        log.warn(&format!(
                            "Truncated encapsulation metadata length at offset {offset}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    };
                    let mut meta_len_buf = [0u8; 16];
                    meta_len_buf.copy_from_slice(meta_len_bytes);
                    let Ok(meta_len) =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                    else {
                        log.warn(&format!(
                            "Encapsulation metadata length overflows memory at offset {offset}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    };
                    let Some(meta_end) = meta_len_end.checked_add(meta_len)
                    else {
                        log.warn(&format!(
                            "Encapsulation metadata length overflows offset at {offset}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    };
                    let Some(meta_raw) = bytes.get(meta_len_end..meta_end)
                    else {
                        log.warn(&format!(
                            "Truncated encapsulation metadata at offset {offset}; substituting replacement character"
                        ));
                        mst.push_char(DcChar::from('\u{FFFD}'));
                        offset = after_dc203;
                        continue;
                    };
                    let available = bytes.len().saturating_sub(meta_end);
                    let actual_size = if size_usize > available {
                        log.warn(&format!(
                            "Truncated encapsulation payload at offset {offset}: expected {size_usize} bytes, found {available}"
                        ));
                        available
                    } else {
                        size_usize
                    };
                    let payload_end = meta_end.saturating_add(actual_size);
                    if let Some(payload) = bytes.get(meta_end..payload_end) {
                        let meta_res = if is_v1 {
                            DcString::from_dcutf(meta_raw.to_vec())
                                .map_err(anyhow::Error::from)
                        } else {
                            DcString::from_dctf(meta_raw.to_vec())
                                .map_err(anyhow::Error::from)
                        };
                        match meta_res {
                            Ok(meta_dcstring) => {
                                if let Err(err) = mst.push_binary_with_metadata(
                                    payload,
                                    &meta_dcstring,
                                ) {
                                    log.warn(&format!(
                                        "Invalid encapsulation metadata or checksum at offset {offset} ({err:#}); preserving raw payload"
                                    ));
                                    let _ = mst.push_chunk(&DcMixed::Binary {
                                        data: payload,
                                        sha256: None,
                                    });
                                }
                            }
                            Err(err) => {
                                log.warn(&format!(
                                    "Corrupted encapsulation metadata encoding at offset {offset} ({err:#}); preserving raw payload"
                                ));
                                let _ = mst.push_chunk(&DcMixed::Binary {
                                    data: payload,
                                    sha256: None,
                                });
                            }
                        }
                    }
                    offset = payload_end;
                }
                _ => {
                    log.warn(&format!(
                        "Invalid encapsulation type byte {type_byte} at offset {after_dc203}; substituting replacement character"
                    ));
                    mst.push_char(DcChar::from('\u{FFFD}'));
                    offset = after_dc203;
                }
            }
        } else {
            let is_v1 = version == DcmmVersion::V1;
            let decoded = if is_v1 {
                decode_utf_8e_128_buf(slice)
            } else {
                decode_dctf_buf(slice)
            };
            if let Some((val, char_len)) = decoded {
                let ch = DcChar(val);
                escaped = !escaped
                    && ch.fills_role_with(DcRole::Escape, resolver.as_ref());
                mst.push_char(ch);
                offset = offset.saturating_add(char_len);
            } else {
                escaped = false;
                let err_len_opt = if is_v1 {
                    determine_utf_8e_128_error_len(slice)
                } else {
                    determine_dctf_error_len(slice)
                };
                // Reason for fallback: when error_len is None (incomplete sequence at end of slice), consume the remaining bytes of the incomplete sequence.
                let step =
                    err_len_opt.unwrap_or(slice.len()).max(1).min(slice.len());
                log.warn(&format!(
                    "Invalid {} byte sequence at offset {offset} ({step} bytes); substituting U+FFFD",
                    if is_v1 { "DcUtf" } else { "DcTF" }
                ));
                mst.push_char(DcChar::from('\u{FFFD}'));
                offset = offset.saturating_add(step);
            }
        }
    }

    Ok((mst, log))
}

/// Encodes a `DcMstring` into canonical `DcMixed3` (`.dcmm`) bytes.
pub fn dcmstring_to_dcmm(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    dcmstring_to_dcmm3(doc)
}

/// Encodes a `DcMstring` into `DcMixed3` (`.dcmm`) bytes.
pub fn dcmstring_to_dcmm3(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    validate_dcmst(doc.as_bytes())?;
    Ok((
        doc.as_bytes().to_vec(),
        ctb_formats_utilities::FormatLog::default(),
    ))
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
    use ctb_formats_dcdata::dc_char::DcCharExt;


    #[crate::ctb_test]
    fn test_header_validation_failures() {
        // Too short
        let err = validate_dcmst(b"short").unwrap_err();
        assert_eq!(err, DcMixedError::TooShort { len: 5 });

        // Bad magic
        let mut bad_magic = [0u8; 21];
        bad_magic[..5].copy_from_slice(b"BADMM");
        bad_magic[5..].copy_from_slice(&DCMM_UUID);
        let err = validate_dcmst(&bad_magic).unwrap_err();
        assert_eq!(err, DcMixedError::InvalidMagic { found: *b"BADMM" });

        // Bad UUID
        let mut bad_uuid = [0u8; 21];
        bad_uuid[..5].copy_from_slice(&DCMM_MAGIC);
        let err = validate_dcmst(&bad_uuid).unwrap_err();
        assert!(matches!(err, DcMixedError::InvalidUuid { .. }));
    }


    #[crate::ctb_test]
    fn test_checksum_mismatch_detection() {
        let mut mst = DcMstring::new();
        let payload = b"Sensitive data";
        mst.push_binary_with_sha256(payload).unwrap();

        let mut corrupted = mst.into_bytes();
        // Mutate a byte in the payload
        let last_idx = corrupted.len() - 1;
        corrupted[last_idx] ^= 0xFF;

        let err = validate_dcmst(&corrupted).unwrap_err();
        assert!(matches!(err, DcMixedError::InvalidMetadata { .. }));
    }

    #[crate::ctb_test]
    fn test_rejects_retired_dcutf_types() -> Result<()> {
        for type_byte in [1, 4] {
            let payload = b"legacy";
            let mut bytes = DcMstring::new().into_bytes();
            bytes.extend_from_slice(&DC_203_BYTES);
            bytes.push(type_byte);
            let type_offset = bytes.len().saturating_sub(1);
            let truncated = bytes.clone();
            bytes.extend_from_slice(
                &u128::try_from(payload.len())?.to_be_bytes(),
            );
            if type_byte == 4 {
                bytes.extend_from_slice(&ctb_formats_checksum::sha256(payload));
            }
            bytes.extend_from_slice(payload);
            let expected = DcMixedError::UnsupportedLegacyType {
                offset: type_offset,
                type_byte,
            };
            assert_eq!(validate_dcmst(&truncated), Err(expected.clone()));
            assert_eq!(validate_dcmst(&bytes), Err(expected.clone()));
            assert_eq!(DcMstr::from_bytes(&bytes), Err(expected.clone()));
            assert_eq!(DcMstring::from_slice(&bytes), Err(expected.clone()));
            assert_eq!(DcMstring::from_bytes(bytes), Err(expected.clone()));
            assert!(expected.to_string().contains("use type 2"));
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_textual_encapsulation_is_invalid_mixed_mode() -> Result<()> {
        let mut text = DcString::new();
        for dc in [203, 127, 204] {
            text.push(DcChar::from_short(dc));
        }
        let mut bytes = DcMstring::new().into_bytes();
        bytes.extend_from_slice(text.as_bytes());
        assert!(validate_dcmst(&bytes).is_err());
        Ok(())
    }


    #[crate::ctb_test]
    fn test_invalid_encapsulation_type_reported_before_size_overflow()
    -> Result<()> {
        // When an invalid encapsulation type byte (e.g. 99) is followed by 16 bytes
        // whose u128 value exceeds usize::MAX, validation must report
        // InvalidEncapsulationType rather than a bogus SizeOverflow.
        let mut bad_bytes = DcMstring::new().into_bytes();
        bad_bytes.extend_from_slice(&DC_203_BYTES);
        bad_bytes.push(99);
        bad_bytes.extend_from_slice(&u128::MAX.to_be_bytes());
        assert_eq!(
            validate_dcmst(&bad_bytes),
            Err(DcMixedError::InvalidEncapsulationType {
                offset: 25,
                type_byte: 99,
            })
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_non_encapsulating_dc203_character_token_roundtrip() -> Result<()> {
        // Dc 203 appearing as an atomic character token (e.g. standalone at EOF or
        // followed by non-encapsulation Dcs such as in graph node definitions
        // `298 605 203 299` or `584 203 572`) must validate, iterate, and roundtrip
        // cleanly without being misread as a binary encapsulation header.
        let (standalone_203, _) =
            crate::converters::dcal::dcsh_to_dcmstring_with_options(
                b"203", false,
            )?;
        validate_dcmst(standalone_203.as_bytes())?;
        let chunks: Vec<_> = standalone_203.chunks().collect();
        assert_eq!(chunks.len(), 1);
        assert_eq!(
            standalone_203.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_short(203)]
        );

        let (node_seq, _) =
            crate::converters::dcal::dcsh_to_dcmstring_with_options(
                b"298 605 203 299",
                false,
            )?;
        validate_dcmst(node_seq.as_bytes())?;
        let dc_str = node_seq.to_dc_string()?;
        assert_eq!(
            dc_str.chars().collect::<Vec<_>>(),
            vec![
                DcChar::from_short(298),
                DcChar::from_short(605),
                DcChar::from_short(203),
                DcChar::from_short(299),
            ]
        );
        let restored = DcMstring::from_dc_str(&dc_str)?;
        assert_eq!(restored.as_bytes(), node_seq.as_bytes());

        let (dcmm1, _) = dcmstring_to_dcmm1(&node_seq)?;
        let (from_dcmm1, _) = dcmm1_to_dcmstring(&dcmm1)?;
        assert_eq!(from_dcmm1.as_bytes(), node_seq.as_bytes());

        let mut streamed = Vec::new();
        let written = validate_and_copy_dcmm_stream(
            &mut node_seq.as_bytes(),
            &mut streamed,
        )?;
        assert_eq!(written, u64::try_from(node_seq.len())?);
        assert_eq!(streamed.as_slice(), node_seq.as_bytes());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_escaped_dc203_followed_by_encapsulation_type_bytes_roundtrips()
    -> Result<()> {
        // Explicit `255 203` (`Dc 255 "Ignore following Dc"` + `Dc 203 "Begin encapsulated binary data"`)
        // followed immediately by U+0000 (`0x00`), U+0002 (`0x02`), or U+0003 (`0x03`)
        // must never be misparsed as a binary encapsulation header (`TYPE_BINARY_NO_METADATA`,
        // `TYPE_BINARY_METADATA`, or `TYPE_BINARY_CHECKSUM`).
        for input in [
            b"641 255 203 u0".as_slice(),
            b"641 255 203 u2".as_slice(),
            b"641 255 203 u3".as_slice(),
        ] {
            let (mstr, _) =
                crate::converters::dcal::dcsh_to_dcmstring_with_options(
                    input, false,
                )?;
            validate_dcmst(mstr.as_bytes())?;
            let chunks: Vec<_> = mstr.chunks().collect();
            assert_eq!(chunks.len(), 1);
            assert!(matches!(chunks[0], DcMixed::Text(_)));
            let dc_str = mstr.to_dc_string()?;
            let restored = DcMstring::from_dc_str(&dc_str)?;
            assert_eq!(restored.as_bytes(), mstr.as_bytes());

            let (dcmm1, _) = dcmstring_to_dcmm1(&mstr)?;
            let (from_dcmm1, _) = dcmm1_to_dcmstring(&dcmm1)?;
            assert_eq!(from_dcmm1.as_bytes(), mstr.as_bytes());

            let (best_effort, diags) =
                decode_dcmm_slice_best_effort(mstr.as_bytes(), false)?;
            assert!(!diags.has_warnings());
            assert_eq!(best_effort.as_bytes(), mstr.as_bytes());

            let mut streamed = Vec::new();
            let written = validate_and_copy_dcmm_stream(
                &mut mstr.as_bytes(),
                &mut streamed,
            )?;
            assert_eq!(written, u64::try_from(mstr.len())?);
            assert_eq!(streamed.as_slice(), mstr.as_bytes());
        }

        // Conversely, `255 255` followed by an actual binary encapsulation block (`203 ...`)
        // has the first `255` escaping the second `255`, leaving `203` unescaped so that
        // the binary encapsulation block is still recognized and preserved.
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(255));
        doc.push_char(DcChar::from_short(255));
        doc.push_binary(b"abc");
        validate_dcmst(doc.as_bytes())?;
        let chunks: Vec<_> = doc.chunks().collect();
        assert_eq!(chunks.len(), 2);
        assert!(matches!(chunks[0], DcMixed::Text(_)));
        assert!(matches!(
            chunks[1],
            DcMixed::BinaryWithMetadata { data: b"abc", .. }
        ));
        let dc_str = doc.to_dc_string()?;
        let restored = DcMstring::from_dc_str(&dc_str)?;
        assert_eq!(restored.as_bytes(), doc.as_bytes());

        Ok(())
    }

    #[crate::ctb_test]
    fn test_legacy_writers_reject_ambiguous_literal_dc203_and_escape_framing()
    -> Result<()> {
        // 1. Unescaped literal Dc 203 followed by U+0000..=U+0004 (or any < 0xF4 byte),
        // even when padded with 32 zero bytes that would otherwise mimic a valid type-0
        // or type-2 binary frame header, must error across all legacy writers.
        for cp in ['\u{0000}', '\u{0001}', '\u{0002}', '\u{0003}', '\u{0004}', 'A', '\u{0080}'] {
            let mut dc_str = DcString::new();
            dc_str.push(DcChar::from_short(203));
            dc_str.push(DcChar::from(cp));
            for _ in 0..32 {
                dc_str.push(DcChar::from('\0'));
            }
            let err = DcMstring::from_dc_str(&dc_str).unwrap_err();
            assert!(
                matches!(
                    err.downcast_ref::<DcMixedError>(),
                    Some(DcMixedError::AmbiguousEncapsulationFraming { .. })
                ),
                "Expected AmbiguousEncapsulationFraming for U+{:04X}, got: {err:#}",
                u32::from(cp)
            );

            // DcWriter must reject before emitting the ambiguous follower.
            let mut sink = Vec::new();
            let mut writer = crate::DcWriter::new(&mut sink);
            writer.push_char(DcChar::from_short(203))?;
            let w_err = writer.push_char(cp).unwrap_err();
            assert!(matches!(
                w_err.downcast_ref::<DcMixedError>(),
                Some(DcMixedError::AmbiguousEncapsulationFraming { .. })
            ));
            assert_eq!(sink, DC_203_BYTES);

            // DcMstring built via infallible push_char must error when exported to
            // DcMixed1, DcMixed2, CtbNodeBundle1..3, or validated for legacy write.
            let mut mst = DcMstring::new();
            mst.push_char(DcChar::from_short(203));
            mst.push_char(cp);
            for _ in 0..32 {
                mst.push_char('\0');
            }
            assert!(matches!(
                mst.validate_for_legacy_write(),
                Err(DcMixedError::AmbiguousEncapsulationFraming { .. })
            ));
            assert!(dcmstring_to_dcmm(&mst).is_err());
            assert!(dcmstring_to_dcmm2(&mst).is_err());
            assert!(dcmstring_to_dcmm1(&mst).is_err());
            assert!(crate::converters::dcal::dcmstring_to_ctbnbdl1(&mst).is_err());
            assert!(crate::converters::dcal::dcmstring_to_ctbnbdl2(&mst).is_err());
            assert!(crate::converters::dcal::dcmstring_to_ctbnbdl3(&mst).is_err());
        }

        // 2. Unescaped literal Dc 203 followed immediately by a binary frame, or unescaped
        // single Dc 255 followed immediately by a binary frame, must also error.
        for prefix_dc in [203u32, 255] {
            let mut sink = Vec::new();
            let mut writer = crate::DcWriter::new(&mut sink);
            writer.push_char(DcChar::from_short(prefix_dc))?;
            assert!(writer.push_binary(b"payload").is_err());

            let mut mst = DcMstring::new();
            mst.push_char(DcChar::from_short(prefix_dc));
            mst.push_binary(b"payload");
            assert!(dcmstring_to_dcmm2(&mst).is_err());
            assert!(dcmstring_to_dcmm1(&mst).is_err());
        }

        Ok(())
    }
}
