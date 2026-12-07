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

/// Magic header bytes for the `DcMixed` format (`DcMM\0`).
pub const DCMM_MAGIC: [u8; 5] = [b'D', b'c', b'M', b'M', 0];

/// Binary equivalent of `DcMixed2` format UUID `b0327a84-b745-492c-b39d-77c2827e3a6f`.
pub const DCMM_UUID: [u8; 16] = [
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

/// Type byte indicating direct binary encapsulation (unchecksummed).
pub const TYPE_BINARY: u8 = 0;

/// Direct binary payload with a length-delimited DcTF metadata block.
pub const TYPE_BINARY_METADATA: u8 = 2;

/// Type byte indicating direct binary encapsulation with a 32-byte SHA-256
/// checksum.
pub const TYPE_BINARY_SHA256: u8 = 3;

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
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DcMstring {
    pub(crate) inner: Vec<u8>,
}

impl Default for DcMstring {
    fn default() -> Self {
        Self::new()
    }
}

impl DcMstring {
    /// Appends through the same encoder used for direct streaming output.
    pub fn writer(&mut self) -> crate::DcWriter<'_> {
        crate::DcWriter::new(&mut self.inner)
    }

    /// Creates a new, empty `DcMstring` initialized with the standard 21-byte header.
    #[must_use]
    pub fn new() -> Self {
        let mut inner = Vec::with_capacity(DCMM_HEADER_LEN);
        inner.extend_from_slice(&DCMM_MAGIC);
        inner.extend_from_slice(&DCMM_UUID);
        Self { inner }
    }

    /// Creates an empty `DcMstring` with pre-allocated capacity in bytes.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(DCMM_HEADER_LEN);
        let mut inner = Vec::with_capacity(cap);
        inner.extend_from_slice(&DCMM_MAGIC);
        inner.extend_from_slice(&DCMM_UUID);
        Self { inner }
    }

    /// Validates an owned `Vec<u8>` as `DcMixed` and wraps it in `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the bytes do not conform to the `DcMixed` specification.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, DcMixedError> {
        validate_dcmst(&bytes)?;
        Ok(Self { inner: bytes })
    }

    /// Validates an owned `Vec<u8>` as `DcMixed` using `policy` and wraps it in `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the bytes do not conform to the `DcMixed` specification.
    pub fn from_bytes_with_policy(
        bytes: Vec<u8>,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<Self, DcMixedError> {
        let _ = DcMstr::from_bytes_with_policy(&bytes, policy)?;
        Ok(Self { inner: bytes })
    }

    /// Validates a borrowed `&[u8]` as `DcMixed` and creates an owned `DcMstring`.
    ///
    /// # Errors
    /// Returns `DcMixedError` if the slice does not conform to the `DcMixed` specification.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, DcMixedError> {
        validate_dcmst(bytes)?;
        Ok(Self {
            inner: bytes.to_vec(),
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
        let _ = DcMstr::from_bytes_with_policy(bytes, policy)?;
        Ok(Self {
            inner: bytes.to_vec(),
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
        Self { inner: bytes }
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
                mst.push_char(ch);
                offset = offset.saturating_add(char_len);
                continue;
            }
            if ch.fills_role_with(DcRole::Escape, resolver) {
                escaped = true;
                mst.push_char(ch);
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
                    mst.push_char(ch);
                    offset = offset.saturating_add(char_len);
                }
            } else {
                mst.push_char(ch);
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

    /// Appends a standard UTF-8 string slice as text.
    pub fn push_str(&mut self, s: &str) {
        self.inner.extend_from_slice(s.as_bytes());
    }

    /// Appends a `DcStr` slice as text.
    pub fn push_dc_str(&mut self, s: &DcStr) {
        self.inner.extend_from_slice(s.as_bytes());
    }

    /// Appends a single character (`DcChar` or `char`) as text.
    pub fn push_char(&mut self, ch: impl Into<DcChar>) {
        let dc = ch.into();
        let mut buf = [0u8; 24];
        let n = encode_dctf_buf(&mut buf, dc.0);
        if let Some(slice) = buf.get(..n) {
            self.inner.extend_from_slice(slice);
        }
    }

    /// Appends a type-2 binary payload with an empty metadata block.
    pub fn push_binary(&mut self, data: &[u8]) {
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
        let start = self.inner.len();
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
            DcMixed::Text(text) => self.push_dc_str(text),
            DcMixed::BinaryWithMetadata { data, metadata } => {
                self.push_binary_with_metadata(data, metadata)?;
            }
            DcMixed::Binary {
                data,
                sha256: Some(sha),
            } => {
                let len_u64 = u64::try_from(data.len())?;
                self.write_encapsulation_header(
                    TYPE_BINARY_SHA256,
                    len_u64,
                    Some(*sha),
                );
                self.inner.extend_from_slice(data);
            }
            DcMixed::Binary { data, sha256: None } => {
                self.push_binary(data);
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
            self.inner.truncate(new_len);
        }
    }

    /// Clears the body of the document, resetting to an empty document with the 21-byte header.
    pub fn clear(&mut self) {
        self.inner.truncate(DCMM_HEADER_LEN);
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

/// Returns true if `slice` starts with a raw `DcMixed2` binary encapsulation header
/// (`DC_203_BYTES` followed by a valid binary encapsulation type byte `0`, `2`, or `3`).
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
    let dc203_bytes: &[u8] = if is_v1 {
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
    if first_byte < 0xF4 {
        return false;
    }
    let decoded = if is_v1 {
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
    if matches!(type_byte, 1 | 4) {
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

/// Validates that `bytes` contains valid `DcMixed` format data.
///
/// # Errors
/// Returns `DcMixedError` describing the first encountered validation error.
pub fn validate_dcmst(bytes: &[u8]) -> Result<(), DcMixedError> {
    validate_dcmst_with_policy(bytes, &crate::DcProjectionPolicy::strict())
}

fn validate_dcmst_with_policy(
    bytes: &[u8],
    policy: &crate::DcProjectionPolicy,
) -> Result<(), DcMixedError> {
    validate_header(bytes)?;
    let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();

    let mut offset = DCMM_HEADER_LEN;
    let mut escaped = false;
    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };
        if !escaped
            && slice.starts_with(&DC_203_BYTES)
            && !is_non_encapsulating_dc203_at(slice, false, resolver.as_ref())
        {
            offset = validate_encapsulation_region(bytes, offset, policy)?;
            escaped = false;
        } else {
            let Some((val, char_len)) = decode_dctf_buf(slice) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset,
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_dctf_error_len(slice),
                    },
                });
            };
            escaped = !escaped
                && DcChar(val)
                    .fills_role_with(DcRole::Escape, resolver.as_ref());
            offset = offset.saturating_add(char_len);
        }
    }

    Ok(())
}

/// Slice alias for consistency.
pub type DcMstSlice = DcMstr;

/// Decodes in-memory `.dcmm` bytes (`DcMixed2` or legacy `DcMixed1`) into a `DcMstring`.
#[must_use]
pub fn dcmm_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    dcmm_to_dcmstring_with_options(bytes, &DcmmStreamOptions::default())
}

/// Decodes in-memory `.dcmm` bytes (`DcMixed2` or legacy `DcMixed1`) into a `DcMstring`
/// with explicit strict or permissive (`best_effort`) options.
pub fn dcmm_to_dcmstring_with_options(
    bytes: &[u8],
    options: &DcmmStreamOptions,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if !options.best_effort {
        if bytes.len() >= DCMM_HEADER_LEN
            && bytes.get(..5) == Some(DCMM_MAGIC.as_slice())
            && bytes.get(5..21) == Some(DCMM_UUID_V1.as_slice())
        {
            return dcmm1_to_dcmstring(bytes);
        }
        return dcmm2_to_dcmstring(bytes);
    }
    decode_dcmm_slice_best_effort(bytes, false)
}

/// Decodes in-memory `DcMixed2` (`.dcmm`) bytes into a `DcMstring`.
pub fn dcmm2_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let doc = DcMstring::from_slice(bytes).context(
        "Input bytes do not conform to valid DcMixed2 (.dcmm) format",
    )?;
    Ok((doc, ctb_formats_utilities::FormatLog::default()))
}

/// Decodes in-memory `DcMixed2` (`.dcmm`) bytes into a `DcMstring` with explicit
/// strict or permissive (`best_effort`) options.
pub fn dcmm2_to_dcmstring_with_options(
    bytes: &[u8],
    options: &DcmmStreamOptions,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if !options.best_effort {
        return dcmm2_to_dcmstring(bytes);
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
    let mut is_v1 = default_v1;
    let mut offset = 0usize;
    let mut had_valid_initial_header = false;

    if bytes.len() >= DCMM_HEADER_LEN
        && bytes.get(..5) == Some(DCMM_MAGIC.as_slice())
    {
        if bytes.get(5..21) == Some(DCMM_UUID.as_slice()) {
            if default_v1 {
                log.warn("Expected DcMixed1 UUID at offset 5, found DcMixed2 UUID; decoding as DcMixed2");
            }
            is_v1 = false;
            had_valid_initial_header = true;
        } else if bytes.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
            is_v1 = true;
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
            if slice.get(5..21) == Some(DCMM_UUID.as_slice()) {
                log.warn(&format!(
                    "Found embedded DcMixed2 header at offset {offset}; aligning stream"
                ));
                is_v1 = false;
                escaped = false;
                offset = offset.saturating_add(DCMM_HEADER_LEN);
                continue;
            } else if slice.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
                log.warn(&format!(
                    "Found embedded DcMixed1 header at offset {offset}; aligning stream"
                ));
                is_v1 = true;
                escaped = false;
                offset = offset.saturating_add(DCMM_HEADER_LEN);
                continue;
            }
        }

        let dc203_bytes: &[u8] = if is_v1 {
            &DC_203_BYTES_V1
        } else {
            &DC_203_BYTES
        };

        if !escaped
            && slice.starts_with(dc203_bytes)
            && !is_non_encapsulating_dc203_at(slice, is_v1, resolver.as_ref())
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

            let effective_type = if matches!(type_byte, 1 | 4) {
                log.warn(&format!(
                    "Unsupported legacy encapsulation type {type_byte} at offset {after_dc203}; treating as binary"
                ));
                if type_byte == 4 {
                    TYPE_BINARY_SHA256
                } else {
                    TYPE_BINARY
                }
            } else if matches!(
                type_byte,
                TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256
            ) {
                type_byte
            } else {
                log.warn(&format!(
                    "Invalid encapsulation type byte {type_byte} at offset {after_dc203}; substituting replacement character"
                ));
                mst.push_char(DcChar::from('\u{FFFD}'));
                offset = after_dc203;
                continue;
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

/// Encodes a `DcMstring` into `DcMixed2` (`.dcmm`) bytes.
pub fn dcmstring_to_dcmm(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    dcmstring_to_dcmm2(doc)
}

/// Encodes a `DcMstring` into `DcMixed2` (`.dcmm`) bytes.
pub fn dcmstring_to_dcmm2(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    Ok((
        doc.as_bytes().to_vec(),
        ctb_formats_utilities::FormatLog::default(),
    ))
}

struct SectionHashers {
    pairs: Vec<(
        SupportedHashFormat,
        ctb_formats_checksum::StreamingHasher,
        ctb_formats_checksum::StreamingHasher,
    )>,
}

impl SectionHashers {
    fn new() -> Self {
        let mut pairs =
            Vec::with_capacity(SupportedHashFormat::ALL_FORMAT_IDS.len());
        for &fmt_id in SupportedHashFormat::ALL_FORMAT_IDS {
            if let Some(algo) = SupportedHashFormat::from_format_id(fmt_id) {
                pairs.push((
                    algo,
                    ctb_formats_checksum::StreamingHasher::new(algo),
                    ctb_formats_checksum::StreamingHasher::new(algo),
                ));
            }
        }
        Self { pairs }
    }

    fn update(&mut self, src_bytes: &[u8], dst_bytes: &[u8]) {
        for (_algo, src_h, dst_h) in &mut self.pairs {
            src_h.update(src_bytes);
            dst_h.update(dst_bytes);
        }
    }

    fn finalize_algorithm(
        self,
        algorithm: SupportedHashFormat,
    ) -> Result<(Vec<u8>, Vec<u8>)> {
        for (algo, src_h, dst_h) in self.pairs {
            if algo == algorithm {
                return Ok((src_h.finalize(), dst_h.finalize()));
            }
        }
        bail!("Section checksum algorithm {algorithm:?} is not initialized")
    }
}

struct SectionContainerFrame {
    closer: DcChar,
    is_opaque_to_inner_openers: bool,
    section_hashers: Option<SectionHashers>,
}

struct ClosedChecksummedSection {
    hashers: SectionHashers,
    saw_digest_tag: bool,
}

impl ClosedChecksummedSection {
    fn recompute_typed_digest(
        self,
        meta_dcstring: &DcStr,
        payload: &[u8],
        src_offset: usize,
        resolver: &ctb_formats_dcdata::syntax::DatasetRuleResolver,
    ) -> Result<Vec<u8>> {
        let strict = crate::DcProjectionPolicy::strict();
        let parsed =
            crate::encapsulation::parse_metadata_with_policy_and_resolver(
                meta_dcstring,
                &strict,
                resolver,
            )?;
        ensure!(
            parsed.checksum.is_none(),
            "Nested checksum metadata on section digest is not supported"
        );
        let data_type = parsed
            .data_type
            .context("Section digest requires a hash type header")?;
        let Some(algorithm) =
            crate::encapsulation::ChecksumSpec::algorithm_for_digest_with_resolver(
                data_type,
                u64::try_from(payload.len())?,
                &strict,
                resolver,
            )?
        else {
            bail!("Section checksum algorithm is unsupported");
        };
        let (actual_src_digest, dst_digest) =
            self.hashers.finalize_algorithm(algorithm)?;
        ensure!(
            actual_src_digest.as_slice() == payload,
            "Section checksum mismatch at offset {src_offset}"
        );
        Ok(dst_digest)
    }

    fn recompute_untyped_sha256_digest(
        self,
        payload: &[u8],
        src_offset: usize,
    ) -> Result<[u8; 32]> {
        ensure!(
            payload.len() == 32,
            "Untyped section digest at offset {src_offset} must be 32-byte SHA-256"
        );
        let (actual_src, dst_digest) = self
            .hashers
            .finalize_algorithm(SupportedHashFormat::Sha256)?;
        ensure!(
            actual_src.as_slice() == payload,
            "Section checksum mismatch at offset {src_offset}"
        );
        let mut out = [0_u8; 32];
        out.copy_from_slice(&dst_digest);
        Ok(out)
    }
}

struct ChecksumSectionTracker {
    resolver: std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>,
    escaped: bool,
    stack: Vec<SectionContainerFrame>,
    awaiting_digest: Option<ClosedChecksummedSection>,
}

impl ChecksumSectionTracker {
    fn new() -> Self {
        Self {
            resolver: ctb_formats_dcdata::syntax::default_syntax_resolver()
                .clone(),
            escaped: false,
            stack: Vec::new(),
            awaiting_digest: None,
        }
    }

    fn has_active_section(&self) -> bool {
        self.stack.iter().any(|f| f.section_hashers.is_some())
    }

    fn update_active_sections(&mut self, src_bytes: &[u8], dst_bytes: &[u8]) {
        for frame in &mut self.stack {
            if let Some(hashers) = &mut frame.section_hashers {
                hashers.update(src_bytes, dst_bytes);
            }
        }
    }

    fn on_char(
        &mut self,
        ch: DcChar,
        src_char_bytes: &[u8],
        dst_char_bytes: &[u8],
        src_start: usize,
    ) -> Result<()> {
        use ctb_formats_dcdata::dc_char::DcCharExt;
        use ctb_formats_dcdata::syntax::{
            CharTarget, DcRole, SyntaxRuleResolver,
        };

        if let Some(closed) = &mut self.awaiting_digest {
            if !closed.saw_digest_tag {
                if !self.escaped
                    && ch.fills_role_with(
                        DcRole::SectionDigest,
                        self.resolver.as_ref(),
                    )
                {
                    closed.saw_digest_tag = true;
                    self.update_active_sections(src_char_bytes, dst_char_bytes);
                    return Ok(());
                }
                bail!(
                    "Expected Dc 545 (SectionDigest) after Dc 544 (EndChecksummedSection) at offset {src_start}"
                );
            }
            bail!(
                "Expected binary [checksum] after Dc 545 (SectionDigest) at offset {src_start}"
            );
        }

        if self.escaped {
            self.escaped = false;
            self.update_active_sections(src_char_bytes, dst_char_bytes);
            return Ok(());
        }

        if ch.fills_role_with(DcRole::Escape, self.resolver.as_ref())
            || ch.fills_role_with(
                DcRole::QuoteFollowingDcAsAtom,
                self.resolver.as_ref(),
            )
        {
            self.escaped = true;
            self.update_active_sections(src_char_bytes, dst_char_bytes);
            return Ok(());
        }

        if self
            .stack
            .last()
            .is_some_and(|f| f.is_opaque_to_inner_openers)
        {
            if self.stack.last().is_some_and(|top| {
                top.closer == ch
                    || self
                        .resolver
                        .is_equivalent_to(ch.to_u128(), top.closer.to_u128())
            }) {
                self.stack.pop();
            }
            self.update_active_sections(src_char_bytes, dst_char_bytes);
            return Ok(());
        }

        if self.stack.last().is_some_and(|top| {
            top.closer == ch
                || self
                    .resolver
                    .is_equivalent_to(ch.to_u128(), top.closer.to_u128())
        }) {
            if let Some(popped) = self.stack.pop() {
                self.update_active_sections(src_char_bytes, dst_char_bytes);
                if let Some(hashers) = popped.section_hashers {
                    self.awaiting_digest = Some(ClosedChecksummedSection {
                        hashers,
                        saw_digest_tag: false,
                    });
                }
            }
            return Ok(());
        }

        if self.stack.iter().any(|f| {
            f.closer == ch
                || self
                    .resolver
                    .is_equivalent_to(ch.to_u128(), f.closer.to_u128())
        }) {
            bail!(
                "Unclosed inner container before closer {ch:?} at offset {src_start}"
            );
        }

        self.update_active_sections(src_char_bytes, dst_char_bytes);

        if !ch.fills_role_with(
            DcRole::StartEncapsulationBinary,
            self.resolver.as_ref(),
        ) && let Some(target) = CharTarget::from_u128(ch.to_u128())
        {
            if let Some(inner_closer) = self.resolver.closer_for_opener(&target)
            {
                let is_opaque_to_inner_openers = ch.fills_role_with(
                    DcRole::BeginNumber,
                    self.resolver.as_ref(),
                ) || ch.fills_role_with(
                    DcRole::BeginGraphNodeDefinition,
                    self.resolver.as_ref(),
                );
                let section_hashers = if ch.fills_role_with(
                    DcRole::BeginChecksummedSection,
                    self.resolver.as_ref(),
                ) {
                    Some(SectionHashers::new())
                } else {
                    None
                };
                self.stack.push(SectionContainerFrame {
                    closer: DcChar::from_u128(inner_closer),
                    is_opaque_to_inner_openers,
                    section_hashers,
                });
            }
        }

        Ok(())
    }

    fn on_binary_chunk(
        &mut self,
        src_offset: usize,
    ) -> Result<Option<ClosedChecksummedSection>> {
        self.escaped = false;
        if let Some(closed) = self.awaiting_digest.take() {
            ensure!(
                closed.saw_digest_tag,
                "Expected Dc 545 (SectionDigest) after Dc 544 (EndChecksummedSection) at offset {src_offset}"
            );
            return Ok(Some(closed));
        }
        Ok(None)
    }

    fn finish(&self) -> Result<()> {
        if self.awaiting_digest.is_some() {
            bail!(
                "Missing Dc 545 (SectionDigest) or [checksum] after Dc 544 (EndChecksummedSection)"
            );
        }
        if self.has_active_section() {
            bail!(
                "Unclosed Dc 543 (BeginChecksummedSection) at end of document"
            );
        }
        Ok(())
    }
}

/// Decodes legacy `DcMixed1` (`.dcmm` v1, using `DcUtf`) bytes into a `DcMstring` (`DcMixed2`).
pub fn dcmm1_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if bytes.len() < DCMM_HEADER_LEN {
        return Err(DcMixedError::TooShort { len: bytes.len() }.into());
    }
    let Some(magic_slice) = bytes.get(..5) else {
        return Err(DcMixedError::TooShort { len: bytes.len() }.into());
    };
    if magic_slice != DCMM_MAGIC {
        let mut found = [0u8; 5];
        found.copy_from_slice(magic_slice);
        return Err(DcMixedError::InvalidMagic { found }.into());
    }
    let Some(uuid_slice) = bytes.get(5..21) else {
        return Err(DcMixedError::TooShort { len: bytes.len() }.into());
    };
    if uuid_slice != DCMM_UUID_V1 {
        let mut found = [0u8; 16];
        found.copy_from_slice(uuid_slice);
        return Err(DcMixedError::InvalidUuid { found }.into());
    }

    let mut mst = DcMstring::with_capacity(bytes.len());
    let mut tracker = ChecksumSectionTracker::new();
    let mut offset = DCMM_HEADER_LEN;
    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };
        if !tracker.escaped
            && slice.starts_with(&DC_203_BYTES_V1)
            && !is_non_encapsulating_dc203_at(
                slice,
                true,
                tracker.resolver.as_ref(),
            )
        {
            let closed_section = tracker.on_binary_chunk(offset)?;
            let after_dc203 = offset.saturating_add(DC_203_BYTES_V1.len());
            let Some(&type_byte) = bytes.get(after_dc203) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES_V1.len().saturating_add(1),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            if matches!(type_byte, 1 | 4) {
                return Err(DcMixedError::UnsupportedLegacyType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            if !matches!(
                type_byte,
                TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256
            ) {
                return Err(DcMixedError::InvalidEncapsulationType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            let size_start = after_dc203.saturating_add(1);
            let size_end = size_start.saturating_add(16);
            let Some(size_bytes) = bytes.get(size_start..size_end) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES_V1.len().saturating_add(17),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(size_usize) = usize::try_from(size_u128) else {
                return Err(DcMixedError::SizeOverflow {
                    offset,
                    size: size_u128,
                }
                .into());
            };
            match type_byte {
                TYPE_BINARY => {
                    let payload_end = size_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(size_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = mst.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        mst.push_chunk(&DcMixed::Binary {
                            data: &new_digest,
                            sha256: None,
                        })?;
                    } else {
                        mst.push_chunk(&DcMixed::Binary {
                            data: payload,
                            sha256: None,
                        })?;
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            mst.as_bytes().get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_METADATA => {
                    let meta_len_end =
                        size_end.checked_add(16).ok_or_else(|| {
                            DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata length overflow".to_owned(),
                            }
                        })?;
                    let Some(meta_len_bytes) =
                        bytes.get(size_end..meta_len_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata length".to_owned(),
                        }
                        .into());
                    };
                    let mut meta_len_buf = [0u8; 16];
                    meta_len_buf.copy_from_slice(meta_len_bytes);
                    let meta_len =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                            .map_err(|_| DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            })?;
                    let meta_end = meta_len_end
                        .checked_add(meta_len)
                        .ok_or_else(|| DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Metadata length overflow".to_owned(),
                        })?;
                    let Some(meta_dcutf) = bytes.get(meta_len_end..meta_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata".to_owned(),
                        }
                        .into());
                    };
                    let meta_dcstring = DcString::from_dcutf(
                        meta_dcutf.to_vec(),
                    )
                    .map_err(|source| DcMixedError::InvalidUtf8e128 {
                        offset: meta_len_end
                            .saturating_add(source.valid_up_to()),
                        source,
                    })?;
                    let payload_end = meta_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(meta_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = mst.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed.recompute_typed_digest(
                            &meta_dcstring,
                            payload,
                            offset,
                            tracker.resolver.as_ref(),
                        )?;
                        mst.push_binary_with_metadata(
                            &new_digest,
                            &meta_dcstring,
                        )
                        .map_err(|err| {
                            DcMixedError::InvalidMetadata {
                                offset,
                                message: format!("{err:#}"),
                            }
                        })?;
                    } else {
                        mst.push_binary_with_metadata(payload, &meta_dcstring)
                            .map_err(|err| DcMixedError::InvalidMetadata {
                                offset,
                                message: format!("{err:#}"),
                            })?;
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            mst.as_bytes().get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_SHA256 => {
                    let sha_end = size_end.saturating_add(32);
                    let Some(sha_slice) = bytes.get(size_end..sha_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: sha_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let mut expected_sha = [0u8; 32];
                    expected_sha.copy_from_slice(sha_slice);
                    let payload_end = sha_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(sha_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let actual = Sha256::digest(payload);
                    if actual.as_slice() != expected_sha.as_slice() {
                        let mut actual_arr = [0u8; 32];
                        actual_arr.copy_from_slice(actual.as_slice());
                        return Err(DcMixedError::ChecksumMismatch {
                            offset,
                            expected: expected_sha,
                            actual: actual_arr,
                        }
                        .into());
                    }
                    let dst_encap_start = mst.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        let new_sha_digest = Sha256::digest(new_digest);
                        let mut new_sha = [0_u8; 32];
                        new_sha.copy_from_slice(new_sha_digest.as_slice());
                        mst.push_chunk(&DcMixed::Binary {
                            data: &new_digest,
                            sha256: Some(new_sha),
                        })?;
                    } else {
                        mst.push_chunk(&DcMixed::Binary {
                            data: payload,
                            sha256: Some(expected_sha),
                        })?;
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            mst.as_bytes().get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                _ => {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: after_dc203,
                        type_byte,
                    }
                    .into());
                }
            }
        } else {
            let Some((val, char_len)) = decode_utf_8e_128_buf(slice) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset,
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_utf_8e_128_error_len(slice),
                    },
                }
                .into());
            };
            let dst_start = mst.len();
            let ch = DcChar(val);
            mst.push_char(ch);
            let dst_end = mst.len();
            let next_offset = offset.saturating_add(char_len);
            if let (Some(src_char), Some(dst_char)) = (
                bytes.get(offset..next_offset),
                mst.as_bytes().get(dst_start..dst_end),
            ) {
                tracker.on_char(ch, src_char, dst_char, offset)?;
            }
            offset = next_offset;
        }
    }
    tracker.finish()?;

    Ok((mst, ctb_formats_utilities::FormatLog::default()))
}

/// Encodes a `DcMstring` into legacy `DcMixed1` (`.dcmm` v1, using `DcUtf`) bytes.
pub fn dcmstring_to_dcmm1(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let bytes = doc.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&DCMM_MAGIC);
    out.extend_from_slice(&DCMM_UUID_V1);

    let mut tracker = ChecksumSectionTracker::new();
    let mut char_buf = [0u8; 24];
    let mut offset = DCMM_HEADER_LEN;
    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };
        if !tracker.escaped
            && slice.starts_with(&DC_203_BYTES)
            && !is_non_encapsulating_dc203_at(
                slice,
                false,
                tracker.resolver.as_ref(),
            )
        {
            let closed_section = tracker.on_binary_chunk(offset)?;
            let after_dc203 = offset.saturating_add(DC_203_BYTES.len());
            let Some(&type_byte) = bytes.get(after_dc203) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES.len().saturating_add(1),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            if matches!(type_byte, 1 | 4) {
                return Err(DcMixedError::UnsupportedLegacyType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            if !matches!(
                type_byte,
                TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256
            ) {
                return Err(DcMixedError::InvalidEncapsulationType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            let size_start = after_dc203.saturating_add(1);
            let size_end = size_start.saturating_add(16);
            let Some(size_bytes) = bytes.get(size_start..size_end) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES.len().saturating_add(17),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(size_usize) = usize::try_from(size_u128) else {
                return Err(DcMixedError::SizeOverflow {
                    offset,
                    size: size_u128,
                }
                .into());
            };
            match type_byte {
                TYPE_BINARY => {
                    let payload_end = size_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(size_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = out.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(TYPE_BINARY);
                        out.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&new_digest);
                    } else {
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(TYPE_BINARY);
                        out.extend_from_slice(
                            &u128::try_from(payload.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(payload);
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            out.get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_METADATA => {
                    let meta_len_end =
                        size_end.checked_add(16).ok_or_else(|| {
                            DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata length overflow".to_owned(),
                            }
                        })?;
                    let Some(meta_len_bytes) =
                        bytes.get(size_end..meta_len_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata length".to_owned(),
                        }
                        .into());
                    };
                    let mut meta_len_buf = [0u8; 16];
                    meta_len_buf.copy_from_slice(meta_len_bytes);
                    let meta_len =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                            .map_err(|_| DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            })?;
                    let meta_end = meta_len_end
                        .checked_add(meta_len)
                        .ok_or_else(|| DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Metadata length overflow".to_owned(),
                        })?;
                    let Some(meta_dctf) = bytes.get(meta_len_end..meta_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata".to_owned(),
                        }
                        .into());
                    };
                    let meta_dcstr =
                        DcStr::from_bytes(meta_dctf).map_err(|source| {
                            DcMixedError::InvalidUtf8e128 {
                                offset: meta_len_end
                                    .saturating_add(source.valid_up_to()),
                                source,
                            }
                        })?;
                    let payload_end = meta_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(meta_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let mut meta_dcutf = Vec::with_capacity(meta_dcstr.len());
                    for ch in meta_dcstr.chars() {
                        let n = encode_utf_8e_128_buf(&mut char_buf, ch.0);
                        if let Some(s) = char_buf.get(..n) {
                            meta_dcutf.extend_from_slice(s);
                        }
                    }
                    let dst_encap_start = out.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed.recompute_typed_digest(
                            meta_dcstr,
                            payload,
                            offset,
                            tracker.resolver.as_ref(),
                        )?;
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(TYPE_BINARY_METADATA);
                        out.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(
                            &u128::try_from(meta_dcutf.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&meta_dcutf);
                        out.extend_from_slice(&new_digest);
                    } else {
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(TYPE_BINARY_METADATA);
                        out.extend_from_slice(
                            &u128::try_from(payload.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(
                            &u128::try_from(meta_dcutf.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&meta_dcutf);
                        out.extend_from_slice(payload);
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            out.get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_SHA256 => {
                    let sha_end = size_end.saturating_add(32);
                    let Some(sha_slice) = bytes.get(size_end..sha_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: sha_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let mut expected_sha = [0u8; 32];
                    expected_sha.copy_from_slice(sha_slice);
                    let payload_end = sha_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(sha_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = out.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        let new_sha = Sha256::digest(new_digest);
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(TYPE_BINARY_SHA256);
                        out.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(new_sha.as_slice());
                        out.extend_from_slice(&new_digest);
                    } else {
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(TYPE_BINARY_SHA256);
                        out.extend_from_slice(
                            &u128::try_from(payload.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&expected_sha);
                        out.extend_from_slice(payload);
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            out.get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                _ => {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: after_dc203,
                        type_byte,
                    }
                    .into());
                }
            }
        } else {
            let Some((val, char_len)) = decode_dctf_buf(slice) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset,
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_dctf_error_len(slice),
                    },
                }
                .into());
            };
            let dst_start = out.len();
            let n = encode_utf_8e_128_buf(&mut char_buf, val);
            if let Some(s) = char_buf.get(..n) {
                out.extend_from_slice(s);
            }
            let dst_end = out.len();
            let next_offset = offset.saturating_add(char_len);
            if let (Some(src_char), Some(dst_char)) =
                (bytes.get(offset..next_offset), out.get(dst_start..dst_end))
            {
                tracker.on_char(DcChar(val), src_char, dst_char, offset)?;
            }
            offset = next_offset;
        }
    }
    tracker.finish()?;

    Ok((out, ctb_formats_utilities::FormatLog::default()))
}

/// Options controlling streaming validation and copying of `.dcmm` streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DcmmStreamOptions {
    /// When `true`, streaming validation does not abort on malformed sequences
    /// or checksum mismatches; instead, best-effort recovery is applied and
    /// warnings are recorded in the returned `FormatLog`.
    /// When `false` (default / strict mode), any error aborts immediately.
    pub best_effort: bool,
}

/// Refills a sliding buffer from a reader up to `min_needed` bytes or EOF.
fn refill_stream_buffer<R: std::io::Read>(
    reader: &mut R,
    buffer: &mut Vec<u8>,
    min_needed: usize,
    eof_reached: &mut bool,
) -> Result<()> {
    let mut chunk = [0u8; 16 * 1024];
    while buffer.len() < min_needed && !*eof_reached {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            *eof_reached = true;
            break;
        }
        if let Some(slice) = chunk.get(..n) {
            buffer.extend_from_slice(slice);
        }
    }
    Ok(())
}

/// Streams an encapsulation payload in chunks with bounded memory, updating an
/// optional hasher and verifying complete length.
#[expect(
    clippy::too_many_arguments,
    reason = "Streaming encapsulation helper requires stream offsets and diagnostic log"
)]
fn stream_encapsulation_payload<R: std::io::Read, W: std::io::Write>(
    reader: &mut R,
    writer: &mut W,
    buffer: &mut Vec<u8>,
    eof_reached: &mut bool,
    payload_size: usize,
    total_hdr_len: usize,
    enc_start: usize,
    mut hasher: Option<&mut ctb_formats_checksum::StreamingHasher>,
    mut section_tracker: Option<&mut ChecksumSectionTracker>,
    bytes_written: &mut u64,
    stream_offset: &mut usize,
    options: &DcmmStreamOptions,
    log: &mut ctb_formats_utilities::FormatLog,
) -> Result<()> {
    let mut remaining = payload_size;
    while remaining > 0 {
        if !buffer.is_empty() {
            let to_take = remaining.min(buffer.len());
            if let Some(slice) = buffer.get(..to_take) {
                if let Some(h) = hasher.as_deref_mut() {
                    h.update(slice);
                }
                if let Some(t) = section_tracker.as_deref_mut() {
                    if t.has_active_section() {
                        t.update_active_sections(slice, slice);
                    }
                }
                writer.write_all(slice)?;
                let to_take_u64 = u64::try_from(to_take)?;
                *bytes_written = bytes_written.saturating_add(to_take_u64);
                *stream_offset = stream_offset.saturating_add(to_take);
                remaining = remaining.saturating_sub(to_take);
            }
            buffer.drain(..to_take);
            continue;
        }

        let mut chunk = [0u8; 64 * 1024];
        let to_read = remaining.min(chunk.len());
        let Some(slot) = chunk.get_mut(..to_read) else {
            break;
        };
        let n = reader.read(slot)?;
        if n == 0 {
            *eof_reached = true;
            break;
        }
        if let Some(slice) = chunk.get(..n) {
            if let Some(h) = hasher.as_deref_mut() {
                h.update(slice);
            }
            if let Some(t) = section_tracker.as_deref_mut() {
                if t.has_active_section() {
                    t.update_active_sections(slice, slice);
                }
            }
            writer.write_all(slice)?;
            let n_u64 = u64::try_from(n)?;
            *bytes_written = bytes_written.saturating_add(n_u64);
            *stream_offset = stream_offset.saturating_add(n);
            remaining = remaining.saturating_sub(n);
        }
    }

    if remaining > 0 {
        if !options.best_effort {
            return Err(DcMixedError::TruncatedEncapsulation {
                offset: enc_start,
                expected: total_hdr_len.saturating_add(payload_size),
                available: total_hdr_len
                    .saturating_add(payload_size.saturating_sub(remaining)),
            }
            .into());
        }
        log.warn(&format!(
            "Truncated binary encapsulation at offset {enc_start}: missing {remaining} bytes"
        ));
    }
    Ok(())
}

/// Validates the 21-byte DcMM header from reader, then streams the verified
/// `.dcmm` stream to writer with strict validation.
/// Returns the total bytes written.
pub fn validate_and_copy_dcmm_stream<R: std::io::Read, W: std::io::Write>(
    reader: &mut R,
    writer: &mut W,
) -> Result<u64> {
    let (bytes_written, log) = validate_and_copy_dcmm_stream_with_options(
        reader,
        writer,
        &DcmmStreamOptions::default(),
    )?;
    log.auto_log();
    Ok(bytes_written)
}

/// Validates and copies a `.dcmm` stream from reader to writer according to
/// the specified validation options.
///
/// Under strict mode (`options.best_effort == false`), encounters of truncated
/// or malformed headers, invalid UTF-8e-128 text sequences, invalid encapsulation
/// headers, or checksum mismatches abort immediately and return the corresponding
/// [`DcMixedError`].
///
/// Under best-effort mode (`options.best_effort == true`), the stream copies as
/// much data as possible, substitutes corrupted text with replacement characters
/// (`\u{FFFD}`), ignores checksum mismatches, and records diagnostic warnings in
/// the returned [`FormatLog`].
pub fn validate_and_copy_dcmm_stream_with_options<
    R: std::io::Read,
    W: std::io::Write,
>(
    reader: &mut R,
    writer: &mut W,
    options: &DcmmStreamOptions,
) -> Result<(u64, ctb_formats_utilities::FormatLog)> {
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut bytes_written: u64 = 0;
    let mut stream_offset: usize = 0;

    // 1. Validate Header (21 bytes)
    let mut header_buf = [0u8; DCMM_HEADER_LEN];
    let mut header_read = 0;
    while header_read < DCMM_HEADER_LEN {
        let Some(slot) = header_buf.get_mut(header_read..) else {
            break;
        };
        let n = reader.read(slot)?;
        if n == 0 {
            break;
        }
        header_read = header_read.saturating_add(n);
    }

    let mut buffer: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut eof_reached = false;
    let mut is_v1 = false;

    if header_read < DCMM_HEADER_LEN {
        if !options.best_effort {
            return Err(DcMixedError::TooShort { len: header_read }.into());
        }
        log.warn(&format!(
            "Truncated DcMixed header ({header_read} bytes, expected 21 bytes); synthesizing valid header"
        ));
        writer.write_all(&DCMM_MAGIC)?;
        writer.write_all(&DCMM_UUID)?;
        let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
        bytes_written = bytes_written.saturating_add(hdr_len_u64);
        stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        if let Some(leftover) = header_buf.get(..header_read) {
            buffer.extend_from_slice(leftover);
        }
    } else {
        let magic_matches =
            header_buf.get(..5).is_some_and(|m| m == DCMM_MAGIC);
        let uuid_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID);
        let uuid_v1_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID_V1);

        if magic_matches && uuid_v1_matches {
            is_v1 = true;
            writer.write_all(&DCMM_MAGIC)?;
            writer.write_all(&DCMM_UUID)?;
            let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
            bytes_written = bytes_written.saturating_add(hdr_len_u64);
            stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        } else if magic_matches && uuid_matches {
            writer.write_all(&header_buf)?;
            let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
            bytes_written = bytes_written.saturating_add(hdr_len_u64);
            stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        } else if !options.best_effort {
            if !magic_matches {
                let mut found = [0u8; 5];
                if let Some(m) = header_buf.get(..5) {
                    found.copy_from_slice(m);
                }
                return Err(DcMixedError::InvalidMagic { found }.into());
            }
            let mut found = [0u8; 16];
            if let Some(u) = header_buf.get(5..21) {
                found.copy_from_slice(u);
            }
            return Err(DcMixedError::InvalidUuid { found }.into());
        } else {
            log.warn("Corrupted DcMixed header magic or UUID; synthesizing valid header");
            writer.write_all(&DCMM_MAGIC)?;
            writer.write_all(&DCMM_UUID)?;
            let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
            bytes_written = bytes_written.saturating_add(hdr_len_u64);
            stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        }
    }

    let dc203_bytes: &[u8] = if is_v1 {
        &DC_203_BYTES_V1
    } else {
        &DC_203_BYTES
    };
    let dc203_len = dc203_bytes.len();
    let encap_type_idx = dc203_len;
    let encap_size_start = dc203_len.saturating_add(1);
    let encap_size_end = encap_size_start.saturating_add(16);
    let encap_sha256_end = encap_size_end.saturating_add(32);
    let encap_meta_len_end = encap_size_end.saturating_add(16);

    let mut tracker = ChecksumSectionTracker::new();
    let mut transcoded_text: Vec<u8> = if is_v1 {
        Vec::with_capacity(64 * 1024)
    } else {
        Vec::new()
    };
    let mut escaped = false;

    // 2. Stream & Validate Payload
    loop {
        if buffer.len() < 24 && !eof_reached {
            refill_stream_buffer(
                reader,
                &mut buffer,
                64 * 1024,
                &mut eof_reached,
            )?;
        }

        if buffer.is_empty() && eof_reached {
            break;
        }

        // Check if buffer starts with an encapsulation header
        if !eof_reached
            && !escaped
            && (buffer.starts_with(dc203_bytes)
                || dc203_bytes.starts_with(&buffer))
        {
            refill_stream_buffer(
                reader,
                &mut buffer,
                dc203_len.saturating_add(24),
                &mut eof_reached,
            )?;
        }
        let is_encapsulation = !escaped
            && buffer.starts_with(dc203_bytes)
            && !is_non_encapsulating_dc203_at(
                &buffer,
                is_v1,
                tracker.resolver.as_ref(),
            );

        if is_encapsulation {
            let enc_start = stream_offset;
            let closed_section = if is_v1 {
                match tracker.on_binary_chunk(enc_start) {
                    Ok(cs) => cs,
                    Err(err) => {
                        if !options.best_effort {
                            return Err(err);
                        }
                        log.warn(&format!("{err:#}"));
                        None
                    }
                }
            } else {
                None
            };

            if buffer.len() < encap_size_start && !eof_reached {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    encap_size_start,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() < encap_size_start {
                if !options.best_effort {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: encap_size_start,
                        available: buffer.len(),
                    }
                    .into());
                }
                log.warn(&format!(
                    "Truncated encapsulation header at offset {enc_start}"
                ));
                writer.write_all(&buffer)?;
                let len_u64 = u64::try_from(buffer.len())?;
                bytes_written = bytes_written.saturating_add(len_u64);
                buffer.clear();
                break;
            }

            let Some(&type_byte) = buffer.get(encap_type_idx) else {
                unreachable!()
            };
            let mut effective_type = type_byte;

            if matches!(type_byte, 1 | 4) {
                if !options.best_effort {
                    return Err(DcMixedError::UnsupportedLegacyType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Unsupported legacy encapsulation type {type_byte} at offset {}; treating as binary",
                    enc_start.saturating_add(encap_type_idx)
                ));
                effective_type = if type_byte == 4 {
                    TYPE_BINARY_SHA256
                } else {
                    TYPE_BINARY
                };
            } else if type_byte != TYPE_BINARY
                && type_byte != TYPE_BINARY_METADATA
                && type_byte != TYPE_BINARY_SHA256
            {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Invalid encapsulation type {type_byte} at offset {}",
                    enc_start.saturating_add(encap_type_idx)
                ));
                writer.write_all("\u{FFFD}".as_bytes())?;
                let rep_len = u64::try_from("\u{FFFD}".len())?;
                bytes_written = bytes_written.saturating_add(rep_len);
                stream_offset = stream_offset.saturating_add(encap_size_start);
                buffer.drain(..encap_size_start);
                continue;
            }

            // Read payload size (16 bytes at encap_size_start..encap_size_end)
            if buffer.len() < encap_size_end && !eof_reached {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    encap_size_end,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() < encap_size_end {
                if !options.best_effort {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: encap_size_end,
                        available: buffer.len(),
                    }
                    .into());
                }
                log.warn(&format!(
                    "Truncated encapsulation size header at offset {enc_start}"
                ));
                writer.write_all(&buffer)?;
                let len_u64 = u64::try_from(buffer.len())?;
                bytes_written = bytes_written.saturating_add(len_u64);
                buffer.clear();
                break;
            }

            let mut size_buf = [0u8; 16];
            if let Some(s) = buffer.get(encap_size_start..encap_size_end) {
                size_buf.copy_from_slice(s);
            }
            let size_u128 = u128::from_be_bytes(size_buf);
            let payload_size = if let Ok(s) = usize::try_from(size_u128) {
                s
            } else {
                if !options.best_effort {
                    return Err(DcMixedError::SizeOverflow {
                        offset: enc_start,
                        size: size_u128,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Encapsulation size {size_u128} overflows addressable memory at offset {enc_start}"
                ));
                usize::MAX
            };

            match effective_type {
                TYPE_BINARY => {
                    let total_hdr_len = encap_size_end;
                    if let Some(closed) = closed_section {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let Some(payload) =
                            buffer.get(total_hdr_len..total_len)
                        else {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_len,
                                available: buffer.len(),
                            }
                            .into());
                        };
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(
                                payload, enc_start,
                            )?;
                        let mut dst_encap = Vec::with_capacity(
                            ENCAP_SIZE_END.saturating_add(new_digest.len()),
                        );
                        dst_encap.extend_from_slice(&DC_203_BYTES);
                        dst_encap.push(TYPE_BINARY);
                        dst_encap.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(&new_digest);
                        if tracker.has_active_section() {
                            if let Some(src_encap) = buffer.get(..total_len) {
                                tracker.update_active_sections(
                                    src_encap, &dst_encap,
                                );
                            }
                        }
                        writer.write_all(&dst_encap)?;
                        bytes_written = bytes_written
                            .saturating_add(u64::try_from(dst_encap.len())?);
                        stream_offset = stream_offset.saturating_add(total_len);
                        buffer.drain(..total_len);
                    } else {
                        if is_v1 {
                            let mut dst_hdr = [0u8; ENCAP_SIZE_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX)
                            {
                                *slot = TYPE_BINARY;
                            }
                            if let Some(slot) = dst_hdr
                                .get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END)
                            {
                                slot.copy_from_slice(&size_buf);
                            }
                            if tracker.has_active_section() {
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                            }
                            writer.write_all(&dst_hdr)?;
                            bytes_written = bytes_written
                                .saturating_add(u64::try_from(dst_hdr.len())?);
                        } else {
                            if let Some(hdr) = buffer.get(..total_hdr_len) {
                                writer.write_all(hdr)?;
                            }
                            let hdr_len_u64 = u64::try_from(total_hdr_len)?;
                            bytes_written =
                                bytes_written.saturating_add(hdr_len_u64);
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        stream_encapsulation_payload(
                            reader,
                            writer,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            None,
                            is_v1.then_some(&mut tracker),
                            &mut bytes_written,
                            &mut stream_offset,
                            options,
                            &mut log,
                        )?;
                    }
                }
                TYPE_BINARY_SHA256 => {
                    let total_hdr_len = encap_sha256_end;
                    if buffer.len() < total_hdr_len && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            total_hdr_len,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < total_hdr_len {
                        if !options.best_effort {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_hdr_len,
                                available: buffer.len(),
                            }
                            .into());
                        }
                        log.warn(&format!("Truncated SHA-256 encapsulation header at offset {enc_start}"));
                        writer.write_all(&buffer)?;
                        let len_u64 = u64::try_from(buffer.len())?;
                        bytes_written = bytes_written.saturating_add(len_u64);
                        buffer.clear();
                        break;
                    }

                    let mut expected_sha = [0u8; 32];
                    if let Some(sha_slice) =
                        buffer.get(encap_size_end..encap_sha256_end)
                    {
                        expected_sha.copy_from_slice(sha_slice);
                    }

                    if let Some(closed) = closed_section {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let Some(payload) =
                            buffer.get(total_hdr_len..total_len)
                        else {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_len,
                                available: buffer.len(),
                            }
                            .into());
                        };
                        let actual = Sha256::digest(payload);
                        if actual.as_slice() != expected_sha.as_slice() {
                            let mut actual_arr = [0u8; 32];
                            actual_arr.copy_from_slice(actual.as_slice());
                            return Err(DcMixedError::ChecksumMismatch {
                                offset: enc_start,
                                expected: expected_sha,
                                actual: actual_arr,
                            }
                            .into());
                        }
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(
                                payload, enc_start,
                            )?;
                        let new_sha = Sha256::digest(new_digest);
                        let mut dst_encap = Vec::with_capacity(
                            ENCAP_SHA256_END.saturating_add(new_digest.len()),
                        );
                        dst_encap.extend_from_slice(&DC_203_BYTES);
                        dst_encap.push(TYPE_BINARY_SHA256);
                        dst_encap.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(new_sha.as_slice());
                        dst_encap.extend_from_slice(&new_digest);
                        if tracker.has_active_section() {
                            if let Some(src_encap) = buffer.get(..total_len) {
                                tracker.update_active_sections(
                                    src_encap, &dst_encap,
                                );
                            }
                        }
                        writer.write_all(&dst_encap)?;
                        bytes_written = bytes_written
                            .saturating_add(u64::try_from(dst_encap.len())?);
                        stream_offset = stream_offset.saturating_add(total_len);
                        buffer.drain(..total_len);
                    } else {
                        if is_v1 {
                            let mut dst_hdr = [0u8; ENCAP_SHA256_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX)
                            {
                                *slot = TYPE_BINARY_SHA256;
                            }
                            if let Some(slot) = dst_hdr
                                .get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END)
                            {
                                slot.copy_from_slice(&size_buf);
                            }
                            if let Some(slot) = dst_hdr
                                .get_mut(ENCAP_SIZE_END..ENCAP_SHA256_END)
                            {
                                slot.copy_from_slice(&expected_sha);
                            }
                            if tracker.has_active_section() {
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                            }
                            writer.write_all(&dst_hdr)?;
                            bytes_written = bytes_written
                                .saturating_add(u64::try_from(dst_hdr.len())?);
                        } else {
                            if let Some(hdr) = buffer.get(..total_hdr_len) {
                                writer.write_all(hdr)?;
                            }
                            let hdr_len_u64 = u64::try_from(total_hdr_len)?;
                            bytes_written =
                                bytes_written.saturating_add(hdr_len_u64);
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        let mut hasher =
                            Some(ctb_formats_checksum::StreamingHasher::new(
                                SupportedHashFormat::Sha256,
                            ));

                        stream_encapsulation_payload(
                            reader,
                            writer,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            hasher.as_mut(),
                            is_v1.then_some(&mut tracker),
                            &mut bytes_written,
                            &mut stream_offset,
                            options,
                            &mut log,
                        )?;

                        if let Some(h) = hasher {
                            let actual_digest = h.finalize();
                            if actual_digest.as_slice()
                                != expected_sha.as_slice()
                            {
                                if !options.best_effort {
                                    let mut actual_arr = [0u8; 32];
                                    actual_arr.copy_from_slice(&actual_digest);
                                    return Err(
                                        DcMixedError::ChecksumMismatch {
                                            offset: enc_start,
                                            expected: expected_sha,
                                            actual: actual_arr,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "SHA-256 checksum mismatch at offset {enc_start}: expected {expected_sha:?}, actual {actual_digest:?}"
                                ));
                            }
                        }
                    }
                }
                TYPE_BINARY_METADATA => {
                    if buffer.len() < encap_meta_len_end && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            encap_meta_len_end,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < encap_meta_len_end {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start
                                    .saturating_add(encap_size_end),
                                message: "Truncated metadata length".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated metadata length at offset {enc_start}"
                        ));
                        writer.write_all(&buffer)?;
                        let len_u64 = u64::try_from(buffer.len())?;
                        bytes_written = bytes_written.saturating_add(len_u64);
                        buffer.clear();
                        break;
                    }

                    let mut meta_len_buf = [0u8; 16];
                    if let Some(s) =
                        buffer.get(encap_size_end..encap_meta_len_end)
                    {
                        meta_len_buf.copy_from_slice(s);
                    }
                    let meta_len_u128 = u128::from_be_bytes(meta_len_buf);
                    let meta_len = if let Ok(l) = usize::try_from(meta_len_u128)
                    {
                        l
                    } else {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start
                                    .saturating_add(encap_size_end),
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!("Metadata exceeds addressable memory at offset {enc_start}"));
                        0
                    };

                    let total_hdr_len =
                        encap_meta_len_end.saturating_add(meta_len);
                    if buffer.len() < total_hdr_len && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            total_hdr_len,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < total_hdr_len {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start
                                    .saturating_add(encap_size_end),
                                message: "Truncated metadata".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated metadata at offset {enc_start}"
                        ));
                        writer.write_all(&buffer)?;
                        let len_u64 = u64::try_from(buffer.len())?;
                        bytes_written = bytes_written.saturating_add(len_u64);
                        buffer.clear();
                        break;
                    }

                    let Some(meta_bytes) =
                        buffer.get(encap_meta_len_end..total_hdr_len)
                    else {
                        unreachable!(
                            "Buffer length was verified to be >= total_hdr_len"
                        );
                    };
                    let meta_owned: Option<DcString> = if is_v1 {
                        match DcString::from_dcutf(meta_bytes.to_vec()) {
                            Ok(s) => Some(s),
                            Err(source) => {
                                if !options.best_effort {
                                    return Err(
                                        DcMixedError::InvalidUtf8e128 {
                                            offset: enc_start
                                                .saturating_add(
                                                    encap_meta_len_end,
                                                )
                                                .saturating_add(
                                                    source.valid_up_to(),
                                                ),
                                            source,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "Invalid DcUtf in encapsulation metadata at offset {}",
                                    enc_start.saturating_add(encap_meta_len_end)
                                ));
                                None
                            }
                        }
                    } else {
                        match DcStr::from_bytes(meta_bytes) {
                            Ok(s) => Some(s.to_owned()),
                            Err(source) => {
                                if !options.best_effort {
                                    return Err(
                                        DcMixedError::InvalidUtf8e128 {
                                            offset: enc_start
                                                .saturating_add(
                                                    encap_meta_len_end,
                                                )
                                                .saturating_add(
                                                    source.valid_up_to(),
                                                ),
                                            source,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "Invalid DcTF in encapsulation metadata at offset {}",
                                    enc_start.saturating_add(encap_meta_len_end)
                                ));
                                None
                            }
                        }
                    };

                    if let Some(closed) = closed_section {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let Some(payload) =
                            buffer.get(total_hdr_len..total_len)
                        else {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_len,
                                available: buffer.len(),
                            }
                            .into());
                        };
                        let meta_ref = meta_owned.as_deref().context(
                            "Section digest metadata must be valid DcTF",
                        )?;
                        let new_digest = closed.recompute_typed_digest(
                            meta_ref,
                            payload,
                            enc_start,
                            tracker.resolver.as_ref(),
                        )?;
                        let meta_dctf_bytes = meta_ref.as_bytes();
                        let mut dst_encap = Vec::with_capacity(
                            ENCAP_META_LEN_END
                                .saturating_add(meta_dctf_bytes.len())
                                .saturating_add(new_digest.len()),
                        );
                        dst_encap.extend_from_slice(&DC_203_BYTES);
                        dst_encap.push(TYPE_BINARY_METADATA);
                        dst_encap.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(
                            &u128::try_from(meta_dctf_bytes.len())?
                                .to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(meta_dctf_bytes);
                        dst_encap.extend_from_slice(&new_digest);
                        if tracker.has_active_section() {
                            if let Some(src_encap) = buffer.get(..total_len) {
                                tracker.update_active_sections(
                                    src_encap, &dst_encap,
                                );
                            }
                        }
                        writer.write_all(&dst_encap)?;
                        bytes_written = bytes_written
                            .saturating_add(u64::try_from(dst_encap.len())?);
                        stream_offset = stream_offset.saturating_add(total_len);
                        buffer.drain(..total_len);
                    } else {
                        let checksum_spec = if let Some(meta) =
                            meta_owned.as_deref()
                        {
                            match crate::encapsulation::parse_checksum_spec(
                                meta,
                            ) {
                                Ok(cs) => cs,
                                Err(err) => {
                                    if !options.best_effort {
                                        return Err(
                                            DcMixedError::InvalidMetadata {
                                                offset: enc_start,
                                                message: format!("{err:#}"),
                                            }
                                            .into(),
                                        );
                                    }
                                    log.warn(&format!("Invalid metadata syntax at offset {enc_start}: {err:#}"));
                                    None
                                }
                            }
                        } else {
                            None
                        };

                        if is_v1 {
                            // Reason for fallback: when section metadata is absent (meta_owned is None), metadata payload defaults to an empty byte slice.
                            let meta_dctf_bytes = meta_owned
                                .as_deref()
                                .map_or(&[][..], DcStr::as_bytes);
                            let mut dst_hdr = Vec::with_capacity(
                                ENCAP_META_LEN_END
                                    .saturating_add(meta_dctf_bytes.len()),
                            );
                            dst_hdr.extend_from_slice(&DC_203_BYTES);
                            dst_hdr.push(TYPE_BINARY_METADATA);
                            dst_hdr.extend_from_slice(&size_buf);
                            dst_hdr.extend_from_slice(
                                &u128::try_from(meta_dctf_bytes.len())?
                                    .to_be_bytes(),
                            );
                            dst_hdr.extend_from_slice(meta_dctf_bytes);
                            if tracker.has_active_section() {
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                            }
                            writer.write_all(&dst_hdr)?;
                            bytes_written = bytes_written
                                .saturating_add(u64::try_from(dst_hdr.len())?);
                        } else {
                            if let Some(hdr) = buffer.get(..total_hdr_len) {
                                writer.write_all(hdr)?;
                            }
                            let hdr_len_u64 = u64::try_from(total_hdr_len)?;
                            bytes_written =
                                bytes_written.saturating_add(hdr_len_u64);
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        let mut hasher = checksum_spec.as_ref().map(|spec| {
                            ctb_formats_checksum::StreamingHasher::new(
                                spec.algorithm,
                            )
                        });

                        stream_encapsulation_payload(
                            reader,
                            writer,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            hasher.as_mut(),
                            is_v1.then_some(&mut tracker),
                            &mut bytes_written,
                            &mut stream_offset,
                            options,
                            &mut log,
                        )?;

                        if let (Some(h), Some(spec)) = (hasher, checksum_spec) {
                            let actual_digest = h.finalize();
                            if actual_digest != spec.expected_digest {
                                if !options.best_effort {
                                    return Err(DcMixedError::InvalidMetadata {
                                        offset: enc_start,
                                        message: format!(
                                            "Encapsulation checksum mismatch ({:?})",
                                            spec.algorithm
                                        ),
                                    }.into());
                                }
                                log.warn(&format!(
                                    "Encapsulation checksum mismatch ({:?}) at offset {enc_start}",
                                    spec.algorithm
                                ));
                            }
                        }
                    }
                }
                _ => unreachable!(),
            }
        } else {
            // Text Region
            let mut pos = 0;
            if is_v1 {
                transcoded_text.clear();
            }
            let mut dctf_buf = [0u8; 24];
            while pos < buffer.len() {
                let Some(slice) = buffer.get(pos..) else {
                    break;
                };
                if pos > 0
                    && !escaped
                    && (slice.starts_with(dc203_bytes)
                        || (!eof_reached && dc203_bytes.starts_with(slice)))
                {
                    break;
                }
                let decoded = if is_v1 {
                    decode_utf_8e_128_buf(slice)
                } else {
                    decode_dctf_buf(slice)
                };
                if let Some((val, char_len)) = decoded {
                    let ch = DcChar(val);
                    escaped = !escaped
                        && ch.fills_role_with(
                            DcRole::Escape,
                            tracker.resolver.as_ref(),
                        );
                    if is_v1 {
                        let dctf_len = encode_dctf_buf(&mut dctf_buf, val);
                        if let (Some(src_char), Some(dst_char)) =
                            (slice.get(..char_len), dctf_buf.get(..dctf_len))
                        {
                            if let Err(err) = tracker.on_char(
                                ch,
                                src_char,
                                dst_char,
                                stream_offset.saturating_add(pos),
                            ) {
                                if !options.best_effort {
                                    return Err(err);
                                }
                                log.warn(&format!("{err:#}"));
                            }
                            transcoded_text.extend_from_slice(dst_char);
                        }
                    }
                    pos = pos.saturating_add(char_len);
                } else {
                    if !eof_reached && slice.len() < 24 {
                        break;
                    }
                    escaped = false;
                    let err_len = if is_v1 {
                        determine_utf_8e_128_error_len(slice)
                    } else {
                        determine_dctf_error_len(slice)
                    };
                    if !options.best_effort {
                        return Err(DcMixedError::InvalidUtf8e128 {
                            offset: stream_offset.saturating_add(pos),
                            source: DcUtfError {
                                valid_up_to: 0,
                                error_len: err_len,
                            },
                        }
                        .into());
                    }
                    if pos > 0 {
                        if is_v1 {
                            writer.write_all(&transcoded_text)?;
                            let len_u64 = u64::try_from(transcoded_text.len())?;
                            bytes_written =
                                bytes_written.saturating_add(len_u64);
                            transcoded_text.clear();
                        } else if let Some(valid_slice) = buffer.get(..pos) {
                            writer.write_all(valid_slice)?;
                            let len_u64 = u64::try_from(pos)?;
                            bytes_written =
                                bytes_written.saturating_add(len_u64);
                        }
                        stream_offset = stream_offset.saturating_add(pos);
                        buffer.drain(..pos);
                        pos = 0;
                    }
                    // Reason for fallback: when error length cannot be determined from truncated sequence, consume remaining buffer in best-effort recovery.
                    let step = err_len
                        .unwrap_or(buffer.len())
                        .max(1)
                        .min(buffer.len());
                    log.warn(&format!(
                        "Invalid DcTF sequence at offset {stream_offset}: substituting replacement character"
                    ));
                    writer.write_all("\u{FFFD}".as_bytes())?;
                    let rep_len = u64::try_from("\u{FFFD}".len())?;
                    bytes_written = bytes_written.saturating_add(rep_len);
                    stream_offset = stream_offset.saturating_add(step);
                    buffer.drain(..step);
                    continue;
                }
            }

            if pos > 0 {
                if is_v1 {
                    writer.write_all(&transcoded_text)?;
                    let len_u64 = u64::try_from(transcoded_text.len())?;
                    bytes_written = bytes_written.saturating_add(len_u64);
                    transcoded_text.clear();
                } else if let Some(valid_slice) = buffer.get(..pos) {
                    writer.write_all(valid_slice)?;
                    let len_u64 = u64::try_from(pos)?;
                    bytes_written = bytes_written.saturating_add(len_u64);
                }
                stream_offset = stream_offset.saturating_add(pos);
                buffer.drain(..pos);
            } else if eof_reached && !buffer.is_empty() {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidUtf8e128 {
                        offset: stream_offset,
                        source: DcUtfError {
                            valid_up_to: 0,
                            error_len: if is_v1 {
                                determine_utf_8e_128_error_len(&buffer)
                            } else {
                                determine_dctf_error_len(&buffer)
                            },
                        },
                    }
                    .into());
                }
                log.warn(&format!(
                    "Incomplete DcTF sequence at end of stream (offset {stream_offset})"
                ));
                writer.write_all("\u{FFFD}".as_bytes())?;
                let rep_len = u64::try_from("\u{FFFD}".len())?;
                bytes_written = bytes_written.saturating_add(rep_len);
                stream_offset = stream_offset.saturating_add(buffer.len());
                buffer.clear();
            }
        }
    }

    if is_v1 {
        if let Err(err) = tracker.finish() {
            if !options.best_effort {
                return Err(err);
            }
            log.warn(&format!("{err:#}"));
        }
    }

    Ok((bytes_written, log))
}

/// Expected `DcMixed` header version when streaming a `.dcmm` / `.ctbnbdl`
/// input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DcmmVersionExpectation {
    /// Accept either `DcMixed2` (`DCMM_UUID`) or legacy `DcMixed1`
    /// (`DCMM_UUID_V1`).
    Any,
    /// Expect legacy `DcMixed1` (`DCMM_UUID_V1`).
    V1Only,
    /// Expect `DcMixed2` (`DCMM_UUID`).
    V2Only,
}

const SMALL_STREAM_ENCAP_THRESHOLD: usize = 64 * 1024;
const STREAM_BASE64_TRIPLET_CHUNK: usize = 48 * 1024;

#[expect(
    clippy::too_many_arguments,
    reason = "Streaming large binary encapsulation carries stream state, hashers, and callback"
)]
fn stream_large_encapsulation_to_chars<R: std::io::Read, F>(
    reader: &mut R,
    buffer: &mut Vec<u8>,
    eof_reached: &mut bool,
    payload_size: usize,
    total_hdr_len: usize,
    enc_start: usize,
    metadata: &DcStr,
    policy: &crate::DcProjectionPolicy,
    resolver: &dyn crate::SyntaxRuleResolver,
    mut hasher: Option<&mut ctb_formats_checksum::StreamingHasher>,
    mut section_tracker: Option<&mut ChecksumSectionTracker>,
    stream_offset: &mut usize,
    options: &DcmmStreamOptions,
    log: &mut ctb_formats_utilities::FormatLog,
    on_char: &mut F,
) -> Result<()>
where
    F: FnMut(DcChar) -> Result<()>,
{
    crate::encapsulation::emit_encapsulation_prefix_chars(
        payload_size,
        metadata,
        policy,
        resolver,
        on_char,
    )?;

    let mut remaining = payload_size;
    let mut triplet_rem = [0u8; 3];
    let mut triplet_rem_len = 0usize;
    let mut work = Vec::with_capacity(
        STREAM_BASE64_TRIPLET_CHUNK.saturating_add(3),
    );
    let mut io_chunk = vec![0u8; STREAM_BASE64_TRIPLET_CHUNK];

    while remaining > 0 {
        work.clear();
        if let Some(rem_slice) = triplet_rem.get(..triplet_rem_len) {
            work.extend_from_slice(rem_slice);
        }
        triplet_rem_len = 0;

        let read_bytes = if !buffer.is_empty() {
            let to_take = remaining.min(buffer.len());
            if let Some(slice) = buffer.get(..to_take) {
                if let Some(h) = hasher.as_deref_mut() {
                    h.update(slice);
                }
                if let Some(t) = section_tracker.as_deref_mut()
                    && t.has_active_section()
                {
                    t.update_active_sections(slice, slice);
                }
                work.extend_from_slice(slice);
            }
            buffer.drain(..to_take);
            to_take
        } else {
            let to_read = remaining.min(io_chunk.len());
            let Some(slot) = io_chunk.get_mut(..to_read) else {
                break;
            };
            let n = reader.read(slot)?;
            if n == 0 {
                *eof_reached = true;
                break;
            }
            if let Some(slice) = io_chunk.get(..n) {
                if let Some(h) = hasher.as_deref_mut() {
                    h.update(slice);
                }
                if let Some(t) = section_tracker.as_deref_mut()
                    && t.has_active_section()
                {
                    t.update_active_sections(slice, slice);
                }
                work.extend_from_slice(slice);
            }
            n
        };

        *stream_offset = stream_offset.saturating_add(read_bytes);
        remaining = remaining.saturating_sub(read_bytes);

        let rem_mod =
            work.len().checked_rem(3).context("Base64 triplet modulus")?;
        let full_triplets_end = work.len().saturating_sub(rem_mod);
        if let Some(full_slice) = work.get(..full_triplets_end) {
            crate::encapsulation::emit_encapsulation_body_chunk_chars(
                full_slice, on_char,
            )?;
        }
        if let (Some(tail), Some(dst)) = (
            work.get(full_triplets_end..),
            triplet_rem.get_mut(..rem_mod),
        ) {
            dst.copy_from_slice(tail);
            triplet_rem_len = rem_mod;
        }
    }

    if remaining > 0 {
        if !options.best_effort {
            return Err(DcMixedError::TruncatedEncapsulation {
                offset: enc_start,
                expected: total_hdr_len.saturating_add(payload_size),
                available: total_hdr_len
                    .saturating_add(payload_size.saturating_sub(remaining)),
            }
            .into());
        }
        log.warn(&format!(
            "Truncated binary encapsulation at offset {enc_start}: missing {remaining} bytes"
        ));
    }

    if triplet_rem_len > 0
        && let Some(final_slice) = triplet_rem.get(..triplet_rem_len)
    {
        crate::encapsulation::emit_encapsulation_body_chunk_chars(
            final_slice,
            on_char,
        )?;
    }

    on_char(DC_END_ENCAPSULATION_BINARY)
}

/// Streams a `DcMixed` (`DcMixed2` or legacy `DcMixed1`) document from `reader`
/// and yields every projected [`DcChar`] in bounded `O(1)` memory without
/// buffering the document in a `DcMstring` or `DcString`.
#[expect(
    clippy::too_many_lines,
    reason = "Streaming DcMixed1/DcMixed2 state machine handles header resync, v1 section digests, and 3 encapsulation types"
)]
pub fn stream_dcmm_chars_with_options<R: std::io::Read, F>(
    reader: &mut R,
    version: DcmmVersionExpectation,
    options: &DcmmStreamOptions,
    policy: &crate::DcProjectionPolicy,
    mut on_char: F,
) -> Result<ctb_formats_utilities::FormatLog>
where
    F: FnMut(DcChar) -> Result<()>,
{
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut stream_offset: usize = 0;

    let mut header_buf = [0u8; DCMM_HEADER_LEN];
    let mut header_read = 0usize;
    while header_read < DCMM_HEADER_LEN {
        let Some(slot) = header_buf.get_mut(header_read..) else {
            break;
        };
        let n = reader.read(slot)?;
        if n == 0 {
            break;
        }
        header_read = header_read.saturating_add(n);
    }

    let mut buffer: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut eof_reached = header_read < DCMM_HEADER_LEN;
    let mut is_v1 = version == DcmmVersionExpectation::V1Only;
    let mut had_valid_initial_header = false;

    if header_read < DCMM_HEADER_LEN {
        if !options.best_effort {
            return Err(DcMixedError::TooShort { len: header_read }.into());
        }
        log.warn(
            "Missing or invalid DcMixed magic header at offset 0; reading in permissive mode",
        );
        if let Some(leftover) = header_buf.get(..header_read) {
            buffer.extend_from_slice(leftover);
        }
    } else {
        let magic_matches =
            header_buf.get(..5).is_some_and(|m| m == DCMM_MAGIC);
        let uuid_v2_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID);
        let uuid_v1_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID_V1);

        if !options.best_effort {
            if !magic_matches {
                let mut found = [0u8; 5];
                if let Some(m) = header_buf.get(..5) {
                    found.copy_from_slice(m);
                }
                return Err(DcMixedError::InvalidMagic { found }.into());
            }
            let valid_uuid = match version {
                DcmmVersionExpectation::Any => {
                    if uuid_v1_matches {
                        is_v1 = true;
                        true
                    } else if uuid_v2_matches {
                        is_v1 = false;
                        true
                    } else {
                        false
                    }
                }
                DcmmVersionExpectation::V1Only => {
                    is_v1 = true;
                    uuid_v1_matches
                }
                DcmmVersionExpectation::V2Only => {
                    is_v1 = false;
                    uuid_v2_matches
                }
            };
            if !valid_uuid {
                let mut found = [0u8; 16];
                if let Some(u) = header_buf.get(5..21) {
                    found.copy_from_slice(u);
                }
                return Err(DcMixedError::InvalidUuid { found }.into());
            }
            had_valid_initial_header = true;
            stream_offset = DCMM_HEADER_LEN;
        } else if magic_matches {
            if uuid_v2_matches {
                if version == DcmmVersionExpectation::V1Only {
                    log.warn(
                        "Expected DcMixed1 UUID at offset 5, found DcMixed2 UUID; decoding as DcMixed2",
                    );
                }
                is_v1 = false;
                had_valid_initial_header = true;
            } else if uuid_v1_matches {
                if version == DcmmVersionExpectation::V2Only {
                    log.warn(
                        "Expected DcMixed2 UUID at offset 5, found DcMixed1 UUID; decoding as DcMixed1",
                    );
                }
                is_v1 = true;
                had_valid_initial_header = true;
            } else {
                log.warn(
                    "Corrupted DcMixed header UUID at offset 5; synthesizing valid header",
                );
            }
            stream_offset = DCMM_HEADER_LEN;
        } else {
            log.warn(
                "Missing or invalid DcMixed magic header at offset 0; reading in permissive mode",
            );
            buffer.extend_from_slice(&header_buf);
        }
    }

    let mut tracker = ChecksumSectionTracker::new();
    let empty_meta = DcString::new();
    let mut escaped = false;

    loop {
        if buffer.len() < 32 && !eof_reached {
            refill_stream_buffer(
                reader,
                &mut buffer,
                64 * 1024,
                &mut eof_reached,
            )?;
        }
        if buffer.is_empty() && eof_reached {
            break;
        }

        if !had_valid_initial_header && options.best_effort {
            if !eof_reached
                && buffer.len() < DCMM_HEADER_LEN
                && (buffer.starts_with(&DCMM_MAGIC)
                    || DCMM_MAGIC.starts_with(&buffer))
            {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    DCMM_HEADER_LEN,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() >= DCMM_HEADER_LEN
                && buffer.get(..5) == Some(DCMM_MAGIC.as_slice())
            {
                if buffer.get(5..21) == Some(DCMM_UUID.as_slice()) {
                    log.warn(&format!(
                        "Found embedded DcMixed2 header at offset {stream_offset}; aligning stream"
                    ));
                    is_v1 = false;
                    escaped = false;
                    stream_offset =
                        stream_offset.saturating_add(DCMM_HEADER_LEN);
                    buffer.drain(..DCMM_HEADER_LEN);
                    continue;
                } else if buffer.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
                    log.warn(&format!(
                        "Found embedded DcMixed1 header at offset {stream_offset}; aligning stream"
                    ));
                    is_v1 = true;
                    escaped = false;
                    stream_offset =
                        stream_offset.saturating_add(DCMM_HEADER_LEN);
                    buffer.drain(..DCMM_HEADER_LEN);
                    continue;
                }
            }
        }

        let dc203_bytes: &[u8] = if is_v1 {
            &DC_203_BYTES_V1
        } else {
            &DC_203_BYTES
        };
        let dc203_len = dc203_bytes.len();
        let encap_type_idx = dc203_len;
        let encap_size_start = dc203_len.saturating_add(1);
        let encap_size_end = encap_size_start.saturating_add(16);
        let encap_sha256_end = encap_size_end.saturating_add(32);
        let encap_meta_len_end = encap_size_end.saturating_add(16);

        if !eof_reached
            && !escaped
            && (buffer.starts_with(dc203_bytes)
                || dc203_bytes.starts_with(&buffer))
        {
            refill_stream_buffer(
                reader,
                &mut buffer,
                dc203_len.saturating_add(24),
                &mut eof_reached,
            )?;
        }

        let is_encapsulation = !escaped
            && buffer.starts_with(dc203_bytes)
            && !is_non_encapsulating_dc203_at(
                &buffer,
                is_v1,
                tracker.resolver.as_ref(),
            );

        if is_encapsulation {
            let enc_start = stream_offset;
            let closed_section = if is_v1 && !options.best_effort {
                tracker.on_binary_chunk(enc_start)?
            } else {
                None
            };

            if buffer.len() < encap_size_start && !eof_reached {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    encap_size_start,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() < encap_size_start {
                if !options.best_effort {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: encap_size_start,
                        available: buffer.len(),
                    }
                    .into());
                }
                log.warn(&format!(
                    "Truncated binary encapsulation header at offset {enc_start}; substituting replacement character"
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(buffer.len());
                buffer.clear();
                break;
            }

            let Some(&type_byte) = buffer.get(encap_type_idx) else {
                unreachable!()
            };
            let effective_type = if matches!(type_byte, 1 | 4) {
                if !options.best_effort {
                    return Err(DcMixedError::UnsupportedLegacyType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Unsupported legacy encapsulation type {type_byte} at offset {}; treating as binary",
                    enc_start.saturating_add(encap_type_idx)
                ));
                if type_byte == 4 {
                    TYPE_BINARY_SHA256
                } else {
                    TYPE_BINARY
                }
            } else if matches!(
                type_byte,
                TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256
            ) {
                type_byte
            } else {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Invalid encapsulation type byte {type_byte} at offset {}; substituting replacement character",
                    enc_start.saturating_add(encap_type_idx)
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(dc203_len);
                buffer.drain(..dc203_len);
                continue;
            };

            if buffer.len() < encap_size_end && !eof_reached {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    encap_size_end,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() < encap_size_end {
                if !options.best_effort {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: encap_size_end,
                        available: buffer.len(),
                    }
                    .into());
                }
                log.warn(&format!(
                    "Truncated binary encapsulation header at offset {enc_start}; substituting replacement character"
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                let drain_len = dc203_len.min(buffer.len());
                stream_offset = stream_offset.saturating_add(drain_len);
                buffer.drain(..drain_len);
                continue;
            }

            let mut size_buf = [0u8; 16];
            if let Some(s) = buffer.get(encap_size_start..encap_size_end) {
                size_buf.copy_from_slice(s);
            }
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(payload_size) = usize::try_from(size_u128) else {
                if !options.best_effort {
                    return Err(DcMixedError::SizeOverflow {
                        offset: enc_start,
                        size: size_u128,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Binary encapsulation size {size_u128} overflows memory at offset {enc_start}; substituting replacement character"
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(dc203_len);
                buffer.drain(..dc203_len);
                continue;
            };

            match effective_type {
                TYPE_BINARY => {
                    let total_hdr_len = encap_size_end;
                    if payload_size <= SMALL_STREAM_ENCAP_THRESHOLD
                        || closed_section.is_some()
                    {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let available =
                            buffer.len().saturating_sub(total_hdr_len);
                        let actual_size = if payload_size > available {
                            if !options.best_effort {
                                return Err(
                                    DcMixedError::TruncatedEncapsulation {
                                        offset: enc_start,
                                        expected: total_len,
                                        available: buffer.len(),
                                    }
                                    .into(),
                                );
                            }
                            log.warn(&format!(
                                "Truncated binary encapsulation at offset {enc_start}: expected {payload_size} bytes, found {available}"
                            ));
                            available
                        } else {
                            payload_size
                        };
                        let actual_end =
                            total_hdr_len.saturating_add(actual_size);
                        let Some(payload) =
                            buffer.get(total_hdr_len..actual_end)
                        else {
                            unreachable!()
                        };
                        if let Some(closed) = closed_section {
                            let new_digest = closed
                                .recompute_untyped_sha256_digest(
                                    payload, enc_start,
                                )?;
                            if is_v1 && tracker.has_active_section() {
                                let mut dst_encap = Vec::with_capacity(
                                    ENCAP_SIZE_END
                                        .saturating_add(new_digest.len()),
                                );
                                dst_encap.extend_from_slice(&DC_203_BYTES);
                                dst_encap.push(TYPE_BINARY);
                                dst_encap.extend_from_slice(
                                    &u128::try_from(new_digest.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(&new_digest);
                                if let Some(src_encap) =
                                    buffer.get(..actual_end)
                                {
                                    tracker.update_active_sections(
                                        src_encap, &dst_encap,
                                    );
                                }
                            }
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                &new_digest,
                                &empty_meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        } else {
                            if is_v1 && !options.best_effort && tracker.has_active_section() {
                                let mut dst_hdr = [0u8; ENCAP_SIZE_END];
                                if let Some(slot) = dst_hdr.get_mut(..4) {
                                    slot.copy_from_slice(&DC_203_BYTES);
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                    *slot = TYPE_BINARY;
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                    slot.copy_from_slice(&size_buf);
                                }
                                if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                    tracker.update_active_sections(src_hdr, &dst_hdr);
                                }
                                tracker.update_active_sections(payload, payload);
                            }
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                payload,
                                &empty_meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        }
                        stream_offset = stream_offset.saturating_add(actual_end);
                        buffer.drain(..actual_end);
                    } else {
                        if is_v1 && !options.best_effort && tracker.has_active_section() {
                            let mut dst_hdr = [0u8; ENCAP_SIZE_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                *slot = TYPE_BINARY;
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                slot.copy_from_slice(&size_buf);
                            }
                            if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                tracker.update_active_sections(src_hdr, &dst_hdr);
                            }
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);
                        let resolver = tracker.resolver.clone();
                        stream_large_encapsulation_to_chars(
                            reader,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            &empty_meta,
                            policy,
                            resolver.as_ref(),
                            None,
                            (is_v1 && !options.best_effort)
                                .then_some(&mut tracker),
                            &mut stream_offset,
                            options,
                            &mut log,
                            &mut on_char,
                        )?;
                    }
                }
                TYPE_BINARY_SHA256 => {
                    let total_hdr_len = encap_sha256_end;
                    if buffer.len() < total_hdr_len && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            total_hdr_len,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < total_hdr_len {
                        if !options.best_effort {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_hdr_len,
                                available: buffer.len(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated SHA-256 encapsulation header at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        let drain_len = dc203_len.min(buffer.len());
                        stream_offset = stream_offset.saturating_add(drain_len);
                        buffer.drain(..drain_len);
                        continue;
                    }
                    let mut expected_sha = [0u8; 32];
                    if let Some(sha_slice) =
                        buffer.get(encap_size_end..encap_sha256_end)
                    {
                        expected_sha.copy_from_slice(sha_slice);
                    }
                    if payload_size <= SMALL_STREAM_ENCAP_THRESHOLD
                        || closed_section.is_some()
                    {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let available =
                            buffer.len().saturating_sub(total_hdr_len);
                        let actual_size = if payload_size > available {
                            if !options.best_effort {
                                return Err(
                                    DcMixedError::TruncatedEncapsulation {
                                        offset: enc_start,
                                        expected: total_len,
                                        available: buffer.len(),
                                    }
                                    .into(),
                                );
                            }
                            log.warn(&format!(
                                "Truncated SHA-256 encapsulation payload at offset {enc_start}: expected {payload_size} bytes, found {available}"
                            ));
                            available
                        } else {
                            payload_size
                        };
                        let actual_end =
                            total_hdr_len.saturating_add(actual_size);
                        let Some(payload) =
                            buffer.get(total_hdr_len..actual_end)
                        else {
                            unreachable!()
                        };
                        let actual = Sha256::digest(payload);
                        let sha_matches =
                            actual.as_slice() == expected_sha.as_slice();
                        if !sha_matches && !options.best_effort {
                            let mut actual_arr = [0u8; 32];
                            actual_arr.copy_from_slice(actual.as_slice());
                            return Err(DcMixedError::ChecksumMismatch {
                                offset: enc_start,
                                expected: expected_sha,
                                actual: actual_arr,
                            }
                            .into());
                        }
                        if let Some(closed) = closed_section {
                            let new_digest = closed
                                .recompute_untyped_sha256_digest(
                                    payload, enc_start,
                                )?;
                            let new_sha = Sha256::digest(new_digest);
                            let mut new_sha_arr = [0_u8; 32];
                            new_sha_arr.copy_from_slice(new_sha.as_slice());
                            if is_v1 && tracker.has_active_section() {
                                let mut dst_encap = Vec::with_capacity(
                                    ENCAP_SHA256_END
                                        .saturating_add(new_digest.len()),
                                );
                                dst_encap.extend_from_slice(&DC_203_BYTES);
                                dst_encap.push(TYPE_BINARY_SHA256);
                                dst_encap.extend_from_slice(
                                    &u128::try_from(new_digest.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(&new_sha_arr);
                                dst_encap.extend_from_slice(&new_digest);
                                if let Some(src_encap) =
                                    buffer.get(..actual_end)
                                {
                                    tracker.update_active_sections(
                                        src_encap, &dst_encap,
                                    );
                                }
                            }
                            let meta = crate::encapsulation::checksum_text(
                                ctb_utilities::format_id::DC_SHA256,
                                &new_sha_arr,
                            )?;
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                &new_digest,
                                &meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        } else {
                            if is_v1 && !options.best_effort && tracker.has_active_section() {
                                let mut dst_hdr = [0u8; ENCAP_SHA256_END];
                                if let Some(slot) = dst_hdr.get_mut(..4) {
                                    slot.copy_from_slice(&DC_203_BYTES);
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                    *slot = TYPE_BINARY_SHA256;
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                    slot.copy_from_slice(&size_buf);
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_END..ENCAP_SHA256_END) {
                                    slot.copy_from_slice(&expected_sha);
                                }
                                if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                    tracker.update_active_sections(src_hdr, &dst_hdr);
                                }
                                tracker.update_active_sections(payload, payload);
                            }
                            let owned_meta;
                            let meta_ref: &DcStr = if sha_matches {
                                owned_meta =
                                    crate::encapsulation::checksum_text(
                                        ctb_utilities::format_id::DC_SHA256,
                                        &expected_sha,
                                    )?;
                                &owned_meta
                            } else {
                                log.warn(&format!(
                                    "SHA-256 checksum mismatch at offset {enc_start}; preserving payload"
                                ));
                                &empty_meta
                            };
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                payload,
                                meta_ref,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        }
                        stream_offset = stream_offset.saturating_add(actual_end);
                        buffer.drain(..actual_end);
                    } else {
                        if is_v1 && !options.best_effort && tracker.has_active_section() {
                            let mut dst_hdr = [0u8; ENCAP_SHA256_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                *slot = TYPE_BINARY_SHA256;
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                slot.copy_from_slice(&size_buf);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_END..ENCAP_SHA256_END) {
                                slot.copy_from_slice(&expected_sha);
                            }
                            if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                tracker.update_active_sections(src_hdr, &dst_hdr);
                            }
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);
                        let meta = crate::encapsulation::checksum_text(
                            ctb_utilities::format_id::DC_SHA256,
                            &expected_sha,
                        )?;
                        let mut hasher =
                            ctb_formats_checksum::StreamingHasher::new(
                                SupportedHashFormat::Sha256,
                            );
                        let resolver = tracker.resolver.clone();
                        stream_large_encapsulation_to_chars(
                            reader,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            &meta,
                            policy,
                            resolver.as_ref(),
                            Some(&mut hasher),
                            (is_v1 && !options.best_effort)
                                .then_some(&mut tracker),
                            &mut stream_offset,
                            options,
                            &mut log,
                            &mut on_char,
                        )?;
                        let actual_digest = hasher.finalize();
                        if actual_digest.as_slice() != expected_sha.as_slice() {
                            if !options.best_effort {
                                let mut actual_arr = [0u8; 32];
                                actual_arr.copy_from_slice(&actual_digest);
                                return Err(DcMixedError::ChecksumMismatch {
                                    offset: enc_start,
                                    expected: expected_sha,
                                    actual: actual_arr,
                                }
                                .into());
                            }
                            log.warn(&format!(
                                "SHA-256 checksum mismatch at offset {enc_start}; preserving payload"
                            ));
                        }
                    }
                }
                TYPE_BINARY_METADATA => {
                    if buffer.len() < encap_meta_len_end && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            encap_meta_len_end,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < encap_meta_len_end {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Truncated metadata length".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated encapsulation metadata length at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        let drain_len = dc203_len.min(buffer.len());
                        stream_offset = stream_offset.saturating_add(drain_len);
                        buffer.drain(..drain_len);
                        continue;
                    }
                    let mut meta_len_buf = [0u8; 16];
                    if let Some(s) =
                        buffer.get(encap_size_end..encap_meta_len_end)
                    {
                        meta_len_buf.copy_from_slice(s);
                    }
                    let Ok(meta_len) =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                    else {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Encapsulation metadata length overflows memory at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        stream_offset = stream_offset.saturating_add(dc203_len);
                        buffer.drain(..dc203_len);
                        continue;
                    };
                    let Some(total_hdr_len) =
                        encap_meta_len_end.checked_add(meta_len)
                    else {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Metadata length overflow".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Encapsulation metadata length overflows offset at {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        stream_offset = stream_offset.saturating_add(dc203_len);
                        buffer.drain(..dc203_len);
                        continue;
                    };
                    if buffer.len() < total_hdr_len && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            total_hdr_len,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < total_hdr_len {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Truncated metadata".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated encapsulation metadata at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        let drain_len = dc203_len.min(buffer.len());
                        stream_offset = stream_offset.saturating_add(drain_len);
                        buffer.drain(..drain_len);
                        continue;
                    }
                    let Some(meta_bytes) =
                        buffer.get(encap_meta_len_end..total_hdr_len)
                    else {
                        unreachable!()
                    };
                    let meta_owned: Option<DcString> = if is_v1 {
                        match DcString::from_dcutf(meta_bytes.to_vec()) {
                            Ok(s) => Some(s),
                            Err(source) => {
                                if !options.best_effort {
                                    return Err(
                                        DcMixedError::InvalidUtf8e128 {
                                            offset: enc_start
                                                .saturating_add(
                                                    encap_meta_len_end,
                                                )
                                                .saturating_add(
                                                    source.valid_up_to(),
                                                ),
                                            source,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "Corrupted encapsulation metadata encoding at offset {enc_start} ({source}); preserving raw payload"
                                ));
                                None
                            }
                        }
                    } else {
                        match DcStr::from_bytes(meta_bytes) {
                            Ok(s) => Some(s.to_owned()),
                            Err(source) => {
                                if !options.best_effort {
                                    return Err(
                                        DcMixedError::InvalidUtf8e128 {
                                            offset: enc_start
                                                .saturating_add(
                                                    encap_meta_len_end,
                                                )
                                                .saturating_add(
                                                    source.valid_up_to(),
                                                ),
                                            source,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "Corrupted encapsulation metadata encoding at offset {enc_start} ({source}); preserving raw payload"
                                ));
                                None
                            }
                        }
                    };

                    if payload_size <= SMALL_STREAM_ENCAP_THRESHOLD
                        || closed_section.is_some()
                    {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let available =
                            buffer.len().saturating_sub(total_hdr_len);
                        let actual_size = if payload_size > available {
                            if !options.best_effort {
                                return Err(
                                    DcMixedError::TruncatedEncapsulation {
                                        offset: enc_start,
                                        expected: total_len,
                                        available: buffer.len(),
                                    }
                                    .into(),
                                );
                            }
                            log.warn(&format!(
                                "Truncated encapsulation payload at offset {enc_start}: expected {payload_size} bytes, found {available}"
                            ));
                            available
                        } else {
                            payload_size
                        };
                        let actual_end =
                            total_hdr_len.saturating_add(actual_size);
                        let Some(payload) =
                            buffer.get(total_hdr_len..actual_end)
                        else {
                            unreachable!()
                        };

                        if let Some(closed) = closed_section {
                            let meta_ref = meta_owned.as_deref().context(
                                "Section digest metadata must be valid DcTF",
                            )?;
                            let new_digest = closed.recompute_typed_digest(
                                meta_ref,
                                payload,
                                enc_start,
                                tracker.resolver.as_ref(),
                            )?;
                            if is_v1 && tracker.has_active_section() {
                                let meta_dctf = meta_ref.as_bytes();
                                let mut dst_encap = Vec::with_capacity(
                                    ENCAP_META_LEN_END
                                        .saturating_add(meta_dctf.len())
                                        .saturating_add(new_digest.len()),
                                );
                                dst_encap.extend_from_slice(&DC_203_BYTES);
                                dst_encap.push(TYPE_BINARY_METADATA);
                                dst_encap.extend_from_slice(
                                    &u128::try_from(new_digest.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(
                                    &u128::try_from(meta_dctf.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(meta_dctf);
                                dst_encap.extend_from_slice(&new_digest);
                                if let Some(src_encap) =
                                    buffer.get(..actual_end)
                                {
                                    tracker.update_active_sections(
                                        src_encap, &dst_encap,
                                    );
                                }
                            }
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                &new_digest,
                                meta_ref,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        } else {
                            let effective_meta: &DcStr =
                                if let Some(meta) = meta_owned.as_deref() {
                                    match crate::encapsulation::validate_metadata_with_policy_and_resolver(
                                        meta,
                                        payload,
                                        policy,
                                        tracker.resolver.as_ref(),
                                    ) {
                                        Ok(()) => meta,
                                        Err(err) => {
                                            if !options.best_effort {
                                                return Err(
                                                    DcMixedError::InvalidMetadata {
                                                        offset: enc_start,
                                                        message: format!("{err:#}"),
                                                    }
                                                    .into(),
                                                );
                                            }
                                            log.warn(&format!(
                                                "Invalid encapsulation metadata or checksum at offset {enc_start} ({err:#}); preserving raw payload"
                                            ));
                                            &empty_meta
                                        }
                                    }
                                } else {
                                    &empty_meta
                                };

                            if is_v1
                                && !options.best_effort
                                && tracker.has_active_section()
                            {
                                let meta_dctf = effective_meta.as_bytes();
                                let mut dst_hdr = Vec::with_capacity(
                                    ENCAP_META_LEN_END
                                        .saturating_add(meta_dctf.len()),
                                );
                                dst_hdr.extend_from_slice(&DC_203_BYTES);
                                dst_hdr.push(TYPE_BINARY_METADATA);
                                dst_hdr.extend_from_slice(&size_buf);
                                dst_hdr.extend_from_slice(
                                    &u128::try_from(meta_dctf.len())?
                                        .to_be_bytes(),
                                );
                                dst_hdr.extend_from_slice(meta_dctf);
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                                tracker.update_active_sections(payload, payload);
                            }

                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                payload,
                                effective_meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        }
                        stream_offset = stream_offset.saturating_add(actual_end);
                        buffer.drain(..actual_end);
                    } else {
                        let (effective_meta, checksum_spec): (
                            &DcStr,
                            Option<crate::encapsulation::ChecksumSpec>,
                        ) = if let Some(meta) = meta_owned.as_deref() {
                            match crate::encapsulation::parse_metadata_with_policy_and_resolver(
                                meta,
                                policy,
                                tracker.resolver.as_ref(),
                            ) {
                                Ok(parsed) => (meta, parsed.checksum_spec),
                                Err(err) => {
                                    if !options.best_effort {
                                        return Err(
                                            DcMixedError::InvalidMetadata {
                                                offset: enc_start,
                                                message: format!("{err:#}"),
                                            }
                                            .into(),
                                        );
                                    }
                                    log.warn(&format!(
                                        "Invalid encapsulation metadata at offset {enc_start} ({err:#}); preserving raw payload"
                                    ));
                                    (&empty_meta, None)
                                }
                            }
                        } else {
                            (&empty_meta, None)
                        };

                        if is_v1
                            && !options.best_effort
                            && tracker.has_active_section()
                        {
                            let meta_dctf = effective_meta.as_bytes();
                            let mut dst_hdr = Vec::with_capacity(
                                ENCAP_META_LEN_END
                                    .saturating_add(meta_dctf.len()),
                            );
                            dst_hdr.extend_from_slice(&DC_203_BYTES);
                            dst_hdr.push(TYPE_BINARY_METADATA);
                            dst_hdr.extend_from_slice(&size_buf);
                            dst_hdr.extend_from_slice(
                                &u128::try_from(meta_dctf.len())?.to_be_bytes(),
                            );
                            dst_hdr.extend_from_slice(meta_dctf);
                            if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                tracker
                                    .update_active_sections(src_hdr, &dst_hdr);
                            }
                        }

                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        let mut hasher = checksum_spec.as_ref().map(|spec| {
                            ctb_formats_checksum::StreamingHasher::new(
                                spec.algorithm,
                            )
                        });
                        let resolver = tracker.resolver.clone();
                        stream_large_encapsulation_to_chars(
                            reader,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            effective_meta,
                            policy,
                            resolver.as_ref(),
                            hasher.as_mut(),
                            (is_v1 && !options.best_effort)
                                .then_some(&mut tracker),
                            &mut stream_offset,
                            options,
                            &mut log,
                            &mut on_char,
                        )?;
                        if let (Some(h), Some(spec)) = (hasher, checksum_spec) {
                            let actual_digest = h.finalize();
                            if actual_digest != spec.expected_digest {
                                if !options.best_effort {
                                    return Err(DcMixedError::InvalidMetadata {
                                        offset: enc_start,
                                        message: format!(
                                            "Encapsulation checksum mismatch ({:?})",
                                            spec.algorithm
                                        ),
                                    }
                                    .into());
                                }
                                log.warn(&format!(
                                    "Encapsulation checksum mismatch ({:?}) at offset {enc_start}",
                                    spec.algorithm
                                ));
                            }
                        }
                    }
                }
                _ => unreachable!(),
            }
        } else {
            let mut pos = 0usize;
            let mut dctf_buf = [0u8; 24];
            while pos < buffer.len() {
                let Some(slice) = buffer.get(pos..) else {
                    break;
                };
                if pos > 0 && !had_valid_initial_header && options.best_effort {
                    if !eof_reached
                        && slice.len() < DCMM_HEADER_LEN
                        && (slice.starts_with(&DCMM_MAGIC)
                            || DCMM_MAGIC.starts_with(slice))
                    {
                        break;
                    }
                    if slice.len() >= DCMM_HEADER_LEN
                        && slice.get(..5) == Some(DCMM_MAGIC.as_slice())
                        && (slice.get(5..21) == Some(DCMM_UUID.as_slice())
                            || slice.get(5..21)
                                == Some(DCMM_UUID_V1.as_slice()))
                    {
                        break;
                    }
                }
                if pos > 0
                    && !escaped
                    && (slice.starts_with(dc203_bytes)
                        || (!eof_reached && dc203_bytes.starts_with(slice)))
                {
                    break;
                }
                let decoded = if is_v1 {
                    decode_utf_8e_128_buf(slice)
                } else {
                    decode_dctf_buf(slice)
                };
                if let Some((val, char_len)) = decoded {
                    let ch = DcChar(val);
                    escaped = !escaped
                        && ch.fills_role_with(
                            DcRole::Escape,
                            tracker.resolver.as_ref(),
                        );
                    if is_v1 && !options.best_effort {
                        let dctf_len = encode_dctf_buf(&mut dctf_buf, val);
                        if let (Some(src_char), Some(dst_char)) =
                            (slice.get(..char_len), dctf_buf.get(..dctf_len))
                        {
                            tracker.on_char(
                                ch,
                                src_char,
                                dst_char,
                                stream_offset.saturating_add(pos),
                            )?;
                        }
                    }
                    on_char(ch)?;
                    pos = pos.saturating_add(char_len);
                } else {
                    if !eof_reached && slice.len() < 24 {
                        break;
                    }
                    escaped = false;
                    let err_len = if is_v1 {
                        determine_utf_8e_128_error_len(slice)
                    } else {
                        determine_dctf_error_len(slice)
                    };
                    if !options.best_effort {
                        return Err(DcMixedError::InvalidUtf8e128 {
                            offset: stream_offset.saturating_add(pos),
                            source: DcUtfError {
                                valid_up_to: 0,
                                error_len: err_len,
                            },
                        }
                        .into());
                    }
                    if pos > 0 {
                        stream_offset = stream_offset.saturating_add(pos);
                        buffer.drain(..pos);
                        pos = 0;
                    }
                    // Reason for fallback: when error_len is None (incomplete sequence at end of stream), consume remaining bytes in best-effort recovery.
                    let step = err_len
                        .unwrap_or(buffer.len())
                        .max(1)
                        .min(buffer.len());
                    log.warn(&format!(
                        "Invalid {} byte sequence at offset {stream_offset} ({step} bytes); substituting U+FFFD",
                        if is_v1 { "DcUtf" } else { "DcTF" }
                    ));
                    on_char(DcChar::from('\u{FFFD}'))?;
                    stream_offset = stream_offset.saturating_add(step);
                    buffer.drain(..step);
                    continue;
                }
            }

            if pos > 0 {
                stream_offset = stream_offset.saturating_add(pos);
                buffer.drain(..pos);
            } else if eof_reached && !buffer.is_empty() {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidUtf8e128 {
                        offset: stream_offset,
                        source: DcUtfError {
                            valid_up_to: 0,
                            error_len: if is_v1 {
                                determine_utf_8e_128_error_len(&buffer)
                            } else {
                                determine_dctf_error_len(&buffer)
                            },
                        },
                    }
                    .into());
                }
                log.warn(&format!(
                    "Incomplete {} sequence at end of stream (offset {stream_offset})",
                    if is_v1 { "DcUtf" } else { "DcTF" }
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(buffer.len());
                buffer.clear();
            }
        }
    }

    if is_v1 && !options.best_effort {
        tracker.finish()?;
    }

    Ok(log)
}

/// Streams `DcTf` bytes (`is_dcutf = false`) or legacy `DcUtf` bytes
/// (`is_dcutf = true`) from `reader` and yields each decoded [`DcChar`] in
/// bounded `O(1)` memory.
pub fn stream_dctf_or_dcutf_chars_with_options<R: std::io::Read, F>(
    reader: &mut R,
    is_dcutf: bool,
    permissive: bool,
    mut on_char: F,
) -> Result<ctb_formats_utilities::FormatLog>
where
    F: FnMut(DcChar) -> Result<()>,
{
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut buffer: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut eof_reached = false;
    let mut stream_offset = 0usize;

    loop {
        if buffer.len() < 24 && !eof_reached {
            refill_stream_buffer(
                reader,
                &mut buffer,
                64 * 1024,
                &mut eof_reached,
            )?;
        }
        if buffer.is_empty() && eof_reached {
            break;
        }
        let mut pos = 0usize;
        while pos < buffer.len() {
            let Some(slice) = buffer.get(pos..) else {
                break;
            };
            let decoded = if is_dcutf {
                decode_utf_8e_128_buf(slice)
            } else {
                decode_dctf_buf(slice)
            };
            if let Some((val, char_len)) = decoded {
                on_char(DcChar(val))?;
                pos = pos.saturating_add(char_len);
            } else {
                if !eof_reached && slice.len() < 24 {
                    break;
                }
                let err_len = if is_dcutf {
                    determine_utf_8e_128_error_len(slice)
                } else {
                    determine_dctf_error_len(slice)
                };
                if !permissive {
                    let err = DcUtfError {
                        valid_up_to: stream_offset.saturating_add(pos),
                        error_len: err_len,
                    };
                    let label = if is_dcutf { "DcUtf" } else { "DcTF" };
                    bail!(
                        "Input bytes do not conform to valid {label} format: {err}"
                    );
                }
                if pos > 0 {
                    stream_offset = stream_offset.saturating_add(pos);
                    buffer.drain(..pos);
                    pos = 0;
                }
                // Reason for fallback: when error_len is None (incomplete sequence at end of stream), consume remaining bytes in permissive recovery.
                let step = err_len
                    .unwrap_or(buffer.len())
                    .max(1)
                    .min(buffer.len());
                let label = if is_dcutf { "DcUtf" } else { "DcTF" };
                log.import_warning(
                    u64::try_from(stream_offset)?,
                    &format!(
                        "Invalid {label} sequence ({step} bytes) at offset {stream_offset}; substituting U+FFFD"
                    ),
                );
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(step);
                buffer.drain(..step);
                continue;
            }
        }
        if pos > 0 {
            stream_offset = stream_offset.saturating_add(pos);
            buffer.drain(..pos);
        } else if eof_reached && !buffer.is_empty() {
            let err_len = if is_dcutf {
                determine_utf_8e_128_error_len(&buffer)
            } else {
                determine_dctf_error_len(&buffer)
            };
            if !permissive {
                let err = DcUtfError {
                    valid_up_to: stream_offset,
                    error_len: err_len,
                };
                let label = if is_dcutf { "DcUtf" } else { "DcTF" };
                bail!(
                    "Input bytes do not conform to valid {label} format: {err}"
                );
            }
            let step = buffer.len();
            let label = if is_dcutf { "DcUtf" } else { "DcTF" };
            log.import_warning(
                u64::try_from(stream_offset)?,
                &format!(
                    "Invalid {label} sequence ({step} bytes) at offset {stream_offset}; substituting U+FFFD"
                ),
            );
            on_char(DcChar::from('\u{FFFD}'))?;
            stream_offset = stream_offset.saturating_add(step);
            buffer.clear();
        }
    }

    Ok(log)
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
    fn test_legacy_codec_conversion_fixture() -> Result<()> {
        let mut legacy = vec![
            0x44, 0x63, 0x4d, 0x4d, 0x00, 0xd5, 0xab, 0x81, 0x9e, 0x9b, 0x8e,
            0x4d, 0x61, 0xad, 0xbc, 0x93, 0x3e, 0x88, 0x51, 0xe7, 0x9a, 0x41,
            0xff, 0x87, 0x81, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xff, 0x84,
            0x84, 0x90, 0x83, 0x8b, 0x00,
        ];
        legacy.extend_from_slice(&3u128.to_be_bytes());
        legacy.extend_from_slice(&[0xff, 0x80, 0x41, 0x42]);

        let mut expected = vec![
            0x44, 0x63, 0x4d, 0x4d, 0x00, 0xb0, 0x32, 0x7a, 0x84, 0xb7, 0x45,
            0x49, 0x2c, 0xb3, 0x9d, 0x77, 0xc2, 0x82, 0x7e, 0x3a, 0x6f, 0x41,
            0xff, 0x81, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xf4, 0x90, 0x83,
            0x8b, 0x02,
        ];
        expected.extend_from_slice(&3u128.to_be_bytes());
        expected.extend_from_slice(&0u128.to_be_bytes());
        expected.extend_from_slice(&[0xff, 0x80, 0x41, 0x42]);

        let (converted, _) = dcmm1_to_dcmstring(&legacy)?;
        assert_eq!(converted.as_bytes(), expected);

        let mut malformed = legacy[..21].to_vec();
        malformed.extend_from_slice(&[0xe1, 0x80, 0x41]);
        let error = dcmm1_to_dcmstring(&malformed).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<DcMixedError>(),
            Some(DcMixedError::InvalidUtf8e128 { offset: 21, .. })
        ));

        let options = DcmmStreamOptions { best_effort: true };
        let (recovered, log) =
            dcmm1_to_dcmstring_with_options(&malformed, &options)?;
        assert_eq!(recovered.payload_bytes(), &[0xef, 0xbf, 0xbd, 0x41]);
        assert!(log.has_warnings());

        malformed.pop();
        let (recovered, log) =
            dcmm1_to_dcmstring_with_options(&malformed, &options)?;
        assert_eq!(recovered.payload_bytes(), &[0xef, 0xbf, 0xbd]);
        assert!(log.has_warnings());
        Ok(())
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
    fn test_conversion_rejects_unrepresentable_dc_sequences() -> Result<()> {
        let mut text = DcString::new();
        for dc in [314, 999, 203, 127] {
            text.push(DcChar::from_short(dc));
        }
        DcMstring::from_dc_string(&text).unwrap_err();
        Ok(())
    }

    #[crate::ctb_test]
    fn test_conversion_preserves_checksum_metadata() -> Result<()> {
        let mut mixed = DcMstring::new();
        mixed.push_binary_with_sha256(b"payload").unwrap();
        validate_dcmst(mixed.as_bytes())?;
        let text = mixed.to_dc_string()?;
        let restored = DcMstring::from_dc_string(&text)?;
        validate_dcmst(restored.as_bytes())?;
        assert_eq!(restored.as_bytes(), mixed.as_bytes());
        assert!(restored.chunks().all(|chunk| chunk.verify_checksum()));
        assert_eq!(restored.to_dc_string()?.as_bytes(), text.as_bytes());
        let (bytes, _) = crate::converters::utf8::dcmstring_to_dcutf(&mixed)?;
        let (imported, _) =
            crate::converters::utf8::dcutf_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) =
            crate::converters::dctext::dcmstring_to_dctext(&mixed)?;
        let (imported, _) =
            crate::converters::dctext::dctext_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) = crate::converters::dcts::dcmstring_to_dcts(&mixed)?;
        let (imported, _) = crate::converters::dcts::dcts_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) = crate::converters::dcal::dcmstring_to_dcal(&mixed)?;
        let (imported, _) = crate::converters::dcal::dcal_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) = crate::converters::eite::dcmstring_to_dcil(&mixed)?;
        let (imported, _) = crate::converters::eite::dcil_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let mut binary = DcMstring::new();
        binary.push_binary(b"payload");
        let (exported, _) =
            crate::converters::utf8::dcmstring_to_dcutf(&binary)?;
        let (imported, _) =
            crate::converters::utf8::dcutf_to_dcmstring(&exported)?;
        assert_eq!(imported.as_bytes(), binary.as_bytes());
        Ok(())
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

    struct OneByteReader<'a> {
        slice: &'a [u8],
    }

    impl std::io::Read for OneByteReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.slice.is_empty() || buf.is_empty() {
                return Ok(0);
            }
            if let Some(first) = self.slice.first().copied() {
                if let Some(target) = buf.first_mut() {
                    *target = first;
                }
                self.slice = self.slice.get(1..).unwrap_or(&[]);
                Ok(1)
            } else {
                Ok(0)
            }
        }
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_strict_success() -> Result<()> {
        // 1. Empty document
        let empty = DcMstring::new();
        let mut out = Vec::new();
        let written =
            validate_and_copy_dcmm_stream(&mut empty.as_bytes(), &mut out)?;
        assert_eq!(written, 21);
        assert_eq!(out, empty.as_bytes());

        // 2. Text only document
        let mut text_doc = DcMstring::new();
        text_doc.push_str("Hello, world! Unicode: 🚀 — DcText streaming test.");
        let mut out = Vec::new();
        let written =
            validate_and_copy_dcmm_stream(&mut text_doc.as_bytes(), &mut out)?;
        assert_eq!(written, u64::try_from(text_doc.len())?);
        assert_eq!(out, text_doc.as_bytes());

        // 3. Document with binary payloads: unchecksummed, metadata sha256, type 3 sha256
        let mut mixed = DcMstring::new();
        mixed.push_str("Text preamble\n");
        mixed.push_binary(b"Binary payload 1");
        mixed.push_str("\nMiddle text\n");
        mixed.push_binary_with_sha256(b"Sha256 payload 2")?;
        mixed.push_str("\nTrailing text\n");

        // Add a TYPE_BINARY_SHA256 chunk manually to verify type 3 streaming
        let raw_type3_payload = b"Direct SHA256 binary 3";
        let sha_digest = ctb_formats_checksum::sha256(raw_type3_payload);
        let mut mixed_bytes = mixed.into_bytes();
        mixed_bytes.extend_from_slice(&DC_203_BYTES);
        mixed_bytes.push(TYPE_BINARY_SHA256);
        mixed_bytes.extend_from_slice(
            &u128::try_from(raw_type3_payload.len())?.to_be_bytes(),
        );
        mixed_bytes.extend_from_slice(&sha_digest);
        mixed_bytes.extend_from_slice(raw_type3_payload);

        let mut out = Vec::new();
        let written = validate_and_copy_dcmm_stream(
            &mut mixed_bytes.as_slice(),
            &mut out,
        )?;
        assert_eq!(written, u64::try_from(mixed_bytes.len())?);
        assert_eq!(out, mixed_bytes);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_strict_failures() -> Result<()> {
        let mut out = Vec::new();

        // Header too short
        let err =
            validate_and_copy_dcmm_stream(&mut b"short".as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(*dc_err, DcMixedError::TooShort { len: 5 });

        // Invalid magic
        let mut bad_magic = [0u8; 21];
        bad_magic[..5].copy_from_slice(b"BADMM");
        bad_magic[5..].copy_from_slice(&DCMM_UUID);
        let err =
            validate_and_copy_dcmm_stream(&mut bad_magic.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(*dc_err, DcMixedError::InvalidMagic { found: *b"BADMM" });

        // Invalid UUID
        let mut bad_uuid = [0u8; 21];
        bad_uuid[..5].copy_from_slice(&DCMM_MAGIC);
        let err =
            validate_and_copy_dcmm_stream(&mut bad_uuid.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(*dc_err, DcMixedError::InvalidUuid { .. }));

        // Invalid UTF-8e-128 sequence in text
        let mut bad_text = DcMstring::new().into_bytes();
        bad_text.extend_from_slice(b"Valid text\x80Invalid byte");
        let err =
            validate_and_copy_dcmm_stream(&mut bad_text.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::InvalidUtf8e128 { offset: 31, .. }
        ));

        // Incomplete UTF-8e-128 sequence at EOF
        let mut incomplete_text = DcMstring::new().into_bytes();
        incomplete_text.extend_from_slice(b"Valid text\xC2"); // C2 needs continuation byte
        let err = validate_and_copy_dcmm_stream(
            &mut incomplete_text.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::InvalidUtf8e128 { offset: 31, .. }
        ));

        // Unsupported legacy encapsulation type 1
        let mut legacy_1 = DcMstring::new().into_bytes();
        legacy_1.extend_from_slice(&DC_203_BYTES);
        legacy_1.push(1);
        legacy_1.extend_from_slice(&10u128.to_be_bytes());
        legacy_1.extend_from_slice(b"0123456789");
        let err =
            validate_and_copy_dcmm_stream(&mut legacy_1.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(
            *dc_err,
            DcMixedError::UnsupportedLegacyType {
                offset: 25,
                type_byte: 1
            }
        );

        // Unsupported legacy encapsulation type 4
        let mut legacy_4 = DcMstring::new().into_bytes();
        legacy_4.extend_from_slice(&DC_203_BYTES);
        legacy_4.push(4);
        legacy_4.extend_from_slice(&10u128.to_be_bytes());
        legacy_4.extend_from_slice(&[0u8; 32]);
        legacy_4.extend_from_slice(b"0123456789");
        let err =
            validate_and_copy_dcmm_stream(&mut legacy_4.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(
            *dc_err,
            DcMixedError::UnsupportedLegacyType {
                offset: 25,
                type_byte: 4
            }
        );

        // Unknown encapsulation type byte
        let mut unknown_type = DcMstring::new().into_bytes();
        unknown_type.extend_from_slice(&DC_203_BYTES);
        unknown_type.push(99);
        unknown_type.extend_from_slice(&5u128.to_be_bytes());
        unknown_type.extend_from_slice(b"12345");
        let err = validate_and_copy_dcmm_stream(
            &mut unknown_type.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(
            *dc_err,
            DcMixedError::InvalidEncapsulationType {
                offset: 25,
                type_byte: 99
            }
        );

        // Truncated encapsulation payload
        let mut truncated_payload = DcMstring::new().into_bytes();
        truncated_payload.extend_from_slice(&DC_203_BYTES);
        truncated_payload.push(TYPE_BINARY);
        truncated_payload.extend_from_slice(&100u128.to_be_bytes());
        truncated_payload.extend_from_slice(b"only 10 bytes");
        let err = validate_and_copy_dcmm_stream(
            &mut truncated_payload.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::TruncatedEncapsulation {
                offset: 21,
                expected: 121,
                ..
            }
        ));

        // Checksum mismatch in type 3 (TYPE_BINARY_SHA256)
        let payload = b"Hello binary";
        let mut bad_sha3 = DcMstring::new().into_bytes();
        bad_sha3.extend_from_slice(&DC_203_BYTES);
        bad_sha3.push(TYPE_BINARY_SHA256);
        bad_sha3
            .extend_from_slice(&u128::try_from(payload.len())?.to_be_bytes());
        bad_sha3.extend_from_slice(&[0xEEu8; 32]); // wrong sha
        bad_sha3.extend_from_slice(payload);
        let err =
            validate_and_copy_dcmm_stream(&mut bad_sha3.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::ChecksumMismatch { offset: 21, .. }
        ));

        // Checksum mismatch in type 2 (TYPE_BINARY_METADATA)
        let mut doc = DcMstring::new();
        doc.push_binary_with_sha256(b"original payload")?;
        let mut corrupted_meta = doc.into_bytes();
        let last_idx = corrupted_meta.len().saturating_sub(1);
        if let Some(b) = corrupted_meta.get_mut(last_idx) {
            *b ^= 0xFF;
        }
        let err = validate_and_copy_dcmm_stream(
            &mut corrupted_meta.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::InvalidMetadata { offset: 21, .. }
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_best_effort() -> Result<()> {
        let best_effort_opts = DcmmStreamOptions { best_effort: true };

        // 1. Corrupted header is synthesized
        let bad_header_data = b"NOT_A_VALID_HEADER___rest of stream".to_vec();
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut bad_header_data.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert!(out.starts_with(&DCMM_MAGIC));
        assert!(written >= 21);

        // 2. Corrupted UTF-8e-128 sequence replaces invalid bytes with \u{FFFD}
        let mut bad_text = DcMstring::new().into_bytes();
        bad_text.extend_from_slice(b"Pre\x80Post");
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut bad_text.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert_eq!(written, u64::try_from(out.len())?);
        let out_str = String::from_utf8_lossy(&out[21..]);
        assert!(out_str.contains("Pre\u{FFFD}Post"));

        // 3. Checksum mismatch in best-effort mode streams payload and logs warning
        let payload = b"Corrupted checksum payload";
        let mut bad_sha = DcMstring::new().into_bytes();
        bad_sha.extend_from_slice(&DC_203_BYTES);
        bad_sha.push(TYPE_BINARY_SHA256);
        bad_sha
            .extend_from_slice(&u128::try_from(payload.len())?.to_be_bytes());
        bad_sha.extend_from_slice(&[0x11u8; 32]); // wrong checksum
        bad_sha.extend_from_slice(payload);
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut bad_sha.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert_eq!(written, u64::try_from(bad_sha.len())?);
        assert_eq!(out, bad_sha);

        // 4. Truncated payload in best-effort mode copies available bytes and logs warning
        let mut truncated = DcMstring::new().into_bytes();
        truncated.extend_from_slice(&DC_203_BYTES);
        truncated.push(TYPE_BINARY);
        truncated.extend_from_slice(&1000u128.to_be_bytes()); // claims 1000 bytes
        truncated.extend_from_slice(b"actual payload only 23 bytes");
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut truncated.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert_eq!(written, u64::try_from(truncated.len())?);
        assert_eq!(out, truncated);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_fragmented_reads() -> Result<()> {
        let mut mixed = DcMstring::new();
        mixed.push_str("Fragmented text chunk 1\n");
        mixed.push_binary(b"Fragmented binary payload 1");
        mixed.push_str("\nFragmented text chunk 2 with Unicode 🦀 emoji\n");
        mixed.push_binary_with_sha256(
            b"Fragmented checksummed binary payload 2",
        )?;
        mixed.push_str("\nFinal footer\n");

        let input_bytes = mixed.into_bytes();
        let mut reader = OneByteReader {
            slice: &input_bytes,
        };
        let mut out = Vec::new();

        let written = validate_and_copy_dcmm_stream(&mut reader, &mut out)?;
        assert_eq!(written, u64::try_from(input_bytes.len())?);
        assert_eq!(out, input_bytes);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dcmm1_and_dcmstring_checksummed_section_conversion() -> Result<()> {
        use ctb_formats_dcdata::dc::{
            DC_BEGIN_CHECKSUMMED_SECTION, DC_BEGIN_KV_MAP, DC_BEGIN_KV_PAIR,
            DC_BOOLEAN_FALSE, DC_BOOLEAN_TRUE, DC_END_CHECKSUMMED_SECTION,
            DC_END_KV_MAP, DC_END_KV_PAIR, DC_LIST_ELEMENT_SEPARATOR,
            DC_SECTION_DIGEST,
        };
        const DC_TYPE_WILDCARD: DcChar = DcChar::from_short(275);

        let mut doc = DcMstring::new();
        doc.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let body_start = doc.len();
        doc.push_char(DC_BEGIN_KV_MAP);
        doc.push_char(DC_TYPE_WILDCARD);
        doc.push_char(DC_TYPE_WILDCARD);
        doc.push_char(DC_BEGIN_KV_PAIR);
        doc.push_char(DC_BOOLEAN_TRUE);
        doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        doc.push_char(DC_BOOLEAN_FALSE);
        doc.push_char(DC_END_KV_PAIR);
        doc.push_char(DC_END_KV_MAP);
        let body_end = doc.len();
        doc.push_char(DC_END_CHECKSUMMED_SECTION);
        let digest =
            ctb_formats_checksum::sha256(&doc.as_bytes()[body_start..body_end]);
        doc.push_char(DC_SECTION_DIGEST);
        doc.push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;

        crate::navigator::validate_dc_mixed_strict(&doc)?;

        let (dcmm1_bytes, _) = dcmstring_to_dcmm1(&doc)?;
        // DcMixed1 uses 6-byte DcUtf sequences for short Dcs instead of 4-byte DcTF sequences,
        // so the serialized section body is longer in DcMixed1 than in DcMixed2.
        assert!(dcmm1_bytes.len() > doc.len());

        let (restored, _) = dcmm1_to_dcmstring(&dcmm1_bytes)?;
        crate::navigator::validate_dc_mixed_strict(&restored)?;
        assert_eq!(restored.as_bytes(), doc.as_bytes());

        // Also verify bounded-memory streaming of DcMixed1 (with 1-byte fragmented reads)
        // produces the exact same DcMixed2 output and recomputed section checksum.
        let mut one_byte_reader = OneByteReader {
            slice: &dcmm1_bytes,
        };
        let mut streamed_out = Vec::new();
        let written = validate_and_copy_dcmm_stream(
            &mut one_byte_reader,
            &mut streamed_out,
        )?;
        assert_eq!(written, u64::try_from(doc.len())?);
        assert_eq!(streamed_out.as_slice(), doc.as_bytes());

        // Tamper with the last byte of the digest in DcMixed1 and verify
        // dcmm1_to_dcmstring rejects the corrupted section checksum.
        let mut corrupted_dcmm1 = dcmm1_bytes.clone();
        let last_dcmm1 = corrupted_dcmm1.len() - 1;
        corrupted_dcmm1[last_dcmm1] ^= 0xFF;
        let err = dcmm1_to_dcmstring(&corrupted_dcmm1).unwrap_err();
        assert!(
            format!("{err:#}").contains("Section checksum mismatch"),
            "unexpected error: {err:#}"
        );

        // Tamper with the last byte of the digest in DcMstring and verify
        // dcmstring_to_dcmm1 rejects the corrupted section checksum.
        let mut corrupted_doc_bytes = doc.as_bytes().to_vec();
        let last_v2 = corrupted_doc_bytes.len() - 1;
        corrupted_doc_bytes[last_v2] ^= 0xFF;
        let corrupted_doc = DcMstring::from_bytes(corrupted_doc_bytes)?;
        let err_v2 = dcmstring_to_dcmm1(&corrupted_doc).unwrap_err();
        assert!(
            format!("{err_v2:#}").contains("Section checksum mismatch"),
            "unexpected error: {err_v2:#}"
        );

        // Build a section with an unsupported digest algorithm (Md5, format Dc 217) and verify
        // dcmstring_to_dcmm1 rejects it explicitly.
        let mut unsupported_doc = DcMstring::new();
        unsupported_doc.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        unsupported_doc.push_char(DC_BOOLEAN_TRUE);
        unsupported_doc.push_char(DC_END_CHECKSUMMED_SECTION);
        unsupported_doc.push_char(DC_SECTION_DIGEST);
        unsupported_doc.push_checksum(DcChar::from_format(217), &[0u8; 16])?;
        dcmstring_to_dcmm1(&unsupported_doc).unwrap_err();

        // Quoted checksummed section inside a literal frame (260..261) must also have
        // its digest verified and recomputed across DcMixed2 <-> DcMixed1 conversion.
        let mut quoted_doc = DcMstring::new();
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_BEGIN_LITERAL);
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_BEGIN_TYPE_DEF);
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_STRING);
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_END_TYPE_DEF);
        quoted_doc.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let quoted_body_start = quoted_doc.len();
        quoted_doc.push_char(DC_BOOLEAN_TRUE);
        let quoted_body_end = quoted_doc.len();
        let quoted_digest = ctb_formats_checksum::sha256(
            &quoted_doc.as_bytes()[quoted_body_start..quoted_body_end],
        );
        quoted_doc.push_char(DC_END_CHECKSUMMED_SECTION);
        quoted_doc.push_char(DC_SECTION_DIGEST);
        quoted_doc.push_checksum(
            ctb_utilities::format_id::DC_SHA256,
            &quoted_digest,
        )?;
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_END_LITERAL);

        let (quoted_dcmm1, _) = dcmstring_to_dcmm1(&quoted_doc)?;
        assert_ne!(quoted_dcmm1.as_slice(), quoted_doc.as_bytes());
        let (quoted_roundtrip, _) = dcmm1_to_dcmstring(&quoted_dcmm1)?;
        assert_eq!(quoted_roundtrip.as_bytes(), quoted_doc.as_bytes());

        // Unclosed inner container inside a checksummed section must fail conversion
        // rather than truncating the container stack and hashing a partial span.
        let mut unclosed_inner = DcMstring::new();
        unclosed_inner.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let unclosed_start = unclosed_inner.len();
        unclosed_inner.push_char(ctb_formats_dcdata::dc::DC_BEGIN_LIST);
        unclosed_inner.push_char(DC_BOOLEAN_TRUE);
        let unclosed_end = unclosed_inner.len();
        let unclosed_digest = ctb_formats_checksum::sha256(
            &unclosed_inner.as_bytes()[unclosed_start..unclosed_end],
        );
        unclosed_inner.push_char(DC_END_CHECKSUMMED_SECTION);
        unclosed_inner.push_char(DC_SECTION_DIGEST);
        unclosed_inner.push_checksum(
            ctb_utilities::format_id::DC_SHA256,
            &unclosed_digest,
        )?;
        dcmstring_to_dcmm1(&unclosed_inner).unwrap_err();

        Ok(())
    }

    #[crate::ctb_test]
    fn test_navigator_dcmm1_file_read_span_as_mstring() -> Result<()> {
        use ctb_formats_dcdata::dc::{DC_BEGIN_IDENTIFIER, DC_END_IDENTIFIER};

        let mut doc = DcMstring::new();
        doc.push_char(DC_BEGIN_IDENTIFIER);
        doc.push_str("legacy_span");
        doc.push_char(DC_END_IDENTIFIER);

        let (dcmm1_bytes, _) = dcmstring_to_dcmm1(&doc)?;
        let temp_dir = tempfile::tempdir()?;
        let file_path = temp_dir.path().join("legacy.dcmm");
        std::fs::write(&file_path, &dcmm1_bytes)?;

        let file = std::fs::File::open(&file_path)?;
        let mut nav =
            crate::navigator::DcDocumentNavigator::from_dcmm_file(file, 0)?;
        assert!(nav.is_v1_encoding());
        let stub = nav
            .next_sibling_stub(&crate::DcProjectionPolicy::strict())?
            .expect("Expected identifier stub");
        let span_mstr = nav.read_span_as_mstring(stub.outer_span)?;
        assert_eq!(span_mstr.payload_bytes(), doc.payload_bytes());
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
}
