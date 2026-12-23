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

//! Lightweight native runtime primitives (`CtbList<T>`, `GraphSubCtx`, and
//! `GraphSubstituteInstance`) for per-node direct Graph-to-Rust substitutes
//! metered under `WASM_RESOURCE_ACCOUNTING_VERSION = 3`.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::size_of;
use std::rc::Rc;
use std::sync::Arc;

use crate::{
    SubstituteModuleMeta, SubstituteVm, WASM_PAGE_BYTES, WasmLinearMemory,
    WasmSubstituteHost, WasmSubstituteInstance, WasmTrap,
};

const MIN_IO_BUFFER_OFFSET: usize = 64;

/// Immutable, `O(1)`-sliceable and `O(1)`-freezable sequence value (`l/T`, `s`, `dcs`)
/// backed by a reference-counted `Vec<T>` window.
///
/// - `CtbList::empty()` performs zero heap allocations.
/// - `CtbList::from_vec(vec)` freezes a `buf/T` (`Vec<T>`) in `O(1)` without copying elements.
/// - `CtbList::slice_checked` / `slice_total` create sub-windows in `O(1)`.
/// - `CtbList::into_vec_cow` reclaims the underlying `Vec<T>` in `O(1)` when uniquely owned.
pub struct CtbList<T> {
    buf: Option<Arc<Vec<T>>>,
    start: usize,
    len: usize,
}

impl<T> Clone for CtbList<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            buf: self.buf.clone(),
            start: self.start,
            len: self.len,
        }
    }
}

impl<T> Default for CtbList<T> {
    #[inline]
    fn default() -> Self {
        Self::empty()
    }
}

impl<T> CtbList<T> {
    /// Returns an empty `CtbList<T>` with zero heap allocations.
    #[inline]
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            buf: None,
            start: 0,
            len: 0,
        }
    }

    /// Freezes a `Vec<T>` into a `CtbList<T>` in `O(1)` without copying elements.
    #[inline]
    #[must_use]
    pub fn from_vec(vec: Vec<T>) -> Self {
        if vec.is_empty() {
            return Self::empty();
        }
        let len = vec.len();
        Self {
            buf: Some(Arc::new(vec)),
            start: 0,
            len,
        }
    }

    /// Constructs a `CtbList<T>` by cloning `slice` (zero allocation when empty).
    #[inline]
    #[must_use]
    pub fn from_slice(slice: &[T]) -> Self
    where
        T: Clone,
    {
        if slice.is_empty() {
            Self::empty()
        } else {
            Self::from_vec(slice.to_vec())
        }
    }

    /// Number of elements in this list window.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when this list window contains zero elements.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Element count as `u64` matching StageL/StageR `len`.
    #[inline]
    #[must_use]
    pub fn len_u64(&self) -> u64 {
        // Reason for fallback: on hypothetical >64-bit usize targets, lengths above u64::MAX saturate to u64::MAX.
        u64::try_from(self.len).unwrap_or(u64::MAX)
    }

    /// Shared view of the elements in `[start .. start + len]`.
    #[inline]
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        let Some(ref arc) = self.buf else {
            return &[];
        };
        let end = self.start.saturating_add(self.len);
        // Reason for fallback: all CtbList constructors uphold `start + len <= arc.len()`.
        arc.get(self.start..end).unwrap_or(&[])
    }

    /// StageL checked index (`Dc 2545`), trapping with [`WasmTrap::Unreachable`] when out of bounds.
    #[inline]
    pub fn get_checked(&self, idx: u64) -> std::result::Result<&T, WasmTrap> {
        let i = usize::try_from(idx).map_err(|_| WasmTrap::Unreachable)?;
        self.as_slice().get(i).ok_or(WasmTrap::Unreachable)
    }

    /// StageR total index (`Dc 2600`), returning `None` when out of bounds.
    #[inline]
    #[must_use]
    pub fn get_total(&self, idx: u64) -> Option<&T> {
        let i = usize::try_from(idx).ok()?;
        self.as_slice().get(i)
    }

    /// StageL checked `O(1)` subslice (`Dc 2547`), trapping on `start > end` or `end > len`.
    #[inline]
    pub fn slice_checked(
        &self,
        start: u64,
        end: u64,
    ) -> std::result::Result<Self, WasmTrap> {
        if start > end {
            return Err(WasmTrap::Unreachable);
        }
        let s = usize::try_from(start).map_err(|_| WasmTrap::Unreachable)?;
        let e = usize::try_from(end).map_err(|_| WasmTrap::Unreachable)?;
        if e > self.len {
            return Err(WasmTrap::Unreachable);
        }
        let sub_len = e.saturating_sub(s);
        if sub_len == 0 {
            return Ok(Self::empty());
        }
        Ok(Self {
            buf: self.buf.clone(),
            start: self.start.saturating_add(s),
            len: sub_len,
        })
    }

    /// StageR total `O(1)` subslice (`Dc 2601`), clamping indices to `0..=len` and returning
    /// empty when `end <= start`.
    #[inline]
    #[must_use]
    pub fn slice_total(&self, start: u64, end: u64) -> Self {
        // Reason for fallback: indices exceeding usize::MAX clamp to self.len under total slice semantics.
        let s = usize::try_from(start).unwrap_or(self.len).min(self.len);
        // Reason for fallback: indices exceeding usize::MAX clamp to self.len under total slice semantics.
        let e = usize::try_from(end).unwrap_or(self.len).min(self.len);
        if e <= s {
            return Self::empty();
        }
        Self {
            buf: self.buf.clone(),
            start: self.start.saturating_add(s),
            len: e.saturating_sub(s),
        }
    }

    /// Converts this list into an owned `Vec<T>`, reclaiming the underlying buffer in place
    /// without copying when `Arc::strong_count == 1`.
    #[must_use]
    pub fn into_vec_cow(self) -> Vec<T>
    where
        T: Clone,
    {
        if self.len == 0 {
            return Vec::new();
        }
        let Some(arc) = self.buf else {
            return Vec::new();
        };
        match Arc::try_unwrap(arc) {
            Ok(mut vec) => {
                let end = self.start.saturating_add(self.len).min(vec.len());
                vec.truncate(end);
                if self.start > 0 && self.start <= vec.len() {
                    vec.drain(..self.start);
                }
                vec
            }
            Err(shared) => {
                let end = self.start.saturating_add(self.len);
                // Reason for fallback: all CtbList constructors uphold `start + len <= shared.len()`.
                shared.get(self.start..end).unwrap_or(&[]).to_vec()
            }
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for CtbList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), f)
    }
}

impl<T: PartialEq> PartialEq for CtbList<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T: Eq> Eq for CtbList<T> {}

impl<T: PartialOrd> PartialOrd for CtbList<T> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.as_slice().partial_cmp(other.as_slice())
    }
}

impl<T: Ord> Ord for CtbList<T> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}

impl<T: Hash> Hash for CtbList<T> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

/// Constructs a `u128` from little-endian `(lo, hi)` 64-bit limbs without `as` casts.
#[inline(always)]
#[must_use]
pub const fn u128_from_limbs(lo: u64, hi: u64) -> u128 {
    let [l0, l1, l2, l3, l4, l5, l6, l7] = lo.to_le_bytes();
    let [h0, h1, h2, h3, h4, h5, h6, h7] = hi.to_le_bytes();
    u128::from_le_bytes([
        l0, l1, l2, l3, l4, l5, l6, l7, h0, h1, h2, h3, h4, h5, h6, h7,
    ])
}

/// Constructs a two's-complement `i128` from little-endian `(lo, hi)` 64-bit limbs.
#[inline(always)]
#[must_use]
pub const fn i128_from_limbs(lo: u64, hi: u64) -> i128 {
    i128::from_le_bytes(u128_from_limbs(lo, hi).to_le_bytes())
}

/// Extracts the low 64-bit limb of `x`.
#[inline(always)]
#[must_use]
pub const fn u128_lo(x: u128) -> u64 {
    let [b0, b1, b2, b3, b4, b5, b6, b7, ..] = x.to_le_bytes();
    u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7])
}

/// Extracts the high 64-bit limb of `x`.
#[inline(always)]
#[must_use]
pub const fn u128_hi(x: u128) -> u64 {
    let [.., b8, b9, b10, b11, b12, b13, b14, b15] = x.to_le_bytes();
    u64::from_le_bytes([b8, b9, b10, b11, b12, b13, b14, b15])
}

/// Extracts the low 64-bit two's-complement limb of `x`.
#[inline(always)]
#[must_use]
pub const fn i128_lo(x: i128) -> u64 {
    let [b0, b1, b2, b3, b4, b5, b6, b7, ..] = x.to_le_bytes();
    u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7])
}

/// Extracts the high 64-bit two's-complement limb of `x`.
#[inline(always)]
#[must_use]
pub const fn i128_hi(x: i128) -> u64 {
    let [.., b8, b9, b10, b11, b12, b13, b14, b15] = x.to_le_bytes();
    u64::from_le_bytes([b8, b9, b10, b11, b12, b13, b14, b15])
}

/// Replaces the low 64-bit limb of `x` with `lo`.
#[inline(always)]
#[must_use]
pub const fn u128_with_lo(x: u128, lo: u64) -> u128 {
    u128_from_limbs(lo, u128_hi(x))
}

/// Replaces the high 64-bit limb of `x` with `hi`.
#[inline(always)]
#[must_use]
pub const fn u128_with_hi(x: u128, hi: u64) -> u128 {
    u128_from_limbs(u128_lo(x), hi)
}

/// Replaces the low 64-bit two's-complement limb of `x` with `lo`.
#[inline(always)]
#[must_use]
pub const fn i128_with_lo(x: i128, lo: u64) -> i128 {
    i128_from_limbs(lo, i128_hi(x))
}

/// Replaces the high 64-bit two's-complement limb of `x` with `hi`.
#[inline(always)]
#[must_use]
pub const fn i128_with_hi(x: i128, hi: u64) -> i128 {
    i128_from_limbs(i128_lo(x), hi)
}

/// Trampoline step outcome emitted strictly for multi-routine mutually tail-recursive SCCs.
#[derive(Debug, Clone)]
pub enum SlStep<T, C> {
    /// Computation finished with final return value `T`.
    Done(T),
    /// Tail-transfer continuation `C` within the mutual tail-call SCC.
    Tail(C),
}

#[derive(Debug)]
struct CtbBufInner<T> {
    vec: Vec<T>,
    frozen: bool,
}

/// Reference-semantic single-threaded mutable StageL/StageR buffer handle (`buf/T`)
/// supporting shared in-place mutation across helper routine calls and `O(1)`
/// zero-copy `freeze()` into [`CtbList<T>`] without atomic `Mutex` synchronization.
#[derive(Debug)]
pub struct CtbBuf<T>(Rc<RefCell<CtbBufInner<T>>>);

impl<T> Clone for CtbBuf<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T> Default for CtbBuf<T> {
    #[inline]
    fn default() -> Self {
        Self::from_vec(Vec::new())
    }
}

impl<T> PartialEq for CtbBuf<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Eq for CtbBuf<T> {}

impl<T> CtbBuf<T> {
    /// Allocates an unfrozen [`CtbBuf<T>`] for `bufNew` (`Dc 2580`), capping eager
    /// preallocation to 65,536 elements.
    #[inline]
    #[must_use]
    pub fn with_capacity(cap: u64) -> Self {
        Self::from_vec(buf_new(cap))
    }

    /// Wraps an existing `Vec<T>` in an unfrozen [`CtbBuf<T>`] handle.
    #[inline]
    #[must_use]
    pub fn from_vec(vec: Vec<T>) -> Self {
        Self(Rc::new(RefCell::new(CtbBufInner { vec, frozen: false })))
    }

    /// Returns the current buffer length as `u64`.
    #[inline]
    #[must_use]
    pub fn len_u64(&self) -> u64 {
        let Ok(guard) = self.0.try_borrow() else {
            return 0;
        };
        // Reason for fallback: buffer length in memory never exceeds u64::MAX on 32/64-bit targets.
        u64::try_from(guard.vec.len()).unwrap_or(u64::MAX)
    }

    /// StageL checked `get` (`Dc 2544`) on `buf/T`, trapping on out-of-bounds.
    #[inline]
    pub fn get_checked(&self, idx: u64) -> std::result::Result<T, WasmTrap>
    where
        T: Clone,
    {
        let i = usize::try_from(idx).map_err(|_| WasmTrap::Unreachable)?;
        let guard = self.0.try_borrow().map_err(|_| WasmTrap::HostAbort)?;
        guard.vec.get(i).cloned().ok_or(WasmTrap::Unreachable)
    }

    /// StageR total `get` (`Dc 2600`) on `buf/T`, returning `None` on out-of-bounds.
    #[inline]
    #[must_use]
    pub fn get_total(&self, idx: u64) -> Option<T>
    where
        T: Clone,
    {
        let i = usize::try_from(idx).ok()?;
        let guard = self.0.try_borrow().ok()?;
        guard.vec.get(i).cloned()
    }

    /// StageL checked `bufSet` (`Dc 2584`), trapping when frozen or out of bounds.
    #[inline]
    pub fn set_checked(
        &self,
        idx: u64,
        val: T,
    ) -> std::result::Result<(), WasmTrap> {
        let i = usize::try_from(idx).map_err(|_| WasmTrap::Unreachable)?;
        let mut guard =
            self.0.try_borrow_mut().map_err(|_| WasmTrap::HostAbort)?;
        if guard.frozen {
            return Err(WasmTrap::Unreachable);
        }
        let slot = guard.vec.get_mut(i).ok_or(WasmTrap::Unreachable)?;
        *slot = val;
        Ok(())
    }

    /// StageR total `bufSet` (`Dc 2602`), returning `Err(frozen_err_tag)` (`3`) when
    /// frozen or `Err(range_err_tag)` (`2`) when out of bounds.
    #[inline]
    pub fn set_total(
        &self,
        idx: u64,
        val: T,
        frozen_err_tag: u8,
        range_err_tag: u8,
    ) -> std::result::Result<(), u8> {
        let Ok(mut guard) = self.0.try_borrow_mut() else {
            return Err(frozen_err_tag);
        };
        if guard.frozen {
            return Err(frozen_err_tag);
        }
        let Ok(i) = usize::try_from(idx) else {
            return Err(range_err_tag);
        };
        let Some(slot) = guard.vec.get_mut(i) else {
            return Err(range_err_tag);
        };
        *slot = val;
        Ok(())
    }

    /// StageL/StageR `bufFreeze` (`Dc 2585`), marking this buffer frozen and reclaiming
    /// its backing `Vec<T>` into an immutable [`CtbList<T>`] in `O(1)` with zero element copies.
    #[inline]
    pub fn freeze(&self) -> std::result::Result<CtbList<T>, WasmTrap> {
        let mut guard =
            self.0.try_borrow_mut().map_err(|_| WasmTrap::HostAbort)?;
        if guard.frozen {
            return Err(WasmTrap::Unreachable);
        }
        guard.frozen = true;
        let vec = std::mem::take(&mut guard.vec);
        Ok(CtbList::from_vec(vec))
    }
}

/// Stack-allocated non-escaping mutable StageL/StageR buffer (`buf/T`) used when
/// escape analysis proves a local buffer binding never escapes as a first-class
/// handle, avoiding `Arc` allocation and `Mutex` locking on every push while
/// preserving post-`bufFreeze` mutation trapping and `O(1)` zero-copy `freeze()`.
#[derive(Debug)]
pub struct LocalBuf<T> {
    items: Vec<T>,
    frozen: bool,
}

impl<T> Default for LocalBuf<T> {
    #[inline(always)]
    fn default() -> Self {
        Self {
            items: Vec::new(),
            frozen: false,
        }
    }
}

impl<T> LocalBuf<T> {
    /// Allocates an unfrozen [`LocalBuf<T>`] for `bufNew` (`Dc 2580`), capping eager
    /// preallocation to 65,536 elements.
    #[inline(always)]
    #[must_use]
    pub fn with_capacity(cap: u64) -> Self {
        Self {
            items: buf_new(cap),
            frozen: false,
        }
    }

    /// Wraps an existing `Vec<T>` in an unfrozen [`LocalBuf<T>`].
    #[inline(always)]
    #[must_use]
    pub const fn from_vec(items: Vec<T>) -> Self {
        Self {
            items,
            frozen: false,
        }
    }

    /// Returns the current buffer length as `u64`.
    #[inline(always)]
    #[must_use]
    pub fn len_u64(&self) -> u64 {
        // Reason for fallback: buffer length in memory never exceeds u64::MAX on 32/64-bit targets.
        u64::try_from(self.items.len()).unwrap_or(u64::MAX)
    }

    /// StageL checked `get` (`Dc 2544`) on `buf/T`, trapping on out-of-bounds.
    #[inline(always)]
    pub fn get_checked(&self, idx: u64) -> std::result::Result<T, WasmTrap>
    where
        T: Clone,
    {
        let i = usize::try_from(idx).map_err(|_| WasmTrap::Unreachable)?;
        self.items.get(i).cloned().ok_or(WasmTrap::Unreachable)
    }

    /// StageR total `get` (`Dc 2600`) on `buf/T`, returning `None` on out-of-bounds.
    #[inline(always)]
    #[must_use]
    pub fn get_total(&self, idx: u64) -> Option<T>
    where
        T: Clone,
    {
        let i = usize::try_from(idx).ok()?;
        self.items.get(i).cloned()
    }

    /// StageL checked `bufSet` (`Dc 2582`), trapping when frozen or out of bounds.
    #[inline(always)]
    pub fn set_checked(
        &mut self,
        idx: u64,
        val: T,
    ) -> std::result::Result<(), WasmTrap> {
        if self.frozen {
            return Err(WasmTrap::Unreachable);
        }
        let i = usize::try_from(idx).map_err(|_| WasmTrap::Unreachable)?;
        let slot = self.items.get_mut(i).ok_or(WasmTrap::Unreachable)?;
        *slot = val;
        Ok(())
    }

    /// StageR total `bufSet` (`Dc 2602`), returning `Err(frozen_err_tag)` (`3`) when
    /// frozen or `Err(range_err_tag)` (`2`) when out of bounds.
    #[inline(always)]
    pub fn set_total(
        &mut self,
        idx: u64,
        val: T,
        frozen_err_tag: u8,
        range_err_tag: u8,
    ) -> std::result::Result<(), u8> {
        if self.frozen {
            return Err(frozen_err_tag);
        }
        let Ok(i) = usize::try_from(idx) else {
            return Err(range_err_tag);
        };
        let Some(slot) = self.items.get_mut(i) else {
            return Err(range_err_tag);
        };
        *slot = val;
        Ok(())
    }

    /// StageL/StageR `bufFreeze` (`Dc 2585`), marking this buffer frozen and reclaiming
    /// its backing `Vec<T>` into an immutable [`CtbList<T>`] in `O(1)` with zero element copies.
    #[inline(always)]
    pub fn freeze(&mut self) -> std::result::Result<CtbList<T>, WasmTrap> {
        if self.frozen {
            return Err(WasmTrap::Unreachable);
        }
        self.frozen = true;
        let vec = std::mem::take(&mut self.items);
        Ok(CtbList::from_vec(vec))
    }
}

/// Borrowed parameter handle (`buf/T`) allowing helper routines such as
/// `encodeDctfPush` and `emit*` to mutate a caller's stack-allocated
/// [`LocalBuf<T>`] directly in place without heap allocation or `RefCell` traffic,
/// while still accepting shared [`CtbBuf<T>`] handles when needed.
#[derive(Debug)]
pub enum BufRef<'a, T> {
    /// Direct mutable borrow of a caller's stack-allocated [`LocalBuf<T>`].
    Stack(&'a mut LocalBuf<T>),
    /// Shared reference to a reference-counted single-threaded [`CtbBuf<T>`].
    Shared(&'a CtbBuf<T>),
}

impl<T> BufRef<'_, T> {
    /// Reborrows this [`BufRef`] for forwarding to a nested helper call.
    #[inline(always)]
    #[must_use]
    pub fn reborrow(&mut self) -> BufRef<'_, T> {
        match self {
            Self::Stack(b) => BufRef::Stack(b),
            Self::Shared(b) => BufRef::Shared(b),
        }
    }

    /// Returns the current buffer length as `u64`.
    #[inline(always)]
    #[must_use]
    pub fn len_u64(&self) -> u64 {
        match self {
            Self::Stack(b) => b.len_u64(),
            Self::Shared(b) => b.len_u64(),
        }
    }

    /// StageL checked `get` (`Dc 2544`) on `buf/T`, trapping on out-of-bounds.
    #[inline(always)]
    pub fn get_checked(&self, idx: u64) -> std::result::Result<T, WasmTrap>
    where
        T: Clone,
    {
        match self {
            Self::Stack(b) => b.get_checked(idx),
            Self::Shared(b) => b.get_checked(idx),
        }
    }

    /// StageR total `get` (`Dc 2600`) on `buf/T`, returning `None` on out-of-bounds.
    #[inline(always)]
    #[must_use]
    pub fn get_total(&self, idx: u64) -> Option<T>
    where
        T: Clone,
    {
        match self {
            Self::Stack(b) => b.get_total(idx),
            Self::Shared(b) => b.get_total(idx),
        }
    }

    /// StageL checked `bufSet` (`Dc 2584`), trapping when frozen or out of bounds.
    #[inline(always)]
    pub fn set_checked(
        &mut self,
        idx: u64,
        val: T,
    ) -> std::result::Result<(), WasmTrap> {
        match self {
            Self::Stack(b) => b.set_checked(idx, val),
            Self::Shared(b) => b.set_checked(idx, val),
        }
    }

    /// StageR total `bufSet` (`Dc 2602`), returning `Err(frozen_err_tag)` (`3`) when
    /// frozen or `Err(range_err_tag)` (`2`) when out of bounds.
    #[inline(always)]
    pub fn set_total(
        &mut self,
        idx: u64,
        val: T,
        frozen_err_tag: u8,
        range_err_tag: u8,
    ) -> std::result::Result<(), u8> {
        match self {
            Self::Stack(b) => {
                b.set_total(idx, val, frozen_err_tag, range_err_tag)
            }
            Self::Shared(b) => {
                b.set_total(idx, val, frozen_err_tag, range_err_tag)
            }
        }
    }

    /// StageL/StageR `bufFreeze` (`Dc 2585`), marking this buffer frozen and reclaiming
    /// its backing `Vec<T>` into an immutable [`CtbList<T>`] in `O(1)`.
    #[inline(always)]
    pub fn freeze(&mut self) -> std::result::Result<CtbList<T>, WasmTrap> {
        match self {
            Self::Stack(b) => b.freeze(),
            Self::Shared(b) => b.freeze(),
        }
    }
}

/// Sealed trait implemented by StageL/StageR fixed-width and 128-bit integer primitives
/// (`u8`, `i32`, `u32`, `i64`, `u64`, `i128`, `u128`) for concise `#[inline(always)]`
/// checked (`sl_*`) and total (`sr_*`) arithmetic helpers.
pub trait CtbScalarInt: Copy + Eq + Ord {
    /// Additive identity `0`.
    const ZERO: Self;
    /// Bit width of this integer type (`8`, `32`, `64`, or `128`).
    const BITS: u32;
    /// Checked negation.
    fn ctb_checked_neg(self) -> Option<Self>;
    /// Checked addition.
    fn ctb_checked_add(self, rhs: Self) -> Option<Self>;
    /// Checked subtraction.
    fn ctb_checked_sub(self, rhs: Self) -> Option<Self>;
    /// Checked multiplication.
    fn ctb_checked_mul(self, rhs: Self) -> Option<Self>;
    /// Checked truncating division.
    fn ctb_checked_div(self, rhs: Self) -> Option<Self>;
    /// Checked truncating remainder.
    fn ctb_checked_rem(self, rhs: Self) -> Option<Self>;
    /// Wrapping addition (used to adjust negative signed Euclidean remainders).
    fn ctb_wrapping_add(self, rhs: Self) -> Self;
    /// Wrapping subtraction (used to adjust negative signed Euclidean remainders).
    fn ctb_wrapping_sub(self, rhs: Self) -> Self;
    /// Wrapping left shift.
    fn ctb_wrapping_shl(self, shift: u32) -> Self;
    /// Wrapping arithmetic/logical right shift.
    fn ctb_wrapping_shr(self, shift: u32) -> Self;
    /// Whether this integer type is signed.
    const IS_SIGNED: bool;
}

macro_rules! impl_ctb_scalar_int {
    ($ty:ty, $bits:expr, $signed:expr) => {
        impl CtbScalarInt for $ty {
            const ZERO: Self = 0;
            const BITS: u32 = $bits;
            const IS_SIGNED: bool = $signed;
            #[inline(always)]
            fn ctb_checked_neg(self) -> Option<Self> {
                self.checked_neg()
            }
            #[inline(always)]
            fn ctb_checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
            #[inline(always)]
            fn ctb_checked_sub(self, rhs: Self) -> Option<Self> {
                self.checked_sub(rhs)
            }
            #[inline(always)]
            fn ctb_checked_mul(self, rhs: Self) -> Option<Self> {
                self.checked_mul(rhs)
            }
            #[inline(always)]
            fn ctb_checked_div(self, rhs: Self) -> Option<Self> {
                self.checked_div(rhs)
            }
            #[inline(always)]
            fn ctb_checked_rem(self, rhs: Self) -> Option<Self> {
                self.checked_rem(rhs)
            }
            #[inline(always)]
            fn ctb_wrapping_add(self, rhs: Self) -> Self {
                self.wrapping_add(rhs)
            }
            #[inline(always)]
            fn ctb_wrapping_sub(self, rhs: Self) -> Self {
                self.wrapping_sub(rhs)
            }
            #[inline(always)]
            fn ctb_wrapping_shl(self, shift: u32) -> Self {
                self.wrapping_shl(shift)
            }
            #[inline(always)]
            fn ctb_wrapping_shr(self, shift: u32) -> Self {
                self.wrapping_shr(shift)
            }
        }
    };
}

impl_ctb_scalar_int!(u8, 8, false);
impl_ctb_scalar_int!(i32, 32, true);
impl_ctb_scalar_int!(u32, 32, false);
impl_ctb_scalar_int!(i64, 64, true);
impl_ctb_scalar_int!(u64, 64, false);
impl_ctb_scalar_int!(i128, 128, true);
impl_ctb_scalar_int!(u128, 128, false);

/// StageL checked negation (`Dc 2515`), trapping on signed `MIN` overflow.
#[inline(always)]
pub fn sl_neg<T: CtbScalarInt>(a: T) -> std::result::Result<T, WasmTrap> {
    a.ctb_checked_neg().ok_or(WasmTrap::IntegerOverflow)
}

/// StageL checked addition (`Dc 2516`), trapping on overflow.
#[inline(always)]
pub fn sl_add<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, WasmTrap> {
    a.ctb_checked_add(b).ok_or(WasmTrap::IntegerOverflow)
}

/// StageL checked subtraction (`Dc 2517`), trapping on overflow.
#[inline(always)]
pub fn sl_sub<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, WasmTrap> {
    a.ctb_checked_sub(b).ok_or(WasmTrap::IntegerOverflow)
}

/// StageL checked multiplication (`Dc 2518`), trapping on overflow.
#[inline(always)]
pub fn sl_mul<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, WasmTrap> {
    a.ctb_checked_mul(b).ok_or(WasmTrap::IntegerOverflow)
}

/// StageL checked division (`Dc 2519`), trapping on divide-by-zero or signed `MIN / -1`.
#[inline(always)]
pub fn sl_div<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, WasmTrap> {
    if b == T::ZERO {
        return Err(WasmTrap::IntegerDivideByZero);
    }
    a.ctb_checked_div(b).ok_or(WasmTrap::IntegerOverflow)
}

/// StageL checked truncating remainder (`Dc 2520`), trapping on divide-by-zero and returning `0` for `MIN % -1`.
#[inline(always)]
pub fn sl_rem<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, WasmTrap> {
    if b == T::ZERO {
        return Err(WasmTrap::IntegerDivideByZero);
    }
    // Reason for fallback: after excluding b == 0, checked_rem returns None only for signed MIN % -1, whose mathematical remainder is 0.
    Ok(a.ctb_checked_rem(b).unwrap_or(T::ZERO))
}

/// StageL checked left shift (`Dc 2529`), trapping when `s >= T::BITS`.
#[inline(always)]
pub fn sl_shl<T: CtbScalarInt>(a: T, s: u32) -> std::result::Result<T, WasmTrap> {
    if s >= T::BITS {
        return Err(WasmTrap::Unreachable);
    }
    Ok(a.ctb_wrapping_shl(s))
}

/// StageL checked right shift (`Dc 2530`), trapping when `s >= T::BITS`.
#[inline(always)]
pub fn sl_shr<T: CtbScalarInt>(a: T, s: u32) -> std::result::Result<T, WasmTrap> {
    if s >= T::BITS {
        return Err(WasmTrap::Unreachable);
    }
    Ok(a.ctb_wrapping_shr(s))
}

/// StageL checked narrowing integer conversion (`Dc 2541`).
#[inline(always)]
pub fn sl_conv<Dst: TryFrom<Src>, Src>(
    x: Src,
) -> std::result::Result<Dst, WasmTrap> {
    Dst::try_from(x).map_err(|_| WasmTrap::Unreachable)
}

/// StageR total negation (`Dc 2592`), returning `Err(0)` (`error:overflow`) on signed `MIN`.
#[inline(always)]
pub fn sr_neg<T: CtbScalarInt>(a: T) -> std::result::Result<T, u8> {
    a.ctb_checked_neg().ok_or(0u8)
}

/// StageR total addition (`Dc 2593`), returning `Err(0)` (`error:overflow`) on overflow.
#[inline(always)]
pub fn sr_add<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, u8> {
    a.ctb_checked_add(b).ok_or(0u8)
}

/// StageR total subtraction (`Dc 2594`), returning `Err(0)` (`error:overflow`) on overflow.
#[inline(always)]
pub fn sr_sub<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, u8> {
    a.ctb_checked_sub(b).ok_or(0u8)
}

/// StageR total multiplication (`Dc 2595`), returning `Err(0)` (`error:overflow`) on overflow.
#[inline(always)]
pub fn sr_mul<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, u8> {
    a.ctb_checked_mul(b).ok_or(0u8)
}

/// StageR total division (`Dc 2596`), returning `Err(1)` on divide-by-zero or `Err(0)` on `MIN / -1`.
#[inline(always)]
pub fn sr_div<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, u8> {
    if b == T::ZERO {
        Err(1u8)
    } else {
        a.ctb_checked_div(b).ok_or(0u8)
    }
}

/// StageR total truncating remainder (`Dc 2597`), returning `Err(1)` on divide-by-zero.
#[inline(always)]
pub fn sr_trunc_rem<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, u8> {
    if b == T::ZERO {
        Err(1u8)
    } else {
        // Reason for fallback: after excluding b == 0, checked_rem returns None only for signed MIN % -1, whose mathematical remainder is 0.
        Ok(a.ctb_checked_rem(b).unwrap_or(T::ZERO))
    }
}

/// StageR total Euclidean remainder (`Dc 2598`), returning `Err(1)` on divide-by-zero.
#[inline(always)]
pub fn sr_mod<T: CtbScalarInt>(a: T, b: T) -> std::result::Result<T, u8> {
    if b == T::ZERO {
        return Err(1u8);
    }
    // Reason for fallback: after excluding b == 0, checked_rem returns None only for signed MIN % -1, whose mathematical remainder is 0.
    let tr = a.ctb_checked_rem(b).unwrap_or(T::ZERO);
    if !T::IS_SIGNED || tr >= T::ZERO {
        Ok(tr)
    } else if b > T::ZERO {
        Ok(tr.ctb_wrapping_add(b))
    } else {
        Ok(tr.ctb_wrapping_sub(b))
    }
}

/// StageR total left shift (`Dc 2604`), returning `Err(0)` when `s >= T::BITS`.
#[inline(always)]
pub fn sr_shl<T: CtbScalarInt>(a: T, s: u32) -> std::result::Result<T, u8> {
    if s >= T::BITS {
        Err(0u8)
    } else {
        Ok(a.ctb_wrapping_shl(s))
    }
}

/// StageR total right shift (`Dc 2605`), returning `Err(0)` when `s >= T::BITS`.
#[inline(always)]
pub fn sr_shr<T: CtbScalarInt>(a: T, s: u32) -> std::result::Result<T, u8> {
    if s >= T::BITS {
        Err(0u8)
    } else {
        Ok(a.ctb_wrapping_shr(s))
    }
}

/// StageR total narrowing integer conversion (`Dc 2603`), returning `Err(0)` on range failure.
#[inline(always)]
pub fn sr_conv<Dst: TryFrom<Src>, Src>(x: Src) -> std::result::Result<Dst, u8> {
    Dst::try_from(x).map_err(|_| 0u8)
}

/// Allocates a new `Vec<T>` for `bufNew` (`Dc 2580`), capping eager preallocation to 65,536
/// elements so untrusted capacity hints cannot pre-exhaust host memory before pushes occur.
#[inline]
#[must_use]
pub fn buf_new<T>(cap: u64) -> Vec<T> {
    // Reason for fallback: capacities exceeding usize::MAX clamp to the 65,536-element preallocation cap.
    let prealloc = usize::try_from(cap).unwrap_or(65_536).min(65_536);
    Vec::with_capacity(prealloc)
}

/// StageL checked `bufSet` (`Dc 2582`), trapping with [`WasmTrap::Unreachable`] when out of bounds.
#[inline]
pub fn buf_set_checked<T>(
    buf: &mut [T],
    idx: u64,
    val: T,
) -> std::result::Result<(), WasmTrap> {
    let i = usize::try_from(idx).map_err(|_| WasmTrap::Unreachable)?;
    let slot = buf.get_mut(i).ok_or(WasmTrap::Unreachable)?;
    *slot = val;
    Ok(())
}

/// StageR total `bufSet` (`Dc 2602`), returning `Err(err_tag)` when `idx >= buf.len()`.
#[inline]
pub fn buf_set_total<T>(
    buf: &mut [T],
    idx: u64,
    val: T,
    range_err_tag: u8,
) -> std::result::Result<(), u8> {
    let Ok(i) = usize::try_from(idx) else {
        return Err(range_err_tag);
    };
    let Some(slot) = buf.get_mut(i) else {
        return Err(range_err_tag);
    };
    *slot = val;
    Ok(())
}

fn align_up_8_checked(val: usize) -> Option<usize> {
    let rem = val & 7;
    if rem == 0 {
        Some(val)
    } else {
        val.checked_add(8usize.saturating_sub(rem))
    }
}

/// Combined callee-epilogue call-depth decrement and `Ok(val)` return wrapper.
///
/// Accepts `val` as the first argument before `ctx` so nested calls inside `val`
/// complete and drop their `&mut GraphSubCtx` reborrow before `ctx` is passed.
#[inline(always)]
pub fn v3_ret<T>(
    val: T,
    ctx: &mut GraphSubCtx<'_, '_>,
) -> std::result::Result<T, WasmTrap> {
    ctx.exit_call();
    Ok(val)
}

/// Execution context passed to per-node Graph-to-Rust substitute functions, providing
/// V3 compute-quota checkpoints, call-stack depth guards, memory-ceiling checks, and
/// Option B mid-step `Dc 2616` capability suspension.
pub struct GraphSubCtx<'vm, 'host> {
    /// Underlying substitute VM state (quota counters, resource caps, and mailbox memory `0`).
    pub vm: &'vm mut SubstituteVm,
    /// Host callback handler for quota exhaustion and mid-step capability yields.
    pub host: &'host mut dyn WasmSubstituteHost,
    /// Per-instance set of top-level constants whose V3 metered initializer has already run.
    pub initialized_consts: &'vm mut BTreeSet<u128>,
}

impl<'vm, 'host> GraphSubCtx<'vm, 'host> {
    /// Wraps `(vm, host, initialized_consts)` for a step invocation.
    #[inline]
    pub fn new(
        vm: &'vm mut SubstituteVm,
        host: &'host mut dyn WasmSubstituteHost,
        initialized_consts: &'vm mut BTreeSet<u128>,
    ) -> Self {
        Self {
            vm,
            host,
            initialized_consts,
        }
    }

    /// Returns `true` on the first access to top-level constant `gid` in this session
    /// instance (matching `$init_fn_idx` per-instance execution in `f1680`).
    #[inline]
    pub fn mark_const_init_once(&mut self, gid: u128) -> bool {
        self.initialized_consts.insert(gid)
    }

    /// Deducts 1 V3 compute-quota unit (routine entry and loop-header checkpoint) using
    /// `SubstituteVm`'s single-counter `fast_budget` fast path.
    #[inline(always)]
    pub fn deduct_1(&mut self) -> std::result::Result<(), WasmTrap> {
        self.vm.deduct_1(self.host)
    }

    /// Deducts `cost` V3 compute-quota units (`deduct-before-effect`).
    #[inline(always)]
    pub fn deduct(&mut self, cost: u64) -> std::result::Result<(), WasmTrap> {
        self.vm.deduct(self.host, cost)
    }

    /// Increments non-tail call depth, trapping on overflow past [`crate::MAX_CALL_DEPTH`].
    #[inline(always)]
    pub fn enter_call(&mut self) -> std::result::Result<(), WasmTrap> {
        self.vm.enter_call()
    }

    /// Decrements non-tail call depth when returning from a normal call.
    #[inline(always)]
    pub fn exit_call(&mut self) {
        self.vm.exit_call();
    }

    /// Combined callee-prologue call-depth check and 1-unit V3 entry quota deduction.
    #[inline(always)]
    pub fn enter_and_deduct_1(&mut self) -> std::result::Result<(), WasmTrap> {
        self.vm.enter_call()?;
        let res = self.vm.deduct_1(self.host);
        if res.is_err() {
            self.vm.exit_call();
        }
        res
    }

    /// Combined callee-epilogue call-depth decrement and `Ok(val)` return wrapper.
    #[inline(always)]
    pub fn ret<T>(&mut self, val: T) -> std::result::Result<T, WasmTrap> {
        self.vm.exit_call();
        Ok(val)
    }

    #[cold]
    #[inline(never)]
    fn grow_local_buf<T>(
        &mut self,
        buf: &mut LocalBuf<T>,
        additional: usize,
    ) -> std::result::Result<(), WasmTrap> {
        if buf.frozen {
            return Err(WasmTrap::Unreachable);
        }
        let next_len = buf
            .items
            .len()
            .checked_add(additional)
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        self.check_alloc_elems::<T>(next_len)?;
        if buf.items.try_reserve(additional).is_err() {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        }
        Ok(())
    }

    /// Fast-path stack-local `bufPush` (`Dc 2584`) on [`LocalBuf<T>`]: inline capacity
    /// check with zero `Arc` or `Mutex` overhead, falling back to `grow_local_buf` only
    /// on capacity growth or frozen-buffer trap.
    #[inline(always)]
    pub fn local_buf_push<T>(
        &mut self,
        buf: &mut LocalBuf<T>,
        item: T,
    ) -> std::result::Result<(), WasmTrap> {
        if !buf.frozen && buf.items.len() < buf.items.capacity() {
            buf.items.push(item);
            return Ok(());
        }
        self.grow_local_buf(buf, 1)?;
        buf.items.push(item);
        Ok(())
    }

    /// Executes V3-metered `bufFill` (`Dc 2581`) returning a stack [`LocalBuf<T>`].
    #[inline]
    pub fn v3_local_buf_fill<T: Clone>(
        &mut self,
        val: T,
        count: u64,
    ) -> std::result::Result<LocalBuf<T>, WasmTrap> {
        let vec = self.v3_buf_fill(val, count)?;
        Ok(LocalBuf::from_vec(vec))
    }

    /// Executes V3-metered `bufExtend` (`Dc 2583`) onto a stack [`LocalBuf<T>`].
    #[inline]
    pub fn v3_local_buf_extend<T: Clone>(
        &mut self,
        buf: &mut LocalBuf<T>,
        list: &CtbList<T>,
    ) -> std::result::Result<(), WasmTrap> {
        let cost = 1u64.saturating_add(list.len_u64() >> 6);
        self.deduct(cost)?;
        if buf.frozen {
            return Err(WasmTrap::Unreachable);
        }
        if list.is_empty() {
            return Ok(());
        }
        if buf
            .items
            .capacity()
            .saturating_sub(buf.items.len())
            < list.len()
        {
            self.grow_local_buf(buf, list.len())?;
        }
        buf.items.extend_from_slice(list.as_slice());
        Ok(())
    }

    /// Checks that an allocation of `elem_count` elements of `T` does not exceed the
    /// session's active memory page ceiling (`min(max_mem_pages, phys_max_mem_pages)`).
    #[inline]
    pub fn check_alloc_elems<T>(
        &mut self,
        elem_count: usize,
    ) -> std::result::Result<(), WasmTrap> {
        let elem_bytes = size_of::<T>().max(1);
        let Some(total_bytes) = elem_count.checked_mul(elem_bytes) else {
            self.vm.exhausted = 2;
            self.vm.interrupted_op =
                self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        };
        // Reason for fallback: on hypothetical >64-bit usize targets, byte counts above u64::MAX saturate to u64::MAX.
        let bytes_u64 = u64::try_from(total_bytes).unwrap_or(u64::MAX);
        let pages_needed = bytes_u64.div_ceil(65_536).saturating_add(1);
        let max_allowed = self.vm.max_mem_pages.min(self.vm.phys_max_mem_pages);
        if pages_needed > max_allowed {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = pages_needed;
            return Err(WasmTrap::Unreachable);
        }
        Ok(())
    }

    /// Pushes `item` onto `buf` (`Dc 2584`), checking memory ceilings when `Vec` grows.
    #[inline]
    pub fn buf_push<T>(
        &mut self,
        buf: &mut Vec<T>,
        item: T,
    ) -> std::result::Result<(), WasmTrap> {
        if buf.len() == buf.capacity() {
            let next_len = buf
                .len()
                .checked_add(1)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            self.check_alloc_elems::<T>(next_len)?;
            if buf.try_reserve(1).is_err() {
                self.vm.exhausted = 2;
                self.vm.interrupted_op =
                    self.vm.max_mem_pages.saturating_add(1);
                return Err(WasmTrap::Unreachable);
            }
        }
        buf.push(item);
        Ok(())
    }

    /// Executes V3-metered `concat` (`Dc 2546`): charges `1 + ((a.len + b.len) >> 6)`
    /// before allocating and concatenating `[a, b]`.
    pub fn v3_concat<T: Clone>(
        &mut self,
        a: &CtbList<T>,
        b: &CtbList<T>,
    ) -> std::result::Result<CtbList<T>, WasmTrap> {
        let total_u64 = a.len_u64().saturating_add(b.len_u64());
        let cost = 1u64.saturating_add(total_u64 >> 6);
        self.deduct(cost)?;
        if a.is_empty() {
            return Ok(b.clone());
        }
        if b.is_empty() {
            return Ok(a.clone());
        }
        let total_len = a
            .len()
            .checked_add(b.len())
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        self.check_alloc_elems::<T>(total_len)?;
        let mut out = Vec::new();
        if out.try_reserve_exact(total_len).is_err() {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        }
        out.extend_from_slice(a.as_slice());
        out.extend_from_slice(b.as_slice());
        Ok(CtbList::from_vec(out))
    }

    /// Copy-on-write variant of [`Self::v3_concat`] (`Dc 2544`): charges the exact same V3
    /// compute quota (`1 + ((a.len + b.len) >> 6)`) and enforces the exact same memory-page
    /// ceiling, while reclaiming `a`'s backing `Vec<T>` buffer in place via
    /// [`CtbList::into_vec_cow`] whenever `a` has `Arc::strong_count == 1`.
    pub fn v3_concat_cow<T: Clone>(
        &mut self,
        a: CtbList<T>,
        b: &CtbList<T>,
    ) -> std::result::Result<CtbList<T>, WasmTrap> {
        let total_u64 = a.len_u64().saturating_add(b.len_u64());
        let cost = 1u64.saturating_add(total_u64 >> 6);
        self.deduct(cost)?;
        if a.is_empty() {
            return Ok(b.clone());
        }
        if b.is_empty() {
            return Ok(a);
        }
        let total_len = a
            .len()
            .checked_add(b.len())
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        self.check_alloc_elems::<T>(total_len)?;
        let mut out = a.into_vec_cow();
        if out.try_reserve(b.len()).is_err() {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        }
        out.extend_from_slice(b.as_slice());
        Ok(CtbList::from_vec(out))
    }

    /// In-place mutable-place variant of [`Self::v3_concat_cow`] for `set /x (concat /x rhs)`
    /// and `with /x f: (concat (field /x f) rhs)` updates.
    pub fn v3_concat_in_place<T: Clone>(
        &mut self,
        a: &mut CtbList<T>,
        b: &CtbList<T>,
    ) -> std::result::Result<(), WasmTrap> {
        let taken = std::mem::replace(a, CtbList::empty());
        let next = self.v3_concat_cow(taken, b)?;
        *a = next;
        Ok(())
    }

    /// Executes V3-metered `bufFill` (`Dc 2581`): charges `1 + (count >> 6)` before
    /// allocating `count` copies of `val`.
    pub fn v3_buf_fill<T: Clone>(
        &mut self,
        val: T,
        count: u64,
    ) -> std::result::Result<Vec<T>, WasmTrap> {
        let cost = 1u64.saturating_add(count >> 6);
        self.deduct(cost)?;
        let Ok(n) = usize::try_from(count) else {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        };
        if n == 0 {
            return Ok(Vec::new());
        }
        self.check_alloc_elems::<T>(n)?;
        let mut out = Vec::new();
        if out.try_reserve_exact(n).is_err() {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        }
        out.resize(n, val);
        Ok(out)
    }

    /// Executes V3-metered `bufExtend` (`Dc 2583`): charges `1 + (list.len >> 6)` before
    /// appending `list` onto `buf`.
    pub fn v3_buf_extend<T: Clone>(
        &mut self,
        buf: &mut Vec<T>,
        list: &CtbList<T>,
    ) -> std::result::Result<(), WasmTrap> {
        let cost = 1u64.saturating_add(list.len_u64() >> 6);
        self.deduct(cost)?;
        if list.is_empty() {
            return Ok(());
        }
        let next_len = buf
            .len()
            .checked_add(list.len())
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        self.check_alloc_elems::<T>(next_len)?;
        if buf.try_reserve(list.len()).is_err() {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        }
        buf.extend_from_slice(list.as_slice());
        Ok(())
    }

    /// Pushes `item` onto a [`BufRef<T>`] (`Dc 2582`), using the inline stack
    /// [`LocalBuf<T>`] capacity fast path when `Stack`.
    #[inline(always)]
    pub fn buf_ref_push<T>(
        &mut self,
        buf: &mut BufRef<'_, T>,
        item: T,
    ) -> std::result::Result<(), WasmTrap> {
        match buf {
            BufRef::Stack(b) => self.local_buf_push(b, item),
            BufRef::Shared(b) => self.ctb_buf_push(b, item),
        }
    }

    /// Executes V3-metered `bufExtend` (`Dc 2583`) onto a [`BufRef<T>`].
    #[inline]
    pub fn v3_buf_ref_extend<T: Clone>(
        &mut self,
        buf: &mut BufRef<'_, T>,
        list: &CtbList<T>,
    ) -> std::result::Result<(), WasmTrap> {
        match buf {
            BufRef::Stack(b) => self.v3_local_buf_extend(b, list),
            BufRef::Shared(b) => self.v3_ctb_buf_extend(b, list),
        }
    }

    /// Pushes `item` onto a [`CtbBuf<T>`] (`Dc 2582`), trapping if frozen and checking
    /// memory ceilings when the underlying `Vec<T>` grows.
    #[inline]
    pub fn ctb_buf_push<T>(
        &mut self,
        buf: &CtbBuf<T>,
        item: T,
    ) -> std::result::Result<(), WasmTrap> {
        let mut guard = buf.0.try_borrow_mut().map_err(|_| WasmTrap::HostAbort)?;
        if guard.frozen {
            return Err(WasmTrap::Unreachable);
        }
        if guard.vec.len() == guard.vec.capacity() {
            let next_len = guard
                .vec
                .len()
                .checked_add(1)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            self.check_alloc_elems::<T>(next_len)?;
            if guard.vec.try_reserve(1).is_err() {
                self.vm.exhausted = 2;
                self.vm.interrupted_op =
                    self.vm.max_mem_pages.saturating_add(1);
                return Err(WasmTrap::Unreachable);
            }
        }
        guard.vec.push(item);
        Ok(())
    }

    /// Executes V3-metered `bufFill` (`Dc 2581`) returning a [`CtbBuf<T>`].
    #[inline]
    pub fn v3_ctb_buf_fill<T: Clone>(
        &mut self,
        val: T,
        count: u64,
    ) -> std::result::Result<CtbBuf<T>, WasmTrap> {
        let vec = self.v3_buf_fill(val, count)?;
        Ok(CtbBuf::from_vec(vec))
    }

    /// Executes V3-metered `bufExtend` (`Dc 2583`) onto a [`CtbBuf<T>`]: charges
    /// `1 + (list.len >> 6)` before trapping on frozen buffers and appending `list`.
    pub fn v3_ctb_buf_extend<T: Clone>(
        &mut self,
        buf: &CtbBuf<T>,
        list: &CtbList<T>,
    ) -> std::result::Result<(), WasmTrap> {
        let cost = 1u64.saturating_add(list.len_u64() >> 6);
        self.deduct(cost)?;
        let mut guard = buf.0.try_borrow_mut().map_err(|_| WasmTrap::HostAbort)?;
        if guard.frozen {
            return Err(WasmTrap::Unreachable);
        }
        if list.is_empty() {
            return Ok(());
        }
        let next_len = guard
            .vec
            .len()
            .checked_add(list.len())
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        self.check_alloc_elems::<T>(next_len)?;
        if guard.vec.try_reserve(list.len()).is_err() {
            self.vm.exhausted = 2;
            self.vm.interrupted_op = self.vm.max_mem_pages.saturating_add(1);
            return Err(WasmTrap::Unreachable);
        }
        guard.vec.extend_from_slice(list.as_slice());
        Ok(())
    }

    /// Executes V3-metered value-semantic list equality (`Dc 2535` / `Dc 2536`) for flat
    /// element types (containing no nested `CtbList`): charges `a.len >> 6` iff
    /// `a.len == b.len && a.len >= 64` before comparing slices.
    #[inline]
    pub fn v3_list_eq_flat<T: PartialEq>(
        &mut self,
        a: &CtbList<T>,
        b: &CtbList<T>,
    ) -> std::result::Result<bool, WasmTrap> {
        if a.len() != b.len() {
            return Ok(false);
        }
        let chunks = a.len_u64() >> 6;
        if chunks != 0 {
            self.deduct(chunks)?;
        }
        Ok(a.as_slice() == b.as_slice())
    }

    /// Executes V3-metered value-semantic list equality (`Dc 2535` / `Dc 2536`) for composite
    /// element types that transitively contain nested `CtbList` fields, charging `a.len >> 6`
    /// iff `a.len == b.len && a.len >= 64` and comparing elements left-to-right.
    pub fn v3_list_eq_deep<T>(
        &mut self,
        a: &CtbList<T>,
        b: &CtbList<T>,
        mut elem_eq: impl FnMut(
            &mut Self,
            &T,
            &T,
        ) -> std::result::Result<bool, WasmTrap>,
    ) -> std::result::Result<bool, WasmTrap> {
        if a.len() != b.len() {
            return Ok(false);
        }
        let chunks = a.len_u64() >> 6;
        if chunks != 0 {
            self.deduct(chunks)?;
        }
        for (x, y) in a.as_slice().iter().zip(b.as_slice().iter()) {
            if !elem_eq(self, x, y)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Executes V3-metered generic `l/T` `explode` (`Dc 2606`) for flat element types,
    /// matching `stager3_to_stagel3.sl3:7689-7870` loop and equality checkpoints 1-to-1.
    pub fn v3_explode_flat<T: Clone + PartialEq>(
        &mut self,
        sep: &CtbList<T>,
        seq: &CtbList<T>,
    ) -> std::result::Result<CtbList<CtbList<T>>, WasmTrap> {
        self.v3_explode_deep(sep, seq, |ctx, sub, s| ctx.v3_list_eq_flat(sub, s))
    }

    /// Executes V3-metered generic `l/T` `explode` (`Dc 2606`) with custom V3 slice equality.
    pub fn v3_explode_deep<T: Clone>(
        &mut self,
        sep: &CtbList<T>,
        seq: &CtbList<T>,
        mut slice_eq: impl FnMut(
            &mut Self,
            &CtbList<T>,
            &CtbList<T>,
        ) -> std::result::Result<bool, WasmTrap>,
    ) -> std::result::Result<CtbList<CtbList<T>>, WasmTrap> {
        let sl = sep.len_u64();
        let ql = seq.len_u64();
        let mut parts = buf_new::<CtbList<T>>(4);
        if sl == 0 {
            let mut i: u64 = 0;
            loop {
                self.deduct_1()?;
                if i >= ql {
                    break;
                }
                let item = seq.slice_checked(i, i.wrapping_add(1))?;
                self.buf_push(&mut parts, item)?;
                i = i.wrapping_add(1);
            }
        } else {
            let mut start: u64 = 0;
            let mut i: u64 = 0;
            loop {
                self.deduct_1()?;
                if !(sl <= ql && i <= ql.wrapping_sub(sl)) {
                    break;
                }
                let sub = seq.slice_checked(i, i.wrapping_add(sl))?;
                if slice_eq(self, &sub, sep)? {
                    let item = seq.slice_checked(start, i)?;
                    self.buf_push(&mut parts, item)?;
                    i = i.wrapping_add(sl);
                    start = i;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            let tail = seq.slice_checked(start, ql)?;
            self.buf_push(&mut parts, tail)?;
        }
        Ok(CtbList::from_vec(parts))
    }

    /// Executes V3-metered generic `l/T` `implode` (`Dc 2607`) matching
    /// `stager3_to_stagel3.sl3:7911-8019` loop and `bufExtend` checkpoints 1-to-1.
    pub fn v3_implode<T: Clone>(
        &mut self,
        sep: &CtbList<T>,
        parts: &CtbList<CtbList<T>>,
    ) -> std::result::Result<CtbList<T>, WasmTrap> {
        let mut acc = buf_new::<T>(16);
        let mut i: u64 = 0;
        let n = parts.len_u64();
        loop {
            self.deduct_1()?;
            if i >= n {
                break;
            }
            if i > 0 {
                self.v3_buf_extend(&mut acc, sep)?;
            }
            let p = parts.get_checked(i)?;
            self.v3_buf_extend(&mut acc, p)?;
            i = i.wrapping_add(1);
        }
        Ok(CtbList::from_vec(acc))
    }

    /// Executes V3-metered Option B host capability request (`Dc 2616`): charges
    /// `1 + (req.len >> 6)` before yielding through linear-memory `0`'s mailbox.
    pub fn v3_request_capability(
        &mut self,
        req: &CtbList<u8>,
    ) -> std::result::Result<CtbList<u8>, WasmTrap> {
        let cost = 1u64.saturating_add(req.len_u64() >> 6);
        self.deduct(cost)?;

        let req_bytes = req.as_slice();
        let req_len_u32 =
            u32::try_from(req_bytes.len()).map_err(|_| WasmTrap::Unreachable)?;
        let out_ptr = {
            let mem = self
                .vm
                .memory(0)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            let hdr = mem.load_bytes(0, 8)?;
            let &[b0, b1, b2, b3, b4, b5, b6, b7] = hdr else {
                return Err(WasmTrap::OutOfBoundsMemoryAccess);
            };
            let in_ptr = usize::try_from(u32::from_le_bytes([b0, b1, b2, b3]))
                .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
            let in_len = usize::try_from(u32::from_le_bytes([b4, b5, b6, b7]))
                .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
            let after_in = in_ptr.saturating_add(in_len);
            align_up_8_checked(MIN_IO_BUFFER_OFFSET.max(after_in))
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?
        };
        let out_ptr_u32 =
            u32::try_from(out_ptr).map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        ensure_vm_mem0_capacity(self.vm, out_ptr, req_bytes.len())?;
        {
            let mem = self
                .vm
                .memory_mut(0)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            if !req_bytes.is_empty() {
                mem.store_bytes(out_ptr, req_bytes)?;
            }
            let [p0, p1, p2, p3] = out_ptr_u32.to_le_bytes();
            let [l0, l1, l2, l3] = req_len_u32.to_le_bytes();
            let out_hdr = [p0, p1, p2, p3, l0, l1, l2, l3];
            mem.store_bytes(8, &out_hdr)?;
        }

        self.host.request_capability(self.vm)?;

        let mem = self
            .vm
            .memory(0)
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        let resp_hdr = mem.load_bytes(0, 8)?;
        let &[r0, r1, r2, r3, r4, r5, r6, r7] = resp_hdr else {
            return Err(WasmTrap::OutOfBoundsMemoryAccess);
        };
        let resp_ptr = usize::try_from(u32::from_le_bytes([r0, r1, r2, r3]))
            .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        let resp_len = usize::try_from(u32::from_le_bytes([r4, r5, r6, r7]))
            .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        let resp_slice = mem.load_bytes(resp_ptr, resp_len)?;
        Ok(CtbList::from_slice(resp_slice))
    }
}

fn ensure_vm_mem0_capacity(
    vm: &mut SubstituteVm,
    offset: usize,
    len: usize,
) -> std::result::Result<(), WasmTrap> {
    let required = offset
        .checked_add(len)
        .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
    let cur_pages = vm
        .memory(0)
        .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?
        .page_count();
    let cur_bytes = cur_pages.saturating_mul(WASM_PAGE_BYTES);
    if required <= cur_bytes {
        return Ok(());
    }
    let missing = required.saturating_sub(cur_bytes);
    let extra_pages = missing.div_ceil(WASM_PAGE_BYTES).max(1);
    let new_total = cur_pages.saturating_add(extra_pages);
    // Reason for fallback: on hypothetical >64-bit usize targets, page counts above u64::MAX saturate to u64::MAX.
    let new_total_u64 = u64::try_from(new_total).unwrap_or(u64::MAX);
    let max_allowed = vm.max_mem_pages.min(vm.phys_max_mem_pages);
    if new_total_u64 > max_allowed {
        vm.exhausted = 2;
        vm.interrupted_op = new_total_u64;
        return Err(WasmTrap::Unreachable);
    }
    let Ok(delta_u32) = u32::try_from(extra_pages) else {
        vm.exhausted = 2;
        vm.interrupted_op = new_total_u64;
        return Err(WasmTrap::Unreachable);
    };
    let mem = vm
        .memory_mut(0)
        .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
    if mem.grow_host(delta_u32).is_none() {
        vm.exhausted = 2;
        vm.interrupted_op = new_total_u64;
        return Err(WasmTrap::Unreachable);
    }
    vm.total_mem_pages = new_total_u64;
    Ok(())
}

/// Entry callback signature for all Graph-to-Rust `step(l/u8) -> l/u8` substitutes.
pub type GraphStepFn = fn(
    &mut GraphSubCtx<'_, '_>,
    CtbList<u8>,
) -> std::result::Result<CtbList<u8>, WasmTrap>;

/// [`WasmSubstituteInstance`] adapter bridging `DcWasmSession`'s linear-memory `0`
/// mailbox (`[0..32]`) to a native per-node Graph-to-Rust [`GraphStepFn`].
pub struct GraphSubstituteInstance {
    meta: SubstituteModuleMeta,
    vm: SubstituteVm,
    initialized_consts: BTreeSet<u128>,
    step_fn: GraphStepFn,
}

impl GraphSubstituteInstance {
    /// Allocates a fresh boxed [`WasmSubstituteInstance`] with a 1-page mailbox memory `0`.
    #[must_use]
    pub fn new_boxed(
        meta: SubstituteModuleMeta,
        step_fn: GraphStepFn,
    ) -> Box<dyn WasmSubstituteInstance> {
        // Reason for fallback: initial_memory_pages exceeding u32::MAX clamps to 1 page for mailbox memory initialization.
        let initial_pages = u32::try_from(meta.initial_memory_pages.max(1))
            .unwrap_or(1);
        let vm = SubstituteVm::new(
            vec![WasmLinearMemory::new(initial_pages, None)],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        Box::new(Self {
            meta,
            vm,
            initialized_consts: BTreeSet::new(),
            step_fn,
        })
    }
}

impl WasmSubstituteInstance for GraphSubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        self.meta
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0)
    }

    fn exported_global_i32(&self, _name: &str) -> Option<i32> {
        None
    }

    fn exported_global_i64(&self, _name: &str) -> Option<i64> {
        None
    }

    fn set_heap_ptr(&mut self, _val: i32) -> bool {
        false
    }

    fn call_start(
        &mut self,
        _host: &mut dyn WasmSubstituteHost,
    ) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(
        &mut self,
        in_ptr: i32,
        in_len: i32,
        host: &mut dyn WasmSubstituteHost,
    ) -> std::result::Result<i32, WasmTrap> {
        let in_ptr_usize = usize::try_from(u32::from_le_bytes(in_ptr.to_le_bytes()))
            .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        let in_len_usize = usize::try_from(u32::from_le_bytes(in_len.to_le_bytes()))
            .map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        let input_list = {
            let mem = self
                .vm
                .memory(0)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            let bytes = mem.load_bytes(in_ptr_usize, in_len_usize)?;
            CtbList::from_slice(bytes)
        };

        self.vm.call_depth = 0;
        self.vm.begin_fast_epoch();
        let step_res = {
            let mut ctx = GraphSubCtx::new(
                &mut self.vm,
                host,
                &mut self.initialized_consts,
            );
            (self.step_fn)(&mut ctx, input_list)
        };
        self.vm.end_fast_epoch();
        self.vm.call_depth = 0;

        let out_list = step_res?;
        let out_bytes = out_list.as_slice();
        let out_len_u32 =
            u32::try_from(out_bytes.len()).map_err(|_| WasmTrap::Unreachable)?;
        let after_in = in_ptr_usize.saturating_add(in_len_usize);
        let out_ptr = align_up_8_checked(MIN_IO_BUFFER_OFFSET.max(after_in))
            .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
        let out_ptr_u32 =
            u32::try_from(out_ptr).map_err(|_| WasmTrap::OutOfBoundsMemoryAccess)?;
        ensure_vm_mem0_capacity(&mut self.vm, out_ptr, out_bytes.len())?;
        {
            let mem = self
                .vm
                .memory_mut(0)
                .ok_or(WasmTrap::OutOfBoundsMemoryAccess)?;
            if !out_bytes.is_empty() {
                mem.store_bytes(out_ptr, out_bytes)?;
            }
            let [p0, p1, p2, p3] = out_ptr_u32.to_le_bytes();
            let [l0, l1, l2, l3] = out_len_u32.to_le_bytes();
            let out_hdr = [p0, p1, p2, p3, l0, l1, l2, l3];
            mem.store_bytes(8, &out_hdr)?;
        }
        Ok(0)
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

    struct DummyHost;
    impl WasmSubstituteHost for DummyHost {
        fn suspend_on_quota(
            &mut self,
            _vm: &mut SubstituteVm,
        ) -> std::result::Result<(), WasmTrap> {
            Err(WasmTrap::HostAbort)
        }
        fn request_capability(
            &mut self,
            _vm: &mut SubstituteVm,
        ) -> std::result::Result<(), WasmTrap> {
            Err(WasmTrap::HostAbort)
        }
    }

    #[test]
    fn ctb_list_zero_copy_slice_and_cow() {
        let empty: CtbList<u32> = CtbList::empty();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);

        let list = CtbList::from_vec(vec![10, 20, 30, 40, 50]);
        let Ok(sub) = list.slice_checked(1, 4) else {
            panic!("slice_checked failed");
        };
        assert_eq!(sub.as_slice(), &[20, 30, 40]);
        drop(list);
        // Unique Arc owner after dropping `list`: `into_vec_cow` reuses allocation in place.
        let vec = sub.into_vec_cow();
        assert_eq!(vec, vec![20, 30, 40]);
    }

    #[test]
    fn v3_list_eq_charges_only_for_len_ge_64_when_equal_len() {
        let mut vm = SubstituteVm::new(
            vec![WasmLinearMemory::new(1, None)],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        vm.quota_remaining = 100;
        vm.begin_fast_epoch();
        let mut host = DummyHost;
        let mut consts = BTreeSet::new();
        {
            let mut ctx = GraphSubCtx::new(&mut vm, &mut host, &mut consts);
            let a = CtbList::from_vec(vec![7u8; 63]);
            let b = CtbList::from_vec(vec![7u8; 63]);
            assert_eq!(ctx.v3_list_eq_flat(&a, &b), Ok(true));
        }
        vm.sync_fast_budget();
        assert_eq!(vm.quota_consumed, 0);

        vm.rearm_fast_budget();
        {
            let mut ctx = GraphSubCtx::new(&mut vm, &mut host, &mut consts);
            let a = CtbList::from_vec(vec![7u8; 128]);
            let b = CtbList::from_vec(vec![7u8; 64]);
            assert_eq!(ctx.v3_list_eq_flat(&a, &b), Ok(false));
        }
        vm.sync_fast_budget();
        assert_eq!(vm.quota_consumed, 0);

        vm.rearm_fast_budget();
        {
            let mut ctx = GraphSubCtx::new(&mut vm, &mut host, &mut consts);
            let a = CtbList::from_vec(vec![7u8; 128]);
            let b = CtbList::from_vec(vec![7u8; 128]);
            assert_eq!(ctx.v3_list_eq_flat(&a, &b), Ok(true));
        }
        vm.end_fast_epoch();
        assert_eq!(vm.quota_consumed, 2);
    }

    #[test]
    fn v3_concat_cow_reuses_unique_allocation_with_exact_quota_parity() {
        let mut vm = SubstituteVm::new(
            vec![WasmLinearMemory::new(1, None)],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        vm.quota_remaining = 100;
        let mut host = DummyHost;
        let mut consts = BTreeSet::new();
        let mut backing = Vec::with_capacity(128);
        backing.extend_from_slice(&[1u32, 2, 3]);
        let orig_ptr = backing.as_ptr();
        let mut unique = CtbList::from_vec(backing);
        let suffix = CtbList::from_vec(vec![4u32, 5]);
        {
            let mut ctx = GraphSubCtx::new(&mut vm, &mut host, &mut consts);
            assert_eq!(ctx.v3_concat_in_place(&mut unique, &suffix), Ok(()));
        }
        assert_eq!(unique.as_slice(), &[1, 2, 3, 4, 5]);
        assert_eq!(unique.as_slice().as_ptr(), orig_ptr);
        assert_eq!(vm.quota_consumed, 1);

        let snapshot = unique.clone();
        {
            let mut ctx = GraphSubCtx::new(&mut vm, &mut host, &mut consts);
            assert_eq!(ctx.v3_concat_in_place(&mut unique, &suffix), Ok(()));
        }
        assert_eq!(snapshot.as_slice(), &[1, 2, 3, 4, 5]);
        assert_eq!(unique.as_slice(), &[1, 2, 3, 4, 5, 4, 5]);
        assert_eq!(vm.quota_consumed, 2);
    }
}
