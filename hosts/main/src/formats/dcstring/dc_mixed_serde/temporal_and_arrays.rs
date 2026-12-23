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

//! Codec implementations for temporal types (`DcEpochTimestamp`, `SystemTime`, `Duration`), `[T; N]` arrays, and roundtrip helpers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

fn duration_from_nanos(nanos: u128) -> Result<Duration> {
    let secs = u64::try_from(
        nanos
            .checked_div(1_000_000_000)
            .context("Division failed")?,
    )
    .context("secs")?;
    let sub_nanos = u32::try_from(
        nanos.checked_rem(1_000_000_000).context("Modulo failed")?,
    )
    .context("sub_nanos")?;
    Ok(Duration::new(secs, sub_nanos))
}

fn system_time_from_signed_nanos(nanos: i128) -> Result<SystemTime> {
    let dur = duration_from_nanos(nanos.unsigned_abs())?;
    if nanos >= 0 {
        std::time::UNIX_EPOCH
            .checked_add(dur)
            .context("SystemTime overflow")
    } else {
        std::time::UNIX_EPOCH
            .checked_sub(dur)
            .context("SystemTime underflow")
    }
}

fn extract_temporal_format_and_arg(
    ctx: &DcProjectionContext<'_, '_>,
    node_id: NodeId,
    roles: &[DcRole],
    label: &str,
) -> Result<(FormatId, NodeId)> {
    let node = ctx.node(node_id)?;
    if let DcSyntaxKind::Container {
        opener, children, ..
    } = &node.kind
        && roles.iter().any(|&r| ctx.token_fills_role(*opener, r))
    {
        let Some(&first_child) = children.first() else {
            bail!("Empty {label} ({opener})");
        };
        let first = ctx.node(first_child)?;
        let Some((tag_ch, arg_id)) = (match &first.kind {
            DcSyntaxKind::Tagged { tag, args } => {
                Some((*tag, args.first().copied()))
            }
            DcSyntaxKind::Atom(ch) => Some((*ch, children.get(1).copied())),
            _ => None,
        }) else {
            bail!("Expected format token in {label}");
        };
        let fid = FormatId::from_dc_id(ctx.canonical_token(tag_ch).0)
            .with_context(|| format!("Expected format token in {label}"))?;
        let num_id = arg_id.with_context(|| {
            format!("Missing number after format token in {label}")
        })?;
        return Ok((fid, num_id));
    }
    bail!("Expected {label}, found {:?}", node.kind)
}

fn decode_temporal_with_preferred_format<T>(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
    roles: &[DcRole],
    preferred_fid: FormatId,
    label: &str,
    mut decode_fn: impl FnMut(
        &mut DcProjectionContext<'_, '_>,
        FormatId,
        NodeId,
    ) -> Result<T>,
) -> Result<T> {
    let mut candidates = ctx.transparent_candidates(node_id)?;
    if candidates.len() > 1 {
        candidates.sort_by_key(|&cand_id| {
            let is_preferred =
                extract_temporal_format_and_arg(ctx, cand_id, roles, label)
                    .is_ok_and(|(fid, _)| fid == preferred_fid);
            u8::from(!is_preferred)
        });
    }
    ctx.decode_candidates(&candidates, |ctx, cand_id| {
        let (fid, num_id) =
            extract_temporal_format_and_arg(ctx, cand_id, roles, label)?;
        decode_fn(ctx, fid, num_id)
    })
}

/// Platform-independent Unix epoch timestamp with exact 1-nanosecond
/// resolution (`sec` signed seconds since `1970-01-01T00:00:00Z` and `nsec`
/// in `0..1_000_000_000`).
///
/// Unlike [`SystemTime`], which on Windows wraps `FILETIME` (`100 ns`
/// resolution, `>= 1601-01-01`), `DcEpochTimestamp` preserves full nanosecond
/// precision and arbitrary `i64` epoch seconds across all host platforms when
/// serializing and deserializing `Dc 390..391` time moments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DcEpochTimestamp {
    pub sec: i64,
    pub nsec: u32,
}

impl DcEpochTimestamp {
    pub const UNIX_EPOCH: Self = Self { sec: 0, nsec: 0 };

    pub fn new(sec: i64, nsec: u32) -> Result<Self> {
        ensure!(
            nsec < 1_000_000_000,
            "Invalid timestamp nanoseconds: {nsec}"
        );
        Ok(Self { sec, nsec })
    }

    pub fn to_signed_nanos(self) -> Result<i128> {
        ensure!(
            self.nsec < 1_000_000_000,
            "Invalid timestamp nanoseconds: {}",
            self.nsec
        );
        i128::from(self.sec)
            .checked_mul(1_000_000_000)
            .and_then(|base| base.checked_add(i128::from(self.nsec)))
            .context("Timestamp nanoseconds overflow i128")
    }

    pub fn from_signed_nanos(nanos: i128) -> Result<Self> {
        let sec_i128 = nanos
            .checked_div_euclid(1_000_000_000)
            .context("Timestamp seconds division overflow")?;
        let rem_i128 = nanos
            .checked_rem_euclid(1_000_000_000)
            .context("Timestamp nanoseconds remainder overflow")?;
        let sec = i64::try_from(sec_i128)
            .context("Timestamp seconds out of i64 range")?;
        let nsec = u32::try_from(rem_i128)
            .context("Timestamp subsecond nanoseconds out of u32 range")?;
        Ok(Self { sec, nsec })
    }
}

impl DcForgivingDefault for DcEpochTimestamp {
    fn dc_forgiving_default() -> Self {
        Self::UNIX_EPOCH
    }
}

fn encode_time_moment_signed_nanos(
    nanos: i128,
    mst: &mut crate::DcWriter<'_>,
) -> Result<()> {
    mst.push_char(DC_BEGIN_TIME_MOMENT)?;
    mst.push_char(format_dc_char(FormatId::NsSinceEpoch)?)?;
    nanos.encode_dc_mixed_to(mst)?;
    mst.push_char(DC_END_TIME_MOMENT)?;
    Ok(())
}

fn decode_time_moment_signed_nanos(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
    type_name: &str,
) -> Result<i128> {
    let label = format!("time moment container (Dc 390..391) for {type_name}");
    decode_temporal_with_preferred_format(
        ctx,
        node_id,
        &[DcRole::BeginTimeMoment],
        FormatId::NsSinceEpoch,
        &label,
        |ctx, fid, num_id| match fid {
            FormatId::SecondsSinceEpoch => {
                i128::from(i64::decode_dc_node(ctx, num_id)?)
                    .checked_mul(1_000_000_000)
                    .context("Seconds to nanoseconds overflow")
            }
            FormatId::NsSinceEpoch => i128::decode_dc_node(ctx, num_id),
            _ => bail!("Unsupported {type_name} format: {fid:?}"),
        },
    )
}

impl DcMixedEncode for DcEpochTimestamp {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        encode_time_moment_signed_nanos(self.to_signed_nanos()?, mst)
    }
}

impl DcMixedDecode for DcEpochTimestamp {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let nanos =
            decode_time_moment_signed_nanos(ctx, node_id, "DcEpochTimestamp")?;
        Self::from_signed_nanos(nanos)
    }
}

impl DcMixedEncode for SystemTime {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        let nanos: i128 = match self.duration_since(std::time::UNIX_EPOCH) {
            Ok(dur) => i128::try_from(dur.as_nanos())?,
            Err(err) => {
                let before = i128::try_from(err.duration().as_nanos())?;
                before.checked_neg().context("Timestamp underflow")?
            }
        };
        encode_time_moment_signed_nanos(nanos, mst)
    }
}

impl DcMixedDecode for SystemTime {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let nanos =
            decode_time_moment_signed_nanos(ctx, node_id, "SystemTime")?;
        system_time_from_signed_nanos(nanos)
    }
}

impl DcMixedEncode for Duration {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        mst.push_char(DC_BEGIN_DATE_MAGNITUDE)?;
        mst.push_char(format_dc_char(FormatId::Nanosecond)?)?;
        self.as_nanos().encode_dc_mixed_to(mst)?;
        mst.push_char(DC_END_DATE_MAGNITUDE)?;
        Ok(())
    }
}

impl DcMixedDecode for Duration {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        decode_temporal_with_preferred_format(
            ctx,
            node_id,
            &[DcRole::BeginDateMagnitude, DcRole::BeginDateDuration],
            FormatId::Nanosecond,
            "duration container (Dc 393..394 or 395..396) for Duration",
            |ctx, fid, num_id| match fid {
                FormatId::Second => {
                    Ok(Duration::from_secs(u64::decode_dc_node(ctx, num_id)?))
                }
                FormatId::Nanosecond => {
                    duration_from_nanos(u128::decode_dc_node(ctx, num_id)?)
                }
                _ => bail!("Unsupported Duration format: {fid:?}"),
            },
        )
    }
}

impl<T: DcMixedEncode, const N: usize> DcMixedEncode for [T; N] {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        self.encode_dc_mixed_to_with_context(
            mst,
            &crate::SharedValueContext::default(),
        )
    }
    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &crate::SharedValueContext,
    ) -> Result<()> {
        for elem in self {
            elem.encode_dc_mixed_to_with_context(mst, context)?;
        }
        Ok(())
    }
}

impl<T: DcMixedDecode, const N: usize> DcMixedDecode for [T; N] {
    fn decode_dc_document(
        ctx: &mut DcProjectionContext<'_, '_>,
        roots: &[NodeId],
    ) -> Result<(Self, usize)> {
        let root = roots
            .first()
            .copied()
            .context("Empty document cannot be decoded into array")?;
        if roots.len() > 1 {
            if let Ok(arr) = Self::decode_dc_node(ctx, root) {
                return Ok((arr, 1));
            }
            let mut items = Vec::with_capacity(N);
            for &root in roots.iter().take(N) {
                items.push(T::decode_dc_node(ctx, root)?);
            }
            let array = items.try_into().map_err(|items: Vec<T>| {
                anyhow!(
                    "Array length mismatch: expected {N}, found {}",
                    items.len()
                )
            })?;
            return Ok((array, N));
        }
        Ok((Self::decode_dc_node(ctx, root)?, 1))
    }

    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let node = ctx.node(node_id)?;
            if let DcSyntaxKind::Container { opener, children, .. } = &node.kind {
                if ctx.token_fills_role(*opener, DcRole::BeginList)
                    || ctx.token_fills_role(*opener, DcRole::BeginFormatRepresentation)
                {
                    let child_slice: &[NodeId] = if ctx.token_fills_role(*opener, DcRole::BeginFormatRepresentation)
                        && children.len() == N.saturating_add(1)
                    {
                        match children.split_first() {
                            Some((_, rest)) => rest,
                            None => &[],
                        }
                    } else {
                        children.as_slice()
                    };
                    let mut items: Vec<T> = Vec::with_capacity(N);
                    for &child_id in child_slice {
                        let child = ctx.node(child_id)?;
                        if let DcSyntaxKind::Atom(ch) = child.kind {
                            if ctx.token_fills_role(ch, DcRole::ListElementSeparator) || ctx.token_fills_role(ch, DcRole::TypeToken) {
                                continue;
                            }
                        }
                        items.push(T::decode_dc_node(ctx, child_id)?);
                    }
                    return items.try_into().map_err(|_| anyhow::anyhow!("Array length mismatch: expected {N}"));
                }
            }
            if let DcSyntaxKind::Tagged { args, .. } = &node.kind {
                if args.len() == N {
                    let mut items: Vec<T> = Vec::with_capacity(N);
                    for &arg_id in args {
                        items.push(T::decode_dc_node(ctx, arg_id)?);
                    }
                    return items.try_into().map_err(|_| anyhow::anyhow!("Array length mismatch: expected {N}"));
                }
            }
            if N == 1 {
                let item = T::decode_dc_node(ctx, node_id)?;
                return vec![item].try_into().map_err(|_| anyhow::anyhow!("Array length mismatch"));
            }
            bail!("Expected container or {N} local elements for [T; {N}], found {:?}", node.kind)
        })
    }
}

// ----------------------------------------------------------------------------
// Universal Verification Harness
// ----------------------------------------------------------------------------

fn assert_dc_roundtrip_inner<T>(original: &T, strict_syntax: bool) -> Result<()>
where
    T: DcMixedEncode + DcMixedDecode + PartialEq + fmt::Debug,
{
    let mut mst = DcMstring::new();
    original.encode_dc_mixed(&mut mst)?;

    if strict_syntax {
        crate::validate_dc_mixed_strict(&mst).context(
            "Strict Dc syntax validation failed during document roundtrip check",
        )?;
    }

    let policy = crate::DcProjectionPolicy::strict();
    let decoded = mst.decode::<T>(&policy).context(
        "Failed to decode struct during DcMixed roundtrip verification",
    )?;

    ensure!(
        *original == decoded,
        "DcMixed roundtrip value mismatch!\nOriginal: {original:#?}\nDecoded:  {decoded:#?}"
    );

    let mut re_encoded = DcMstring::new();
    decoded.encode_dc_mixed(&mut re_encoded)?;
    ensure!(
        mst == re_encoded,
        "DcMixed serialization is not canonical (re-encoding produced different bytes)"
    );

    Ok(())
}

/// Asserts that serializing `original` to `DcMstring` and deserializing it produces
/// an identical instance, and that re-encoding produces byte-identical output.
///
/// Runs unconditionally in both debug and release mode to fail loudly on any
/// loss of semantic fidelity or non-canonical serialization.
///
/// # Errors
/// Returns an error if encoding, decoding, or verification fails.
pub fn assert_dc_roundtrip<T>(original: &T) -> Result<()>
where
    T: DcMixedEncode + DcMixedDecode + PartialEq + fmt::Debug,
{
    assert_dc_roundtrip_inner(original, false)
}

/// Asserts that a document struct serializes into a valid `DcMixed` buffer,
/// conforms strictly to all documented syntax rules from the Dc database,
/// decodes to an identical instance, and re-encodes identically.
///
/// # Errors
/// Returns an error if encoding, syntax validation, decoding, or canonical
/// check fails.
pub fn assert_dc_document_roundtrip<T>(original: &T) -> Result<()>
where
    T: DcMixedEncode + DcMixedDecode + PartialEq + fmt::Debug,
{
    assert_dc_roundtrip_inner(original, true)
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
    use crate::DcMixed;
    use crate::{DcMixedFields, DcProjectionPolicy, DcSource};


    #[crate::ctb_test]
    fn test_array_list_serialization_roundtrip() -> Result<()> {
        let arr_32 = [42u8; 32];
        assert_dc_roundtrip(&arr_32)?;

        let arr_4 = [100u32, 200, 300, 400];
        assert_dc_roundtrip(&arr_4)?;

        // Verify that arr_32 serializes as numbers, not as binary encapsulation
        let mut mst = DcMstring::new();
        arr_32.encode_dc_mixed(&mut mst)?;
        ensure!(!mst.as_bytes().contains(&203));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_pre_1970_system_time_roundtrip() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let pre_epoch = std::time::UNIX_EPOCH
            .checked_sub(Duration::from_secs(86_400))
            .context("Failed to construct pre-1970 SystemTime")?;
        assert_dc_roundtrip(&pre_epoch)?;
        assert_dc_document_roundtrip(&pre_epoch)?;

        // Also test pre-1970 with sub-second nanoseconds
        let pre_epoch_nanos = std::time::UNIX_EPOCH
            .checked_sub(Duration::new(86_400, 123_456_789))
            .context("Failed to construct pre-1970 SystemTime with nanos")?;
        assert_dc_roundtrip(&pre_epoch_nanos)?;

        // Also test SecondsSinceEpoch (f486) with negative seconds
        let mut mst = DcMstring::new();
        mst.push_char(DC_BEGIN_TIME_MOMENT);
        mst.push_char(format_dc_char(FormatId::SecondsSinceEpoch)?);
        (-86_400_i64).encode_dc_mixed(&mut mst)?;
        mst.push_char(DC_END_TIME_MOMENT);
        assert_eq!(mst.decode::<SystemTime>(&strict)?, pre_epoch);
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, crate::DcMixed)]
    enum SampleExtent {
        #[dc(374)]
        Data {
            #[dc(376)]
            offset: u64,
            #[dc(377)]
            length: u64,
        },
        #[dc(375)]
        Hole {
            #[dc(376)]
            offset: u64,
            #[dc(377)]
            length: u64,
        },
    }

    #[derive(Debug, Clone, PartialEq, Eq, crate::DcMixed)]
    #[dc(begin = 317, end = 318)]
    struct SampleExtentAndTimeRecord {
        #[dc(329)]
        modified_time: Option<SystemTime>,
        #[dc(begin = 372, end = 373)]
        extents: Vec<SampleExtent>,
        #[dc(348)]
        nested: Option<Vec<Option<BTreeMap<String, Option<u64>>>>>,
    }

    #[crate::ctb_test]
    fn test_generic_equivalent_and_partially_equivalent_representations()
    -> Result<()> {
        let strict = DcProjectionPolicy::strict();

        // 1. SystemTime and Duration in 397/538 prefer nanosecond resolution when coarse seconds is listed first
        let target_time = std::time::UNIX_EPOCH
            .checked_add(Duration::new(1_700_000_000, 987_654_321))
            .context("Failed to construct target_time")?;
        let mut time_eq = DcMstring::new();
        time_eq.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        time_eq.push_char(DC_BEGIN_LIST);
        time_eq.push_char(DC_TYPE_ANY);
        time_eq.push_char(DC_BEGIN_TIME_MOMENT);
        time_eq.push_char(format_dc_char(FormatId::SecondsSinceEpoch)?);
        1_700_000_000_i64.encode_dc_mixed(&mut time_eq)?;
        time_eq.push_char(DC_END_TIME_MOMENT);
        time_eq.push_char(DC_LIST_ELEMENT_SEPARATOR);
        target_time.encode_dc_mixed(&mut time_eq)?;
        time_eq.push_char(DC_END_LIST);
        assert_eq!(time_eq.decode::<SystemTime>(&strict)?, target_time);

        let target_dur = Duration::new(42, 123_456_789);
        let mut dur_eq = DcMstring::new();
        dur_eq.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        dur_eq.push_char(DC_BEGIN_LIST);
        dur_eq.push_char(DC_TYPE_ANY);
        dur_eq.push_char(DC_BEGIN_DATE_MAGNITUDE);
        dur_eq.push_char(format_dc_char(FormatId::Second)?);
        42_u64.encode_dc_mixed(&mut dur_eq)?;
        dur_eq.push_char(DC_END_DATE_MAGNITUDE);
        dur_eq.push_char(DC_LIST_ELEMENT_SEPARATOR);
        target_dur.encode_dc_mixed(&mut dur_eq)?;
        dur_eq.push_char(DC_END_LIST);
        assert_eq!(dur_eq.decode::<Duration>(&strict)?, target_dur);

        // 2. Bounded Vec<SampleExtent> and enum struct-variant fields wrapped in 397/538
        let expected_extents = vec![
            SampleExtent::Data {
                offset: 0,
                length: 4096,
            },
            SampleExtent::Hole {
                offset: 4096,
                length: 8192,
            },
        ];
        let mut expected_map = BTreeMap::new();
        expected_map.insert("alpha".to_owned(), Some(77_u64));
        let expected_nested = Some(vec![Some(expected_map.clone()), None]);

        let mut rec_doc = DcMstring::new();
        rec_doc.push_char(DcChar::from_short(317));
        // modified_time wrapped in 397 (with an untagged label candidate first) and 561 (coarse seconds first, nanosecond second)
        rec_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "Modified: yesterday".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        rec_doc.push_char(DcChar::from_short(329));
        rec_doc.push_char(DC_OPTIONAL_PRESENT);
        rec_doc.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        rec_doc.push_char(DC_BEGIN_TIME_MOMENT);
        rec_doc.push_char(format_dc_char(FormatId::SecondsSinceEpoch)?);
        1_700_000_000_i64.encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_END_TIME_MOMENT);
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        target_time.encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DC_END_LIST);

        // extents (372..373) where first extent is wrapped in 397 with a non-extent candidate first,
        // and second extent has its variant fields wrapped in 397/561
        rec_doc.push_char(DcChar::from_short(372));
        rec_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "extent_0_label".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        expected_extents[0].encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_END_LIST);

        rec_doc.push_char(DcChar::from_short(375));
        rec_doc.push_char(DcChar::from_short(376));
        rec_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "offset 4096".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        4096_u64.encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DcChar::from_short(377));
        rec_doc.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "8192 bytes".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        8192_u64.encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DcChar::from_short(373));

        // nested Option<Vec<Option<BTreeMap<String, Option<u64>>>>> with 397/561 at multiple levels
        rec_doc.push_char(DcChar::from_short(348));
        rec_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "summary_fallback".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        rec_doc.push_char(DC_OPTIONAL_PRESENT);
        rec_doc.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        999_u64.encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        rec_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "not_an_option".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        rec_doc.push_char(DC_OPTIONAL_PRESENT);
        rec_doc.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        rec_doc.push_char(DC_BEGIN_LIST);
        rec_doc.push_char(DC_TYPE_ANY);
        "not_a_map".encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        expected_map.encode_dc_mixed(&mut rec_doc)?;
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        rec_doc.push_char(DC_OPTIONAL_ABSENT);
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DC_END_LIST);
        rec_doc.push_char(DcChar::from_short(318));

        let decoded = rec_doc.decode::<SampleExtentAndTimeRecord>(&strict)?;
        assert_eq!(
            decoded,
            SampleExtentAndTimeRecord {
                modified_time: Some(target_time),
                extents: expected_extents,
                nested: expected_nested,
            }
        );
        Ok(())
    }
}
