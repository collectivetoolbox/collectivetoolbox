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

//! Mixed-mode Document Character String (`DcMstring`, `DcMstr`) for the `DcMixed`
//! format (`.dcmm`).
//!
//! Provides borrowed and owned types for DcTF mixed-mode data containing
//! embedded binary payloads with direct (non-base64) storage and
//! optional SHA-256 integrity verification.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::borrow::Borrow;
use std::fmt;
use std::ops::{Deref, DerefMut, Index, RangeFull};

use ctb_formats_dctf::{
    decode_dctf_buf, decode_utf_8e_128_buf, determine_dctf_error_len,
    determine_utf_8e_128_error_len, encode_dctf_buf, encode_utf_8e_128_buf,
};
use sha2::{Digest, Sha256};

use crate::{DcChar, DcStr, DcString, DcUtfError};
use ctb_formats_dcdata::dc_char::DcCharExt;
use ctb_formats_dcdata::syntax::DcRole;
pub use ctb_formats_utilities::FormatLog;
use ctb_utilities::format_support::SupportedHashFormat;

mod dcmm1_convert;
mod dcmm2_convert;
mod stream_chars;
mod stream_copy;
mod validation;

pub use dcmm1_convert::*;
pub use dcmm2_convert::*;
pub use stream_chars::*;
pub use stream_copy::*;
pub use validation::*;

/// Identifies the binary framing revision of a `DcMixed` document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DcmmVersion {
    /// Legacy `DcMixed1` (`f642`, `DcUtf`, frame tags `0..=4`).
    V1,
    /// Legacy `DcMixed2` (`f643`, `DcTF`, frame tags `0..=4`).
    V2,
    /// Current `DcMixed3` (`DcTF`, continuation-byte frame tags `0x80..=0xBF`).
    V3,
}

/// Magic header bytes for the `DcMixed` format (`DcMM\0`).
pub const DCMM_MAGIC: [u8; 5] = [b'D', b'c', b'M', b'M', 0];

/// Binary equivalent of current `DcMixed3` format UUID `d7e4f83d-ff7d-4041-82ce-1a1ab22af3ba`.
pub const DCMM_UUID_V3: [u8; 16] = [
    0xd7, 0xe4, 0xf8, 0x3d, 0xff, 0x7d, 0x40, 0x41, 0x82, 0xce, 0x1a, 0x1a,
    0xb2, 0x2a, 0xf3, 0xba,
];

/// Binary equivalent of the canonical in-memory `DcMixed` format UUID (`DcMixed3`).
pub const DCMM_UUID: [u8; 16] = DCMM_UUID_V3;

/// Binary equivalent of legacy `DcMixed2` format UUID `b0327a84-b745-492c-b39d-77c2827e3a6f`.
pub const DCMM_UUID_V2: [u8; 16] = [
    0xb0, 0x32, 0x7a, 0x84, 0xb7, 0x45, 0x49, 0x2c, 0xb3, 0x9d, 0x77, 0xc2,
    0x82, 0x7e, 0x3a, 0x6f,
];

/// Binary equivalent of legacy `DcMixed1` format UUID `d5ab819e-9b8e-4d61-adbc-933e8851e79a`.
pub const DCMM_UUID_V1: [u8; 16] = [
    0xd5, 0xab, 0x81, 0x9e, 0x9b, 0x8e, 0x4d, 0x61, 0xad, 0xbc, 0x93, 0x3e,
    0x88, 0x51, 0xe7, 0x9a,
];

/// Total length of the `DcMixed` document header (21 bytes).
pub const DCMM_HEADER_LEN: usize = 21;

/// `DcMixed3` type byte indicating direct binary encapsulation (unchecksummed).
pub const TYPE_BINARY: u8 = 0x80;

/// Retired `DcMixed3` type byte mirroring legacy type 1 (rejected by readers).
pub const TYPE_LEGACY_TEXT: u8 = 0x81;

/// `DcMixed3` type byte indicating direct binary payload with a length-delimited DcTF metadata block.
pub const TYPE_BINARY_METADATA: u8 = 0x82;

/// `DcMixed3` type byte indicating direct binary encapsulation with a 32-byte SHA-256 checksum.
pub const TYPE_BINARY_SHA256: u8 = 0x83;

/// Retired `DcMixed3` type byte mirroring legacy type 4 (rejected by readers).
pub const TYPE_LEGACY_SHA256: u8 = 0x84;

/// Legacy `DcMixed1`/`DcMixed2` type byte for direct binary encapsulation (unchecksummed).
pub const LEGACY_TYPE_BINARY: u8 = 0;

/// Legacy `DcMixed1`/`DcMixed2` retired type byte 1.
pub const LEGACY_TYPE_LEGACY_TEXT: u8 = 1;

/// Legacy `DcMixed1`/`DcMixed2` type byte for binary payload with metadata block.
pub const LEGACY_TYPE_BINARY_METADATA: u8 = 2;

/// Legacy `DcMixed1`/`DcMixed2` type byte for binary payload with 32-byte SHA-256 checksum.
pub const LEGACY_TYPE_BINARY_SHA256: u8 = 3;

/// Legacy `DcMixed1`/`DcMixed2` retired type byte 4.
pub const LEGACY_TYPE_LEGACY_SHA256: u8 = 4;

pub use ctb_formats_dcdata::dc::{
    DC_END_ENCAPSULATION_BINARY, DC_START_ENCAPSULATION_BINARY,
};

/// Pre-computed DcTF byte sequence for `Dc 203` (`SHORT_DC_REGION_START + 203`).
pub const DC_203_BYTES: [u8; 4] = [0xF4, 0x90, 0x83, 0x8B];

/// Pre-computed legacy UTF-8e-128 (`DcUtf`) byte sequence for `Dc 203` (`SHORT_DC_REGION_START + 203`).
pub const DC_203_BYTES_V1: [u8; 6] = [0xFF, 0x84, 0x84, 0x90, 0x83, 0x8B];

const ENCAP_TYPE_IDX: usize = DC_203_BYTES.len();
const ENCAP_SIZE_START: usize = ENCAP_TYPE_IDX + 1;
const ENCAP_SIZE_END: usize = ENCAP_SIZE_START + 16;
const ENCAP_META_LEN_END: usize = ENCAP_SIZE_END + 16;
const ENCAP_SHA256_END: usize = ENCAP_SIZE_END + 32;

/// Errors encountered while parsing or validating `DcMixed` / `DcMstring` data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DcMixedError {
    /// Invalid typed encapsulation metadata, length, or checksum.
    InvalidMetadata {
        /// Byte offset of the metadata block.
        offset: usize,
        /// Explanation of the failure.
        message: String,
    },
    /// Document is shorter than the 21-byte header.
    TooShort {
        /// Actual length of the slice in bytes.
        len: usize,
    },
    /// Magic header does not match `DcMM\0`.
    InvalidMagic {
        /// Found magic bytes.
        found: [u8; 5],
    },
    /// UUID does not match `d5ab819e-9b8e-4d61-adbc-933e8851e79a`.
    InvalidUuid {
        /// Found UUID bytes.
        found: [u8; 16],
    },
    /// Encapsulation header or payload is truncated before expected length.
    TruncatedEncapsulation {
        /// Byte offset in stream where encapsulation starts.
        offset: usize,
        /// Expected minimum byte count from offset.
        expected: usize,
        /// Available byte count from offset.
        available: usize,
    },
    /// Encapsulation type byte is invalid or reserved.
    InvalidEncapsulationType {
        /// Byte offset of the type byte in stream.
        offset: usize,
        /// The invalid type byte found.
        type_byte: u8,
    },
    /// Retired type 1 or 4 has ambiguous legacy DcUtf semantics. I think they were meant to indicate that the stored data is to be *interpreted* as DcUtf, not that it was *stored* as DcUtf, but the implementation used them to store data as DcUtf (invalid Dc 203 syntax). Since indicating the type of stored data is now possible using the new type byte 2, the original use case of these is satisfied. As they were never used, they are reported as an error if encountered.
    UnsupportedLegacyType {
        /// Byte offset of the type byte.
        offset: usize,
        /// Retired type byte.
        type_byte: u8,
    },
    /// Encapsulated payload size exceeds addressable memory size (`usize`).
    SizeOverflow {
        /// Byte offset where encapsulation starts.
        offset: usize,
        /// Size specified in header.
        size: u128,
    },
    /// SHA-256 checksum verification failed for an encapsulated payload.
    ChecksumMismatch {
        /// Byte offset where encapsulation starts.
        offset: usize,
        /// Expected SHA-256 digest from header.
        expected: [u8; 32],
        /// Actual computed SHA-256 digest.
        actual: [u8; 32],
    },
    /// Malformed or non-canonical UTF-8e-128 sequence encountered.
    InvalidUtf8e128 {
        /// Byte offset where invalid sequence begins.
        offset: usize,
        /// Underlying UTF-8e-128 error.
        source: DcUtfError,
    },
    /// Unescaped literal `Dc 203` (`Begin encapsulated binary data`) or `Dc 255`
    /// (`Ignore following Dc`) followed by bytes that legacy `DcMixed1`/`DcMixed2`
    /// readers cannot disambiguate from an encapsulation frame.
    AmbiguousEncapsulationFraming {
        /// Byte offset where the ambiguous sequence begins.
        offset: usize,
        /// Explanation of why the sequence cannot be disambiguated.
        message: String,
    },
}

impl fmt::Display for DcMixedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMetadata { offset, message } => {
                write!(
                    f,
                    "Invalid encapsulation metadata at offset {offset}: {message}"
                )
            }
            Self::TooShort { len } => {
                write!(
                    f,
                    "DcMixed document too short ({len} bytes, minimum 21 bytes)"
                )
            }
            Self::InvalidMagic { found } => {
                write!(f, "Invalid DcMixed magic header: {found:?}")
            }
            Self::InvalidUuid { found } => {
                write!(f, "Invalid DcMixed UUID header: {found:?}")
            }
            Self::TruncatedEncapsulation {
                offset,
                expected,
                available,
            } => {
                write!(
                    f,
                    "Truncated encapsulation at offset {offset}: expected {expected} bytes, available {available}"
                )
            }
            Self::InvalidEncapsulationType { offset, type_byte } => {
                write!(
                    f,
                    "Invalid encapsulation type {type_byte} at offset {offset}"
                )
            }
            Self::UnsupportedLegacyType { offset, type_byte } => {
                write!(
                    f,
                    "Unsupported legacy DcMixed type {type_byte} at offset {offset}: ambiguous DcUtf semantics; use type 2 with declared type metadata"
                )
            }
            Self::SizeOverflow { offset, size } => {
                write!(
                    f,
                    "Encapsulation size {size} exceeds addressable memory at offset {offset}"
                )
            }
            Self::ChecksumMismatch {
                offset,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "SHA-256 checksum mismatch at offset {offset}: expected {expected:?}, actual {actual:?}"
                )
            }
            Self::InvalidUtf8e128 { offset, source } => {
                write!(
                    f,
                    "Invalid UTF-8e-128 sequence at offset {offset}: {source}"
                )
            }
            Self::AmbiguousEncapsulationFraming { offset, message } => {
                write!(
                    f,
                    "Ambiguous DcMixed encapsulation framing at offset {offset}: {message}"
                )
            }
        }
    }
}

impl std::error::Error for DcMixedError {}

/// A segment of data in a `DcMixed` document.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DcMixed<'a> {
    /// Normal Document Character / Unicode text.
    Text(&'a DcStr),
    /// Direct binary encapsulated data with optional SHA-256 digest.
    Binary {
        /// Raw binary slice.
        data: &'a [u8],
        /// Optional 32-byte SHA-256 digest.
        sha256: Option<[u8; 32]>,
    },
    /// Direct binary payload with optional type and checksum encoded as DcUtf.
    BinaryWithMetadata {
        /// Raw binary slice.
        data: &'a [u8],
        /// DcUtf metadata containing `[type]? [checksum]?`.
        metadata: &'a DcStr,
    },
}

impl<'a> DcMixed<'a> {
    /// Creates a borrowed `DcMixed::Text` segment.
    #[must_use]
    pub const fn text(s: &'a DcStr) -> Self {
        Self::Text(s)
    }

    /// Creates an unchecksummed binary segment (`TYPE_BINARY`).
    #[must_use]
    pub const fn binary(data: &'a [u8]) -> Self {
        Self::Binary { data, sha256: None }
    }

    /// Creates a SHA-256 checksummed binary segment (`TYPE_BINARY_SHA256`).
    #[must_use]
    pub const fn binary_sha256(data: &'a [u8], sha256: [u8; 32]) -> Self {
        Self::Binary {
            data,
            sha256: Some(sha256),
        }
    }

    /// Returns the text slice if this segment is `Text`.
    #[must_use]
    pub fn as_text(&self) -> Option<&'a DcStr> {
        match self {
            Self::Text(s) => Some(*s),
            _ => None,
        }
    }

    /// Returns the binary slice if this segment is `Binary`.
    #[must_use]
    pub fn as_binary(&self) -> Option<&'a [u8]> {
        match self {
            Self::Binary { data, .. }
            | Self::BinaryWithMetadata { data, .. } => Some(*data),
            _ => None,
        }
    }

    /// Returns the legacy fixed-header SHA-256 checksum, if present.
    ///
    /// Type-2 checksums are retained in the segment's DcUtf metadata instead.
    #[must_use]
    pub const fn sha256(&self) -> Option<[u8; 32]> {
        match self {
            Self::Text(_) | Self::BinaryWithMetadata { .. } => None,
            Self::Binary { sha256, .. } => *sha256,
        }
    }

    /// Verifies the SHA-256 checksum against payload data.
    ///
    /// Returns `true` if checksum matches, or `true` if no checksum is attached.
    #[must_use]
    pub fn verify_checksum(&self) -> bool {
        match self {
            Self::Text(_) => true,
            Self::BinaryWithMetadata { data, metadata } => {
                crate::encapsulation::validate_metadata(metadata, data).is_ok()
            }
            Self::Binary { data, sha256 } => {
                if let Some(expected) = sha256 {
                    let actual = Sha256::digest(data);
                    actual.as_slice() == expected.as_slice()
                } else {
                    true
                }
            }
        }
    }
}

/// Type alias for `DcMixed`.
pub type DcMixedChunk<'a> = DcMixed<'a>;

/// An owned segment of data in a `DcMixed` document.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DcMixedOwned {
    /// Normal Document Character / Unicode text.
    Text(DcString),
    /// Direct binary encapsulated data with optional SHA-256 digest.
    Binary {
        /// Raw binary data.
        data: Vec<u8>,
        /// Optional 32-byte SHA-256 digest.
        sha256: Option<[u8; 32]>,
    },
    /// Direct binary payload with optional type and checksum encoded as DcUtf.
    BinaryWithMetadata {
        /// Raw binary bytes.
        data: Vec<u8>,
        /// DcUtf metadata containing `[type]? [checksum]?`.
        metadata: DcString,
    },
}

/// A borrowed slice representing valid `DcMixed` format data (`.dcmm`).  Analogous to `DcStr` and Rust's `str`.
#[repr(transparent)]
#[derive(Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct DcMstr {
    pub(crate) inner: [u8],
}

impl DcMstr {
    /// Validates the provided byte slice as valid `DcMixed` and wraps it as a `&DcMstr`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the byte slice does not conform to the `DcMixed` specification.
    pub fn from_bytes(bytes: &[u8]) -> Result<&Self, DcMixedError> {
        Self::from_bytes_with_policy(
            bytes,
            &crate::DcProjectionPolicy::strict(),
        )
    }

    pub(crate) fn from_bytes_with_policy<'a>(
        bytes: &'a [u8],
        policy: &crate::DcProjectionPolicy,
    ) -> Result<&'a Self, DcMixedError> {
        validate_dcmst_with_policy(bytes, policy)?;
        #[expect(
            unsafe_code,
            reason = "DcMstr is #[repr(transparent)] around [u8] and bytes have been fully validated"
        )]
        // Safety: bytes have been validated as conforming to DcMixed format.
        Ok(unsafe { Self::from_bytes_unchecked(bytes) })
    }

    /// Creates a `&DcMstr` from a byte slice without validation.
    ///
    /// # Safety
    /// The caller must ensure that `bytes` contains valid `DcMixed` data.
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "DcMstr is #[repr(transparent)] around [u8], so &[u8] and &DcMstr have identical layout"
    )]
    pub const unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        // Safety: Caller guarantees valid DcMixed data and DcMstr is #[repr(transparent)] around [u8].
        unsafe { std::mem::transmute::<&[u8], &Self>(bytes) }
    }

    /// Validates the mutable byte slice as valid `DcMixed` and wraps it as a `&mut DcMstr`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the slice does not conform to `DcMixed`.
    pub fn from_bytes_mut(bytes: &mut [u8]) -> Result<&mut Self, DcMixedError> {
        validate_dcmst(bytes)?;
        #[expect(
            unsafe_code,
            reason = "DcMstr is #[repr(transparent)] around [u8] and bytes have been fully validated"
        )]
        // Safety: bytes have been validated as conforming to DcMixed format.
        Ok(unsafe { Self::from_bytes_unchecked_mut(bytes) })
    }

    /// Creates a `&mut DcMstr` without validation.
    ///
    /// # Safety
    /// The caller must ensure `bytes` contains valid `DcMixed` data.
    #[expect(
        unsafe_code,
        clippy::transmute_ptr_to_ptr,
        reason = "DcMstr is #[repr(transparent)] around [u8], so &mut [u8] and &mut DcMstr have identical layout; pointer casts require as which is denied by clippy"
    )]
    pub unsafe fn from_bytes_unchecked_mut(bytes: &mut [u8]) -> &mut Self {
        // Safety: Caller guarantees valid DcMixed data and DcMstr is #[repr(transparent)] around [u8].
        unsafe { std::mem::transmute::<&mut [u8], &mut Self>(bytes) }
    }

    /// Returns the underlying byte slice (including the 21-byte header).
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.inner
    }

    /// Returns the total byte length of the slice (including the 21-byte header).
    #[must_use]
    pub const fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns `true` if the document has no payload data (only contains the 21-byte header).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.inner.len() <= DCMM_HEADER_LEN
    }

    /// Returns the 21-byte document header (`DcMM\0` + UUID).
    #[must_use]
    pub fn header(&self) -> &[u8] {
        #[expect(
            clippy::expect_used,
            reason = "A valid DcMstr is guaranteed to be at least DCMM_HEADER_LEN (21 bytes)"
        )]
        self.inner
            .get(..DCMM_HEADER_LEN)
            .expect("DcMstr is guaranteed >= 21 bytes")
    }

    /// Returns the slice of payload bytes occurring after the 21-byte header.
    #[must_use]
    pub fn payload_bytes(&self) -> &[u8] {
        #[expect(
            clippy::expect_used,
            reason = "A valid DcMstr is guaranteed to be at least DCMM_HEADER_LEN (21 bytes)"
        )]
        self.inner
            .get(DCMM_HEADER_LEN..)
            .expect("DcMstr is guaranteed >= 21 bytes")
    }

    /// Returns the length in bytes of the payload after the 21-byte header.
    #[must_use]
    pub fn payload_len(&self) -> usize {
        self.inner.len().saturating_sub(DCMM_HEADER_LEN)
    }

    /// Returns an iterator yielding `DcMixed` chunks (text segments and encapsulated payloads).
    #[must_use]
    pub fn chunks(&self) -> DcMixedChunks<'_> {
        DcMixedChunks {
            slice: self.payload_bytes(),
        }
    }

    /// Converts this `DcMstr` into a standard `DcString` (DcUtf) representation.
    ///
    /// Binary payloads are converted into base64 characters between Dc 203 and
    /// Dc 204, with byte length and any declared type or checksum.
    ///
    /// # Errors
    /// Returns error if base64 encoding fails.
    pub fn to_dc_string(&self) -> Result<DcString> {
        self.to_dc_string_with_policy(&crate::DcProjectionPolicy::strict())
    }

    /// Converts this `DcMstr` into a standard `DcString` (DcUtf) representation
    /// using the provided [`crate::DcProjectionPolicy`].
    pub fn to_dc_string_with_policy(
        &self,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<DcString> {
        self.to_dc_string_with_policy_and_resolver(
            policy,
            ctb_formats_dcdata::syntax::default_syntax_resolver().as_ref(),
        )
    }

    /// Converts this `DcMstr` into a standard `DcString` (DcUtf) representation
    /// using the provided [`crate::DcProjectionPolicy`] and [`crate::SyntaxRuleResolver`].
    pub fn to_dc_string_with_policy_and_resolver(
        &self,
        policy: &crate::DcProjectionPolicy,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<DcString> {
        let mut out = DcString::new();
        self.try_for_each_dc_char_with_policy_and_resolver(
            policy,
            resolver,
            |ch| {
                out.push(ch);
                Ok(())
            },
        )?;
        Ok(out)
    }

    /// Visits every projected [`DcChar`] in this `DcMstr` lazily chunk-by-chunk
    /// without allocating a full-document `DcString`.
    pub fn try_for_each_dc_char_with_policy<F>(
        &self,
        policy: &crate::DcProjectionPolicy,
        on_char: F,
    ) -> Result<()>
    where
        F: FnMut(DcChar) -> Result<()>,
    {
        self.try_for_each_dc_char_with_policy_and_resolver(
            policy,
            ctb_formats_dcdata::syntax::default_syntax_resolver().as_ref(),
            on_char,
        )
    }

    /// Visits every projected [`DcChar`] in this `DcMstr` lazily chunk-by-chunk
    /// using the provided [`crate::DcProjectionPolicy`] and
    /// [`crate::SyntaxRuleResolver`].
    pub fn try_for_each_dc_char_with_policy_and_resolver<F>(
        &self,
        policy: &crate::DcProjectionPolicy,
        resolver: &dyn crate::SyntaxRuleResolver,
        mut on_char: F,
    ) -> Result<()>
    where
        F: FnMut(DcChar) -> Result<()>,
    {
        let empty_meta = DcString::new();
        for chunk in self.chunks() {
            match chunk {
                DcMixed::Text(text) => {
                    for ch in text.chars() {
                        on_char(ch)?;
                    }
                }
                DcMixed::Binary { data, sha256 } => {
                    let owned_meta;
                    let metadata: &DcStr = if let Some(digest) = sha256 {
                        owned_meta = crate::encapsulation::checksum_text(
                            ctb_utilities::format_id::DC_SHA256,
                            &digest,
                        )?;
                        &owned_meta
                    } else {
                        &empty_meta
                    };
                    crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                        data,
                        metadata,
                        policy,
                        resolver,
                        &mut on_char,
                    )?;
                }
                DcMixed::BinaryWithMetadata { data, metadata } => {
                    crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                        data,
                        metadata,
                        policy,
                        resolver,
                        &mut on_char,
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Converts this `DcMstr` into a token stream of native `u128` character
    /// identifiers suitable for syntax parsing and validation.
    ///
    /// # Errors
    /// Returns an error if any character or payload cannot be converted.
    pub fn to_dc_tokens(&self) -> Result<Vec<u128>> {
        let dc_str = self.to_dc_string()?;
        Ok(dc_str.chars().map(ctb_utilities::DcChar::to_u128).collect())
    }
}

impl PartialEq<str> for DcMstr {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self == DcMstring::from(other).as_mstr()
    }
}

impl PartialEq<&str> for DcMstr {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self == DcMstring::from(*other).as_mstr()
    }
}

impl PartialEq<DcStr> for DcMstr {
    #[inline]
    fn eq(&self, other: &DcStr) -> bool {
        DcMstring::from_dc_str(other).is_ok_and(|mst| self == mst.as_mstr())
    }
}

impl AsRef<[u8]> for DcMstr {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        &self.inner
    }
}

impl AsRef<DcMstr> for DcMstr {
    #[inline]
    fn as_ref(&self) -> &Self {
        self
    }
}

impl ToOwned for DcMstr {
    type Owned = DcMstring;

    fn to_owned(&self) -> Self::Owned {
        DcMstring {
            inner: self.inner.to_vec(),
            tail_state: None,
            ambiguous_error: None,
        }
    }
}

impl Index<RangeFull> for DcMstr {
    type Output = Self;

    #[inline]
    fn index(&self, _: RangeFull) -> &Self::Output {
        self
    }
}

impl fmt::Display for DcMstr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for chunk in self.chunks() {
            match chunk {
                DcMixed::Text(t) => write!(f, "{t}")?,
                DcMixed::Binary { data, sha256 } => {
                    if sha256.is_some() {
                        write!(
                            f,
                            "[Binary blob: {} bytes, SHA-256 verified]",
                            data.len()
                        )?;
                    } else {
                        write!(f, "[Binary blob: {} bytes]", data.len())?;
                    }
                }
                DcMixed::BinaryWithMetadata { data, .. } => {
                    write!(f, "[Typed binary blob: {} bytes]", data.len())?;
                }
            }
        }
        Ok(())
    }
}

impl fmt::Debug for DcMstr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DcMstr(\"{self}\")")
    }
}

/// An owned, growable buffer containing valid `DcMixed` (Dc mixed mode) format data (`.dcmm`). Analogous to `DcString` and Rust's `String`.
#[derive(Clone)]
pub struct DcMstring {
    pub(crate) inner: Vec<u8>,
    pub(crate) tail_state: Option<DcMixedTailState>,
    pub(crate) ambiguous_error: Option<DcMixedError>,
}

impl PartialEq for DcMstring {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_mstr() == other.as_mstr()
    }
}

impl Eq for DcMstring {}

impl PartialOrd for DcMstring {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DcMstring {
    #[inline]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_mstr().cmp(other.as_mstr())
    }
}

impl std::hash::Hash for DcMstring {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_mstr().hash(state);
    }
}

impl Default for DcMstring {
    fn default() -> Self {
        Self::new()
    }
}

impl DcMstring {
    pub(crate) fn ensure_tail_state(
        &mut self,
    ) -> Result<&mut DcMixedTailState, DcMixedError> {
        if self.tail_state.is_none() {
            let computed = validate_dcmst_with_policy(
                &self.inner,
                &crate::DcProjectionPolicy::forgiving(),
            )?;
            self.tail_state = Some(computed);
        }
        #[expect(
            clippy::expect_used,
            reason = "self.tail_state was populated immediately above when None"
        )]
        Ok(self.tail_state.as_mut().expect("tail_state initialized"))
    }

    /// Validates that this `DcMstring` contains no unescaped literal `Dc 203`
    /// or `Dc 255` framing ambiguities and can be unambiguously represented in
    /// legacy `DcMixed1`/`DcMixed2` formats.
    ///
    /// # Errors
    /// Returns [`DcMixedError`] if the written character/frame sequence cannot
    /// be unambiguously decoded by legacy `DcMixed1`/`DcMixed2` readers.
    pub fn validate_for_legacy_write(&self) -> Result<(), DcMixedError> {
        if let Some(err) = &self.ambiguous_error {
            return Err(err.clone());
        }
        validate_dcmst_for_legacy_write(&self.inner)
    }

    /// Appends through the same encoder used for direct streaming output.
    pub fn writer(&mut self) -> crate::DcWriter<'_> {
        let initial_tail = match self.tail_state {
            Some(state) => state,
            None => validate_dcmst_with_policy(
                &self.inner,
                &crate::DcProjectionPolicy::forgiving(),
            )
            // Reason for fallback: if prior bytes were already invalid, ambiguous_error or validate_for_legacy_write catches them; Normal lets DcWriter still check subsequent writes.
            .unwrap_or(DcMixedTailState::Normal),
        };
        self.tail_state = Some(initial_tail);
        crate::DcWriter::for_dcmstring(
            &mut self.inner,
            &mut self.tail_state,
            &mut self.ambiguous_error,
            initial_tail,
        )
    }

    /// Creates a new, empty `DcMstring` initialized with the standard 21-byte header.
    #[must_use]
    pub fn new() -> Self {
        let mut inner = Vec::with_capacity(DCMM_HEADER_LEN);
        inner.extend_from_slice(&DCMM_MAGIC);
        inner.extend_from_slice(&DCMM_UUID);
        Self {
            inner,
            tail_state: Some(DcMixedTailState::Normal),
            ambiguous_error: None,
        }
    }

    /// Creates an empty `DcMstring` with pre-allocated capacity in bytes.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(DCMM_HEADER_LEN);
        let mut inner = Vec::with_capacity(cap);
        inner.extend_from_slice(&DCMM_MAGIC);
        inner.extend_from_slice(&DCMM_UUID);
        Self {
            inner,
            tail_state: Some(DcMixedTailState::Normal),
            ambiguous_error: None,
        }
    }

    /// Validates an owned `Vec<u8>` as `DcMixed` and wraps it in `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the bytes do not conform to the `DcMixed` specification.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, DcMixedError> {
        let tail = validate_dcmst_with_policy(
            &bytes,
            &crate::DcProjectionPolicy::strict(),
        )?;
        Ok(Self {
            inner: bytes,
            tail_state: Some(tail),
            ambiguous_error: None,
        })
    }

    /// Prepends the canonical 21-byte `DcMixed` header (`DCMM_MAGIC` + `DCMM_UUID`)
    /// onto headerless mailbox payload bytes (`payload`) and validates the resulting
    /// mixed-mode stream.
    ///
    /// # Errors
    /// Returns `DcMixedError` if `payload` is not a valid `DcMixed` body.
    pub fn from_payload_bytes(payload: &[u8]) -> Result<Self, DcMixedError> {
        let mut full =
            Vec::with_capacity(DCMM_HEADER_LEN.saturating_add(payload.len()));
        full.extend_from_slice(&DCMM_MAGIC);
        full.extend_from_slice(&DCMM_UUID);
        full.extend_from_slice(payload);
        match Self::from_bytes(full) {
            Ok(mst) => Ok(mst),
            Err(mixed_err) => {
                if let Ok(dc_str) = DcStr::from_bytes(payload)
                    && let Ok(mst) = Self::from_dc_str(dc_str)
                {
                    return Ok(mst);
                }
                Err(mixed_err)
            }
        }
    }

    /// Validates an owned `Vec<u8>` as `DcMixed` using `policy` and wraps it in `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the bytes do not conform to the `DcMixed` specification.
    pub fn from_bytes_with_policy(
        bytes: Vec<u8>,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<Self, DcMixedError> {
        let tail = validate_dcmst_with_policy(&bytes, policy)?;
        Ok(Self {
            inner: bytes,
            tail_state: Some(tail),
            ambiguous_error: None,
        })
    }

    /// Validates a borrowed `&[u8]` as `DcMixed` and creates an owned `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the slice does not conform to the `DcMixed` specification.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, DcMixedError> {
        let tail = validate_dcmst_with_policy(
            bytes,
            &crate::DcProjectionPolicy::strict(),
        )?;
        Ok(Self {
            inner: bytes.to_vec(),
            tail_state: Some(tail),
            ambiguous_error: None,
        })
    }

    /// Validates a borrowed `&[u8]` as `DcMixed` using `policy` and creates an owned `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the slice does not conform to the `DcMixed` specification.
    pub fn from_slice_with_policy(
        bytes: &[u8],
        policy: &crate::DcProjectionPolicy,
    ) -> Result<Self, DcMixedError> {
        let tail = validate_dcmst_with_policy(bytes, policy)?;
        Ok(Self {
            inner: bytes.to_vec(),
            tail_state: Some(tail),
            ambiguous_error: None,
        })
    }

    /// Wraps a `Vec<u8>` as `DcMstring` without validation.
    ///
    /// # Safety
    /// Caller must ensure `bytes` contains valid `DcMixed` format data.
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Caller guarantees bytes are valid DcMixed format"
    )]
    pub const unsafe fn from_bytes_unchecked(bytes: Vec<u8>) -> Self {
        Self {
            inner: bytes,
            tail_state: None,
            ambiguous_error: None,
        }
    }

    /// Converts a standard `DcStr` (DcUtf) into a `DcMstring` document.
    ///
    /// Dc 203 regions contain an optional type, decoded byte length, checksum,
    /// and base64 payload. They are stored as direct type-2 binary runs.
    ///
    /// # Errors
    /// Returns an error for malformed encapsulations or invalid lengths and
    /// checksums. Base64 spelling and framing may be normalized.
    pub fn from_dc_str(s: &DcStr) -> Result<Self> {
        Self::from_dc_str_with_policy(s, &crate::DcProjectionPolicy::strict())
    }

    /// Converts a standard `DcStr` (DcUtf) into a `DcMstring` document using
    /// the provided [`crate::DcProjectionPolicy`].
    pub fn from_dc_str_with_policy(
        s: &DcStr,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<Self> {
        Self::from_dc_str_with_policy_and_resolver(
            s,
            policy,
            ctb_formats_dcdata::syntax::default_syntax_resolver().as_ref(),
        )
    }

    /// Converts a standard `DcStr` (DcUtf) into a `DcMstring` document using
    /// the provided [`crate::DcProjectionPolicy`] and [`crate::SyntaxRuleResolver`].
    pub fn from_dc_str_with_policy_and_resolver(
        s: &DcStr,
        policy: &crate::DcProjectionPolicy,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<Self> {
        let mut mst = Self::new();
        let mut offset = 0usize;
        let mut escaped = false;
        while offset < s.len() {
            let remaining = s
                .get(offset..)
                .context("Invalid DcUtf conversion boundary")?;
            let (val, char_len) = match decode_dctf_buf(remaining.as_ref()) {
                Some(res) => res,
                None => anyhow::bail!("Missing Dc character"),
            };
            let ch = DcChar(val);
            if escaped {
                escaped = false;
                mst.try_push_char_with_resolver(ch, resolver)?;
                offset = offset.saturating_add(char_len);
                continue;
            }
            if ch.fills_role_with(DcRole::Escape, resolver) {
                escaped = true;
                mst.try_push_char_with_resolver(ch, resolver)?;
                offset = offset.saturating_add(char_len);
                continue;
            }
            if ch.fills_role_with(DcRole::StartEncapsulationBinary, resolver) {
                let is_textual_encap = remaining
                    .as_bytes()
                    .get(char_len..)
                    .and_then(decode_dctf_buf)
                    .is_some_and(|(next_val, _)| {
                        is_textual_encapsulation_follower(
                            DcChar(next_val),
                            resolver,
                        )
                    });
                if is_textual_encap {
                    let (metadata, data, consumed) =
                        crate::encapsulation::parse_text_with_policy_and_resolver(
                            remaining, policy, resolver,
                        )?;
                    mst.push_binary_with_metadata_policy_and_resolver(
                        &data, &metadata, policy, resolver,
                    )?;
                    offset = offset.saturating_add(consumed);
                } else {
                    mst.try_push_char_with_resolver(ch, resolver)?;
                    offset = offset.saturating_add(char_len);
                }
            } else {
                mst.try_push_char_with_resolver(ch, resolver)?;
                offset = offset.saturating_add(char_len);
            }
        }
        Ok(mst)
    }

    /// Converts a standard `DcString` (DcUtf) into a `DcMstring` document.
    pub fn from_dc_string(s: &DcString) -> Result<Self> {
        Self::from_dc_str(s)
    }

    /// Converts a standard `DcString` (DcUtf) into a `DcMstring` document using
    /// the provided [`crate::DcProjectionPolicy`].
    pub fn from_dc_string_with_policy(
        s: &DcString,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<Self> {
        Self::from_dc_str_with_policy(s, policy)
    }

    /// Converts this `DcMstring` into a standard `DcString` (DcUtf) representation.
    pub fn to_dc_string(&self) -> Result<DcString> {
        DcMstr::to_dc_string(self)
    }

    /// Converts this `DcMstring` into a standard `DcString` (DcUtf) representation
    /// using the provided [`crate::DcProjectionPolicy`].
    pub fn to_dc_string_with_policy(
        &self,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<DcString> {
        DcMstr::to_dc_string_with_policy(self, policy)
    }

    /// Borrows this `DcMstring` as a `&DcMstr` slice.
    #[inline]
    #[must_use]
    pub fn as_mstr(&self) -> &DcMstr {
        self
    }

    /// Consumes this `DcMstring` and returns the underlying byte vector.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.inner
    }

    /// Fallibly appends a UTF-8 string slice as text, returning an error if it
    /// cannot be disambiguated after an unescaped literal `Dc 203`.
    pub fn try_push_str(&mut self, s: &str) -> Result<(), DcMixedError> {
        if let Some(err) = &self.ambiguous_error {
            return Err(err.clone());
        }
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let str_offset = self.inner.len();
        self.ensure_tail_state()?.advance_utf8_str(
            str_offset,
            s,
            resolver.as_ref(),
        )?;
        self.inner.extend_from_slice(s.as_bytes());
        Ok(())
    }

    /// Appends a standard UTF-8 string slice as text.
    pub fn push_str(&mut self, s: &str) {
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let str_offset = self.inner.len();
        match self.ensure_tail_state() {
            Ok(tail) => {
                if let Err(err) =
                    tail.advance_utf8_str(str_offset, s, resolver.as_ref())
                    && self.ambiguous_error.is_none()
                {
                    self.ambiguous_error = Some(err);
                }
            }
            Err(err) => {
                if self.ambiguous_error.is_none() {
                    self.ambiguous_error = Some(err);
                }
            }
        }
        self.inner.extend_from_slice(s.as_bytes());
    }

    /// Fallibly appends a `DcStr` slice as text, returning an error if any
    /// character sequence cannot be disambiguated in legacy `DcMixed`.
    pub fn try_push_dc_str(&mut self, s: &DcStr) -> Result<(), DcMixedError> {
        if let Some(err) = &self.ambiguous_error {
            return Err(err.clone());
        }
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let base_offset = self.inner.len();
        let mut candidate = *self.ensure_tail_state()?;
        candidate.advance_dc_str(base_offset, s, resolver.as_ref())?;
        self.tail_state = Some(candidate);
        self.inner.extend_from_slice(s.as_bytes());
        Ok(())
    }

    /// Appends a `DcStr` slice as text.
    pub fn push_dc_str(&mut self, s: &DcStr) {
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let base_offset = self.inner.len();
        match self.ensure_tail_state() {
            Ok(tail) => {
                if let Err(err) =
                    tail.advance_dc_str(base_offset, s, resolver.as_ref())
                    && self.ambiguous_error.is_none()
                {
                    self.ambiguous_error = Some(err);
                }
            }
            Err(err) => {
                if self.ambiguous_error.is_none() {
                    self.ambiguous_error = Some(err);
                }
            }
        }
        self.inner.extend_from_slice(s.as_bytes());
    }

    pub(crate) fn try_push_char_with_resolver(
        &mut self,
        ch: impl Into<DcChar>,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<(), DcMixedError> {
        if let Some(err) = &self.ambiguous_error {
            return Err(err.clone());
        }
        let dc = ch.into();
        let mut buf = [0u8; 24];
        let n = encode_dctf_buf(&mut buf, dc.0);
        let first_byte = buf.first().copied().unwrap_or(0);
        let char_offset = self.inner.len();
        self.ensure_tail_state()?.advance_char(
            char_offset,
            dc,
            first_byte,
            resolver,
        )?;
        if let Some(slice) = buf.get(..n) {
            self.inner.extend_from_slice(slice);
        }
        Ok(())
    }

    /// Fallibly appends a single character (`DcChar` or `char`) as text, returning
    /// an error if it cannot be disambiguated in legacy `DcMixed`.
    pub fn try_push_char(
        &mut self,
        ch: impl Into<DcChar>,
    ) -> Result<(), DcMixedError> {
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        self.try_push_char_with_resolver(ch, resolver.as_ref())
    }

    /// Appends a single character (`DcChar` or `char`) as text.
    pub fn push_char(&mut self, ch: impl Into<DcChar>) {
        let dc = ch.into();
        let mut buf = [0u8; 24];
        let n = encode_dctf_buf(&mut buf, dc.0);
        let first_byte = buf.first().copied().unwrap_or(0);
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let char_offset = self.inner.len();
        match self.ensure_tail_state() {
            Ok(tail) => {
                if let Err(err) = tail.advance_char(
                    char_offset,
                    dc,
                    first_byte,
                    resolver.as_ref(),
                ) && self.ambiguous_error.is_none()
                {
                    self.ambiguous_error = Some(err);
                }
            }
            Err(err) => {
                if self.ambiguous_error.is_none() {
                    self.ambiguous_error = Some(err);
                }
            }
        }
        if let Some(slice) = buf.get(..n) {
            self.inner.extend_from_slice(slice);
        }
    }

    /// Fallibly appends a type-2 binary payload with an empty metadata block.
    pub fn try_push_binary(&mut self, data: &[u8]) -> Result<(), DcMixedError> {
        if let Some(err) = &self.ambiguous_error {
            return Err(err.clone());
        }
        let frame_offset = self.inner.len();
        self.ensure_tail_state()?
            .advance_binary_frame(frame_offset)?;
        #[expect(
            clippy::expect_used,
            reason = "usize is at most 64 bits and always fits into u64 on supported architectures"
        )]
        let len_u64 = u64::try_from(data.len()).expect("usize fits into u64");
        self.write_encapsulation_header(TYPE_BINARY_METADATA, len_u64, None);
        self.inner.extend_from_slice(&0u128.to_be_bytes());
        self.inner.extend_from_slice(data);
        Ok(())
    }

    /// Appends a type-2 binary payload with an empty metadata block.
    pub fn push_binary(&mut self, data: &[u8]) {
        let frame_offset = self.inner.len();
        match self.ensure_tail_state() {
            Ok(tail) => {
                if let Err(err) = tail.advance_binary_frame(frame_offset)
                    && self.ambiguous_error.is_none()
                {
                    self.ambiguous_error = Some(err);
                }
            }
            Err(err) => {
                if self.ambiguous_error.is_none() {
                    self.ambiguous_error = Some(err);
                }
            }
        }
        #[expect(
            clippy::expect_used,
            reason = "usize is at most 64 bits and always fits into u64 on supported architectures"
        )]
        let len_u64 = u64::try_from(data.len()).expect("usize fits into u64");
        self.write_encapsulation_header(TYPE_BINARY_METADATA, len_u64, None);
        self.inner.extend_from_slice(&0u128.to_be_bytes());
        self.inner.extend_from_slice(data);
    }

    /// Appends binary data with `[type]? [checksum]?` DcUtf metadata.
    ///
    /// # Errors
    /// Returns an error for invalid metadata or a mismatched checksum.
    pub fn push_binary_with_metadata(
        &mut self,
        data: &[u8],
        metadata: &DcStr,
    ) -> Result<()> {
        self.writer().push_binary_with_metadata(data, metadata)
    }

    /// Appends binary data with `[type]? [checksum]?` DcUtf metadata using the
    /// provided [`crate::DcProjectionPolicy`].
    pub fn push_binary_with_metadata_and_policy(
        &mut self,
        data: &[u8],
        metadata: &DcStr,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<()> {
        self.writer()
            .push_binary_with_metadata_and_policy(data, metadata, policy)
    }

    /// Appends binary data with `[type]? [checksum]?` DcUtf metadata using the
    /// provided [`crate::DcProjectionPolicy`] and [`crate::SyntaxRuleResolver`].
    pub fn push_binary_with_metadata_policy_and_resolver(
        &mut self,
        data: &[u8],
        metadata: &DcStr,
        policy: &crate::DcProjectionPolicy,
        resolver: &dyn crate::SyntaxRuleResolver,
    ) -> Result<()> {
        self.writer().push_binary_with_metadata_policy_and_resolver(
            data, metadata, policy, resolver,
        )
    }

    /// Appends a type-2 binary payload with a DcUtf SHA-256 checksum.
    ///
    /// # Errors
    /// Returns an error if checksum metadata cannot be encoded.
    pub fn push_binary_with_sha256(&mut self, data: &[u8]) -> Result<()> {
        self.writer().push_binary_with_sha256(data)
    }

    /// Appends a typed checksum payload enclosed between `Dc 203` and `Dc 204`.
    ///
    /// Formats the payload as `Dc 203` (`DC_START_ENCAPSULATION_BINARY`), followed by
    /// a hash format and byte length, followed by base64 encapsulation digits
    /// and Dc 204. Mixed mode stores the digest directly with its type.
    ///
    /// # Errors
    /// Returns error if base64 encoding fails.
    pub fn push_checksum(
        &mut self,
        format: impl Into<DcChar>,
        digest: &[u8],
    ) -> Result<()> {
        self.writer().push_checksum(format, digest)
    }

    /// Appends `Dc 641 "Global graph system block most recent node ID at time of document creation"`
    /// followed by the specified System-block node ID (`l<node_id>`).
    pub fn push_system_graph_most_recent_with_id(&mut self, node_id: u128) {
        self.push_char(
            ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        );
        self.push_char(DcChar::from_u128(node_id));
    }

    /// Appends `Dc 641 "Global graph system block most recent node ID at time of document creation"`
    /// followed by the current highest allocated System-block node ID from the runtime seed graph.
    ///
    /// # Errors
    /// Returns an error if the shared runtime seed graph fails to load.
    pub fn push_system_graph_most_recent(&mut self) -> Result<u128> {
        let node_id = ctb_formats_dcdata::seed_graph::current_system_block_most_recent_node_id()?;
        self.push_system_graph_most_recent_with_id(node_id);
        Ok(node_id)
    }

    /// Appends a self-delimited `Dc 1965`..`Dc 1966` [`crate::DcPinDescription`] header.
    ///
    /// # Errors
    /// Returns an error if encoding `pin` fails.
    pub fn push_pin_description(
        &mut self,
        pin: &crate::DcPinDescription,
    ) -> Result<()> {
        crate::DcMixedEncode::encode_dc_mixed(pin, self)
    }

    /// Appends a self-delimited `Dc 1965`..`Dc 1966` [`crate::DcPinDescription`] header
    /// pinning `Dc 641` to the current runtime System-block watermark.
    ///
    /// # Errors
    /// Returns an error if loading the runtime seed graph or encoding the pin fails.
    pub fn push_current_system_pin_description(
        &mut self,
    ) -> Result<crate::DcPinDescription> {
        let node_id = ctb_formats_dcdata::seed_graph::current_system_block_most_recent_node_id()?;
        let pin = crate::DcPinDescription::from_system_node_id(node_id);
        self.push_pin_description(&pin)?;
        Ok(pin)
    }

    /// Appends a binary payload read directly from a stream (`std::io::Read`).
    pub fn push_binary_from_reader<R: std::io::Read + ?Sized>(
        &mut self,
        reader: &mut R,
        size: u64,
        sha256: Option<[u8; 32]>,
    ) -> Result<()> {
        let size_usize = usize::try_from(size).context(
            "Payload size exceeds addressable memory size for in-memory buffer; use write_binary_encapsulation instead",
        )?;
        if let Some(err) = &self.ambiguous_error {
            return Err(err.clone().into());
        }
        let start = self.inner.len();
        self.ensure_tail_state()?.advance_binary_frame(start)?;
        self.inner.reserve(size_usize);
        let result = Self::write_binary_encapsulation(
            &mut self.inner,
            reader,
            size,
            sha256,
        );
        if result.is_err() {
            self.inner.truncate(start);
        }
        result
    }

    /// Writes binary encapsulation directly to a `std::io::Write` stream from a `std::io::Read`.
    pub fn write_binary_encapsulation<
        W: std::io::Write,
        R: std::io::Read + ?Sized,
    >(
        writer: &mut W,
        reader: &mut R,
        size: u64,
        sha256: Option<[u8; 32]>,
    ) -> Result<()> {
        let metadata = if let Some(digest) = sha256 {
            crate::encapsulation::checksum_text(
                ctb_utilities::format_id::DC_SHA256,
                &digest,
            )?
        } else {
            DcString::new()
        };
        writer.write_all(&DC_203_BYTES)?;
        writer.write_all(&[TYPE_BINARY_METADATA])?;
        let size_u128 = u128::from(size);
        writer.write_all(&size_u128.to_be_bytes())?;
        writer.write_all(&u128::try_from(metadata.len())?.to_be_bytes())?;
        writer.write_all(metadata.as_bytes())?;
        let mut buf = [0u8; 64 * 1024];
        let mut remaining = size;
        let mut hasher = Sha256::new();
        while remaining > 0 {
            let buf_cap =
                u64::try_from(buf.len()).context("65536 fits into u64")?;
            let to_read_u64 = remaining.min(buf_cap);
            let to_read = usize::try_from(to_read_u64)
                .context("at most 65536 bytes fits in usize")?;
            let Some(buf_slice) = buf.get_mut(..to_read) else {
                bail!("Buffer slice out of range");
            };
            let n = reader.read(buf_slice)?;
            if n == 0 {
                bail!(
                    "Unexpected EOF writing binary payload to stream: expected {remaining} more bytes"
                );
            }
            let Some(read_slice) = buf.get(..n) else {
                bail!("Read slice out of range");
            };
            if sha256.is_some() {
                hasher.update(read_slice);
            }
            writer.write_all(read_slice)?;
            let n_u64 = u64::try_from(n).context("n fits in u64")?;
            remaining = remaining.saturating_sub(n_u64);
        }
        if let Some(expected) = sha256 {
            ensure!(
                hasher.finalize().as_slice() == expected.as_slice(),
                "Streamed binary payload SHA-256 checksum mismatch"
            );
        }
        Ok(())
    }

    /// Appends a `DcMixed` segment.
    ///
    /// # Errors
    /// Returns an error for invalid type-2 metadata or checksum.
    pub fn push_chunk(&mut self, chunk: &DcMixed<'_>) -> Result<()> {
        match chunk {
            DcMixed::Text(text) => self.try_push_dc_str(text)?,
            DcMixed::BinaryWithMetadata { data, metadata } => {
                self.push_binary_with_metadata(data, metadata)?;
            }
            DcMixed::Binary {
                data,
                sha256: Some(sha),
            } => {
                if let Some(err) = &self.ambiguous_error {
                    return Err(err.clone().into());
                }
                let frame_offset = self.inner.len();
                self.ensure_tail_state()?
                    .advance_binary_frame(frame_offset)?;
                let len_u64 = u64::try_from(data.len())?;
                self.write_encapsulation_header(
                    TYPE_BINARY_SHA256,
                    len_u64,
                    Some(*sha),
                );
                self.inner.extend_from_slice(data);
            }
            DcMixed::Binary { data, sha256: None } => {
                self.try_push_binary(data)?;
            }
        }
        Ok(())
    }

    /// Shortens the `DcMstring` to `new_len` bytes.
    ///
    /// Must not shorten past the 21-byte header.
    pub fn truncate(&mut self, new_len: usize) {
        let min_len = DCMM_HEADER_LEN;
        if new_len >= min_len && new_len <= self.inner.len() {
            if new_len < self.inner.len() {
                self.inner.truncate(new_len);
                self.tail_state = None;
                if let Some(DcMixedError::AmbiguousEncapsulationFraming {
                    offset,
                    ..
                }) = &self.ambiguous_error
                    && new_len <= offset.saturating_add(DC_203_BYTES.len())
                {
                    self.ambiguous_error = None;
                }
            }
        }
    }

    /// Clears the body of the document, resetting to an empty document with the 21-byte header.
    pub fn clear(&mut self) {
        self.inner.truncate(DCMM_HEADER_LEN);
        self.tail_state = Some(DcMixedTailState::Normal);
        self.ambiguous_error = None;
    }

    /// Reserves capacity for at least `additional` more bytes.
    pub fn reserve(&mut self, additional: usize) {
        self.inner.reserve(additional);
    }

    /// Returns the total number of bytes this buffer can hold without reallocating.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    fn write_encapsulation_header(
        &mut self,
        type_byte: u8,
        size: u64,
        sha256: Option<[u8; 32]>,
    ) {
        self.inner.extend_from_slice(&DC_203_BYTES);
        self.inner.push(type_byte);
        let size_u128 = u128::from(size);
        self.inner.extend_from_slice(&size_u128.to_be_bytes());
        if let Some(hash) = sha256 {
            self.inner.extend_from_slice(&hash);
        }
    }
}

impl Deref for DcMstring {
    type Target = DcMstr;

    #[inline]
    fn deref(&self) -> &Self::Target {
        #[expect(
            unsafe_code,
            reason = "DcMstring inner bytes are guaranteed to be valid DcMixed format"
        )]
        // Safety: DcMstring inner bytes are valid DcMixed data.
        unsafe {
            DcMstr::from_bytes_unchecked(&self.inner)
        }
    }
}

impl DerefMut for DcMstring {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        #[expect(
            unsafe_code,
            reason = "DcMstring inner bytes are guaranteed to be valid DcMixed format"
        )]
        // Safety: DcMstring inner bytes are valid DcMixed data.
        unsafe {
            DcMstr::from_bytes_unchecked_mut(&mut self.inner)
        }
    }
}

impl Borrow<DcMstr> for DcMstring {
    #[inline]
    fn borrow(&self) -> &DcMstr {
        self
    }
}

impl AsRef<DcMstr> for DcMstring {
    #[inline]
    fn as_ref(&self) -> &DcMstr {
        self
    }
}

impl AsRef<[u8]> for DcMstring {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        &self.inner
    }
}

impl From<&str> for DcMstring {
    #[inline]
    fn from(s: &str) -> Self {
        let mut mst =
            Self::with_capacity(DCMM_HEADER_LEN.saturating_add(s.len()));
        mst.push_str(s);
        mst
    }
}

impl From<String> for DcMstring {
    #[inline]
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}

impl From<&DcStr> for DcMstring {
    #[inline]
    fn from(s: &DcStr) -> Self {
        let mut mst =
            Self::with_capacity(DCMM_HEADER_LEN.saturating_add(s.len()));
        mst.push_dc_str(s);
        mst
    }
}

impl From<DcString> for DcMstring {
    #[inline]
    fn from(s: DcString) -> Self {
        let dc_str: &DcStr = s.as_ref();
        Self::from(dc_str)
    }
}

impl From<&DcMstr> for DcMstring {
    #[inline]
    fn from(s: &DcMstr) -> Self {
        s.to_owned()
    }
}

impl From<&DcMstring> for DcMstring {
    #[inline]
    fn from(s: &DcMstring) -> Self {
        s.clone()
    }
}

impl FromIterator<DcChar> for DcMstring {
    fn from_iter<I: IntoIterator<Item = DcChar>>(iter: I) -> Self {
        let mut mst = Self::new();
        for ch in iter {
            mst.push_char(ch);
        }
        mst
    }
}

impl FromIterator<char> for DcMstring {
    fn from_iter<I: IntoIterator<Item = char>>(iter: I) -> Self {
        let mut mst = Self::new();
        for ch in iter {
            mst.push_char(ch);
        }
        mst
    }
}

impl Extend<DcChar> for DcMstring {
    fn extend<I: IntoIterator<Item = DcChar>>(&mut self, iter: I) {
        for ch in iter {
            self.push_char(ch);
        }
    }
}

impl Extend<char> for DcMstring {
    fn extend<I: IntoIterator<Item = char>>(&mut self, iter: I) {
        for ch in iter {
            self.push_char(ch);
        }
    }
}

impl PartialEq<str> for DcMstring {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.as_mstr() == other
    }
}

impl PartialEq<&str> for DcMstring {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_mstr() == *other
    }
}

impl PartialEq<String> for DcMstring {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.as_mstr() == other.as_str()
    }
}

impl PartialEq<DcStr> for DcMstring {
    #[inline]
    fn eq(&self, other: &DcStr) -> bool {
        self.as_mstr() == other
    }
}

impl PartialEq<&DcStr> for DcMstring {
    #[inline]
    fn eq(&self, other: &&DcStr) -> bool {
        self.as_mstr() == *other
    }
}

impl PartialEq<DcString> for DcMstring {
    #[inline]
    fn eq(&self, other: &DcString) -> bool {
        self.as_mstr() == &**other
    }
}

impl PartialEq<DcMstr> for DcMstring {
    #[inline]
    fn eq(&self, other: &DcMstr) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<&DcMstr> for DcMstring {
    #[inline]
    fn eq(&self, other: &&DcMstr) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl fmt::Display for DcMstring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&**self, f)
    }
}

impl fmt::Debug for DcMstring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DcMstring(\"{self}\")")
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
    use ctb_formats_dcdata::dc_char::DcCharExt;


    #[crate::ctb_test]
    fn test_dc_203_bytes_constant() {
        let encoded = DC_START_ENCAPSULATION_BINARY.encode();
        assert_eq!(encoded, DC_203_BYTES.to_vec());
    }

    #[crate::ctb_test]
    fn test_empty_dcmst() {
        let mst = DcMstring::new();
        assert_eq!(mst.len(), 21);
        assert!(mst.is_empty());
        assert_eq!(mst.header(), &mst.as_bytes()[..21]);
        assert_eq!(mst.payload_len(), 0);
        assert_eq!(mst.payload_bytes(), b"");
        assert_eq!(mst.chunks().count(), 0);

        // Validation of empty DcMstring succeeds
        validate_dcmst(mst.as_bytes()).unwrap();
    }


    #[crate::ctb_test]
    fn test_push_and_chunks_mixed() {
        let mut mst = DcMstring::new();
        mst.push_str("ArchiveHeader\n");
        let payload1 = b"Hello, direct binary payload!";
        mst.push_binary(payload1);
        mst.push_str("\nSeparator\n");
        let payload2 = b"Checksummed binary content!";
        mst.push_binary_with_sha256(payload2).unwrap();

        validate_dcmst(mst.as_bytes()).unwrap();

        let chunks: Vec<DcMixed<'_>> = mst.chunks().collect();
        assert_eq!(chunks.len(), 4);

        assert_eq!(chunks[0].as_text().unwrap(), "ArchiveHeader\n");
        assert_eq!(chunks[1].as_binary(), Some(payload1.as_slice()));
        assert_eq!(chunks[1].sha256(), None);
        assert!(chunks[1].verify_checksum());

        assert_eq!(chunks[2].as_text().unwrap(), "\nSeparator\n");
        assert_eq!(chunks[3].as_binary(), Some(payload2.as_slice()));
        let DcMixed::BinaryWithMetadata { metadata, .. } = &chunks[3] else {
            panic!("Expected metadata-bearing binary chunk");
        };
        assert!(
            crate::encapsulation::parse_metadata(metadata)
                .unwrap()
                .checksum
                .is_some()
        );
        assert!(chunks[3].verify_checksum());
    }


    #[crate::ctb_test]
    fn test_round_trip_conversion_with_dc_string() {
        let mut original_mst = DcMstring::new();
        original_mst.push_str("File: test.bin\nSize: 12\n");
        let bin_data = b"Binary 12345";
        original_mst.push_binary(bin_data);
        original_mst.push_str("\nFooter");

        // Convert DcMstring -> DcString (encodes binary as base64 between Dc 203 and Dc 204)
        let dc_string = original_mst.to_dc_string().unwrap();

        // Convert DcString -> DcMstring (decodes base64 back to direct binary)
        let round_tripped = DcMstring::from_dc_string(&dc_string).unwrap();

        let chunks: Vec<DcMixed<'_>> = round_tripped.chunks().collect();
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].as_text().unwrap(), "File: test.bin\nSize: 12\n");
        assert_eq!(chunks[1].as_binary(), Some(bin_data.as_slice()));
        assert_eq!(chunks[2].as_text().unwrap(), "\nFooter");
    }

    #[crate::ctb_test]
    fn test_large_archive_payload_efficiency() {
        let mut mst = DcMstring::new();
        mst.push_str("FILE archive.tar\n");
        // 1 MB binary payload
        let large_payload = vec![0x42u8; 1024 * 1024];
        mst.push_binary_with_sha256(&large_payload).unwrap();

        let DcMixed::BinaryWithMetadata { metadata, .. } =
            mst.chunks().nth(1).unwrap()
        else {
            panic!("Expected metadata-bearing binary chunk");
        };
        assert_eq!(
            mst.len(),
            21 + "FILE archive.tar\n".len()
                + DC_203_BYTES.len()
                + 1
                + 16
                + 16
                + metadata.len()
                + (1024 * 1024)
        );

        let slice = DcMstr::from_bytes(mst.as_bytes()).unwrap();
        let chunks: Vec<DcMixed<'_>> = slice.chunks().collect();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[1].as_binary().unwrap().len(), 1024 * 1024);
        assert!(chunks[1].verify_checksum());
    }

    #[crate::ctb_test]
    fn test_mutation_clear_and_truncate() {
        let mut mst = DcMstring::new();
        mst.push_str("Sample text");
        let mark = mst.len();
        mst.push_binary(b"payload");

        mst.truncate(mark);
        assert_eq!(mst.payload_bytes(), b"Sample text");

        mst.clear();
        assert!(mst.is_empty());
        assert_eq!(mst.len(), 21);
    }
}
