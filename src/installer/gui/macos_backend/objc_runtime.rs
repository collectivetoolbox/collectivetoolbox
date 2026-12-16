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

//! Objective-C runtime message dispatch and CoreFoundation/AppKit FFI bindings for Mac OS X 10.4+.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "macOS system framework FFI declarations")]
pub(super) mod ffi {
    use super::{c_char, c_void};
    #[cfg(not(target_arch = "powerpc"))]
    use super::{ObjCBool, ProcessSerialNumber};

    unsafe extern "C" {
        pub fn dlopen(path: *const c_char, mode: i32) -> *mut c_void;
        pub fn dlsym(handle: *mut c_void, symbol: *const c_char)
        -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_getClass(name: *const c_char) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_sel_registerName(name: *const c_char) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_u32_0(
            obj: *mut c_void,
            sel: *mut c_void,
        ) -> usize;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_u32_1(
            obj: *mut c_void,
            sel: *mut c_void,
            a0: usize,
        ) -> usize;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_u32_2(
            obj: *mut c_void,
            sel: *mut c_void,
            a0: usize,
            a1: usize,
        ) -> usize;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_u32_3(
            obj: *mut c_void,
            sel: *mut c_void,
            a0: usize,
            a1: usize,
            a2: usize,
        ) -> usize;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_u32_4(
            obj: *mut c_void,
            sel: *mut c_void,
            a0: usize,
            a1: usize,
            a2: usize,
            a3: usize,
        ) -> usize;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_id_f64(
            obj: *mut c_void,
            sel: *mut c_void,
            secs: f64,
        ) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_id_size(
            obj: *mut c_void,
            sel: *mut c_void,
            w_bits: u32,
            h_bits: u32,
        ) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_id_rect(
            obj: *mut c_void,
            sel: *mut c_void,
            x_bits: u32,
            y_bits: u32,
            w_bits: u32,
            h_bits: u32,
        ) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_init_win(
            obj: *mut c_void,
            sel: *mut c_void,
            x_bits: u32,
            y_bits: u32,
            w_bits: u32,
            h_bits: u32,
            style_mask: usize,
            backing: usize,
            defer: u32,
        ) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_init_bitmap(
            obj: *mut c_void,
            sel: *mut c_void,
            planes: *mut *mut u8,
            width: isize,
            height: isize,
            bps: isize,
            spp: isize,
            has_alpha: u32,
            is_planar: u32,
            color_space_name: *mut c_void,
            bytes_per_row: isize,
            bits_per_pixel: isize,
        ) -> *mut c_void;
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_stret_point(
            out_pt: *mut super::NSPoint,
            obj: *mut c_void,
            sel: *mut c_void,
        );
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_objc_msgSend_stret_rect(
            out_rect: *mut super::NSRect,
            obj: *mut c_void,
            sel: *mut c_void,
        );
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_macos_gui_activate_process(initial: i32);
        #[cfg(target_arch = "powerpc")]
        pub fn __ctb_ppc_macos_main_display_height() -> usize;
    }

    #[cfg(not(target_arch = "powerpc"))]
    #[link(name = "objc")]
    unsafe extern "C" {
        pub fn objc_getClass(name: *const c_char) -> *mut c_void;
        pub fn sel_registerName(name: *const c_char) -> *mut c_void;
        pub fn objc_msgSend();
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        pub fn objc_msgSend_stret();
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        pub fn CFStringCreateWithBytes(
            alloc: *const c_void,
            bytes: *const u8,
            num_bytes: isize,
            encoding: u32,
            is_external_representation: u8,
        ) -> *mut c_void;
        pub fn CFPreferencesCopyAppValue(
            key: *const c_void,
            application_id: *const c_void,
        ) -> *mut c_void;
        pub fn CFGetTypeID(cf: *const c_void) -> usize;
        pub fn CFStringGetTypeID() -> usize;
        pub fn CFStringGetCString(
            the_string: *const c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> u8;
        pub fn CFRelease(cf: *const c_void);
    }

    #[cfg(not(target_arch = "powerpc"))]
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        pub fn GetCurrentProcess(psn: *mut ProcessSerialNumber) -> i16;
        pub fn TransformProcessType(
            psn: *const ProcessSerialNumber,
            transform_state: u32,
        ) -> i32;
        pub fn SetFrontProcess(psn: *const ProcessSerialNumber) -> i16;
        pub fn CGMainDisplayID() -> u32;
        pub fn CGDisplayPixelsHigh(display: u32) -> usize;
    }

    #[cfg(not(target_arch = "powerpc"))]
    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        pub fn NSGetUncaughtExceptionHandler() -> *const c_void;
    }

    #[cfg(not(target_arch = "powerpc"))]
    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        pub fn NSApplicationLoad() -> ObjCBool;
    }
}

#[cfg(target_os = "macos")]
#[allow(
    unsafe_code,
    reason = "Objective-C message dispatch and CoreFoundation FFI wrappers"
)]
pub(super) mod runtime {
    use super::*;

    pub fn get_class(name: &CStr) -> Result<*mut c_void> {
        #[cfg(target_arch = "powerpc")]
        // SAFETY: `name` is a valid NUL-terminated C string.
        let cls = unsafe { ffi::__ctb_ppc_objc_getClass(name.as_ptr()) };
        #[cfg(not(target_arch = "powerpc"))]
        // SAFETY: `name` is a valid NUL-terminated C string.
        let cls = unsafe { ffi::objc_getClass(name.as_ptr()) };
        ensure!(
            !cls.is_null(),
            "Objective-C class '{}' not found",
            name.to_string_lossy()
        );
        Ok(cls)
    }

    pub fn sel(name: &CStr) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        // SAFETY: `name` is a valid NUL-terminated C string.
        unsafe {
            ffi::__ctb_ppc_sel_registerName(name.as_ptr())
        }
        #[cfg(not(target_arch = "powerpc"))]
        // SAFETY: `name` is a valid NUL-terminated C string.
        unsafe {
            ffi::sel_registerName(name.as_ptr())
        }
    }

    pub unsafe fn msg_id_0(
        obj: *mut c_void,
        selector: *mut c_void,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector)
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` takes 0 args and returns an object pointer.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    pub unsafe fn msg_void_0(obj: *mut c_void, selector: *mut c_void) {
        #[cfg(target_arch = "powerpc")]
        {
            let _ = unsafe { ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector) };
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(*mut c_void, *mut c_void);
            // SAFETY: Caller guarantees `selector` takes 0 args and returns void.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) };
        }
    }

    pub unsafe fn msg_void_id(
        obj: *mut c_void,
        selector: *mut c_void,
        arg: *mut c_void,
    ) {
        #[cfg(target_arch = "powerpc")]
        {
            let _ = unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_1(
                    obj,
                    selector,
                    arg.expose_provenance(),
                )
            };
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
            // SAFETY: Caller guarantees `selector` takes 1 id arg and returns void.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, arg) };
        }
    }

    pub unsafe fn msg_void_bool(
        obj: *mut c_void,
        selector: *mut c_void,
        arg: ObjCBool,
    ) {
        #[cfg(target_arch = "powerpc")]
        {
            let _ = unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_1(
                    obj,
                    selector,
                    usize::from(arg),
                )
            };
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void, ObjCBool);
            // SAFETY: Caller guarantees `selector` takes 1 BOOL arg and returns void.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, arg) };
        }
    }

    pub unsafe fn msg_void_usize(
        obj: *mut c_void,
        selector: *mut c_void,
        arg: usize,
    ) {
        #[cfg(target_arch = "powerpc")]
        {
            let _ = unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_1(obj, selector, arg)
            };
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(*mut c_void, *mut c_void, usize);
            // SAFETY: Caller guarantees `selector` takes 1 NSUInteger arg and returns void.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, arg) };
        }
    }

    pub unsafe fn msg_bool_0(obj: *mut c_void, selector: *mut c_void) -> bool {
        #[cfg(target_arch = "powerpc")]
        {
            (unsafe { ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector) } & 0xff)
                != 0
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void) -> ObjCBool;
            // SAFETY: Caller guarantees `selector` takes 0 args and returns BOOL.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) != OBJC_NO }
        }
    }

    pub unsafe fn msg_bool_id(
        obj: *mut c_void,
        selector: *mut c_void,
        arg: *mut c_void,
    ) -> bool {
        #[cfg(target_arch = "powerpc")]
        {
            (unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_1(
                    obj,
                    selector,
                    arg.expose_provenance(),
                )
            } & 0xff)
                != 0
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> ObjCBool;
            // SAFETY: Caller guarantees `selector` takes 1 SEL/id arg and returns BOOL.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, arg) != OBJC_NO }
        }
    }

    pub unsafe fn msg_usize_0(
        obj: *mut c_void,
        selector: *mut c_void,
    ) -> usize {
        #[cfg(target_arch = "powerpc")]
        {
            unsafe { ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector) }
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize;
            // SAFETY: Caller guarantees `selector` takes 0 args and returns NSUInteger.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    #[cfg_attr(
        target_arch = "powerpc",
        expect(
            clippy::expect_used,
            reason = "bitmask `& 0xffff` guarantees value is in `0..=u16::MAX`"
        )
    )]
    pub unsafe fn msg_u16_0(obj: *mut c_void, selector: *mut c_void) -> u16 {
        #[cfg(target_arch = "powerpc")]
        {
            let raw =
                unsafe { ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector) }
                    & 0xffff;
            u16::try_from(raw)
                .expect("16-bit masked unsigned value fits in u16")
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u16;
            // SAFETY: Caller guarantees `selector` takes 0 args and returns unsigned short.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    pub unsafe fn msg_cstr_0(
        obj: *mut c_void,
        selector: *mut c_void,
    ) -> *const c_char {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector)
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
            ) -> *const c_char;
            // SAFETY: Caller guarantees `selector` takes 0 args and returns `const char *`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    pub unsafe fn msg_u8ptr_0(
        obj: *mut c_void,
        selector: *mut c_void,
    ) -> *mut u8 {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_0(obj, selector)
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut u8;
            // SAFETY: Caller guarantees `selector` takes 0 args and returns `unsigned char *`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    pub unsafe fn msg_id_id(
        obj: *mut c_void,
        selector: *mut c_void,
        arg: *mut c_void,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_1(
                    obj,
                    selector,
                    arg.expose_provenance(),
                )
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` takes 1 id arg and returns id.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, arg) }
        }
    }

    pub unsafe fn msg_init_bytes_len(
        obj: *mut c_void,
        selector: *mut c_void,
        bytes: *const u8,
        len: usize,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_2(
                    obj,
                    selector,
                    bytes.expose_provenance(),
                    len,
                )
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *const u8,
                usize,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` takes `(const void *, NSUInteger)` and returns id.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, bytes, len) }
        }
    }

    pub unsafe fn msg_init_bytes_encoding(
        obj: *mut c_void,
        selector: *mut c_void,
        bytes: *const u8,
        len: usize,
        encoding: usize,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_3(
                    obj,
                    selector,
                    bytes.expose_provenance(),
                    len,
                    encoding,
                )
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *const u8,
                usize,
                usize,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` is `initWithBytes:length:encoding:`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, bytes, len, encoding) }
        }
    }

    pub unsafe fn msg_init_data_encoding(
        obj: *mut c_void,
        selector: *mut c_void,
        data: *mut c_void,
        encoding: usize,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_2(
                    obj,
                    selector,
                    data.expose_provenance(),
                    encoding,
                )
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                usize,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` is `initWithData:encoding:`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, data, encoding) }
        }
    }

    pub unsafe fn msg_id_f64(
        obj: *mut c_void,
        selector: *mut c_void,
        secs: f64,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            unsafe { ffi::__ctb_ppc_objc_msgSend_id_f64(obj, selector, secs) }
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                f64,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` takes 1 NSTimeInterval (f64) and returns id.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, secs) }
        }
    }

    pub unsafe fn msg_id_size(
        obj: *mut c_void,
        selector: *mut c_void,
        size: NSSize,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            unsafe {
                ffi::__ctb_ppc_objc_msgSend_id_size(
                    obj,
                    selector,
                    size.width.to_bits(),
                    size.height.to_bits(),
                )
            }
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NSSize,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` takes NSSize and returns id.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, size) }
        }
    }

    pub unsafe fn msg_id_rect(
        obj: *mut c_void,
        selector: *mut c_void,
        rect: NSRect,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            unsafe {
                ffi::__ctb_ppc_objc_msgSend_id_rect(
                    obj,
                    selector,
                    rect.origin.x.to_bits(),
                    rect.origin.y.to_bits(),
                    rect.size.width.to_bits(),
                    rect.size.height.to_bits(),
                )
            }
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NSRect,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` takes NSRect and returns id.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, rect) }
        }
    }

    pub unsafe fn msg_init_window(
        obj: *mut c_void,
        selector: *mut c_void,
        rect: NSRect,
        style_mask: usize,
        backing: usize,
        defer: ObjCBool,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            unsafe {
                ffi::__ctb_ppc_objc_msgSend_init_win(
                    obj,
                    selector,
                    rect.origin.x.to_bits(),
                    rect.origin.y.to_bits(),
                    rect.size.width.to_bits(),
                    rect.size.height.to_bits(),
                    style_mask,
                    backing,
                    u32::from(defer),
                )
            }
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NSRect,
                usize,
                usize,
                ObjCBool,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` is `initWithContentRect:styleMask:backing:defer:`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector, rect, style_mask, backing, defer) }
        }
    }

    pub unsafe fn msg_next_event(
        app: *mut c_void,
        selector: *mut c_void,
        mask: usize,
        until_date: *mut c_void,
        mode: *mut c_void,
        dequeue: ObjCBool,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            ptr::with_exposed_provenance_mut(unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_4(
                    app,
                    selector,
                    mask,
                    until_date.expose_provenance(),
                    mode.expose_provenance(),
                    usize::from(dequeue),
                )
            })
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                usize,
                *mut c_void,
                *mut c_void,
                ObjCBool,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` is `nextEventMatchingMask:untilDate:inMode:dequeue:`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(app, selector, mask, until_date, mode, dequeue) }
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "NSBitmapImageRep initializer takes 10 Cocoa parameters"
    )]
    pub unsafe fn msg_init_bitmap_rep(
        obj: *mut c_void,
        selector: *mut c_void,
        planes: *mut *mut u8,
        width: isize,
        height: isize,
        bps: isize,
        spp: isize,
        has_alpha: ObjCBool,
        is_planar: ObjCBool,
        color_space_name: *mut c_void,
        bytes_per_row: isize,
        bits_per_pixel: isize,
    ) -> *mut c_void {
        #[cfg(target_arch = "powerpc")]
        {
            unsafe {
                ffi::__ctb_ppc_objc_msgSend_init_bitmap(
                    obj,
                    selector,
                    planes,
                    width,
                    height,
                    bps,
                    spp,
                    u32::from(has_alpha),
                    u32::from(is_planar),
                    color_space_name,
                    bytes_per_row,
                    bits_per_pixel,
                )
            }
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut *mut u8,
                isize,
                isize,
                isize,
                isize,
                ObjCBool,
                ObjCBool,
                *mut c_void,
                isize,
                isize,
            ) -> *mut c_void;
            // SAFETY: Caller guarantees `selector` matches `NSBitmapImageRep` initializer.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe {
                f(
                    obj,
                    selector,
                    planes,
                    width,
                    height,
                    bps,
                    spp,
                    has_alpha,
                    is_planar,
                    color_space_name,
                    bytes_per_row,
                    bits_per_pixel,
                )
            }
        }
    }

    pub unsafe fn msg_declare_types(
        pb: *mut c_void,
        selector: *mut c_void,
        types_array: *mut c_void,
        owner: *mut c_void,
    ) -> isize {
        #[cfg(target_arch = "powerpc")]
        {
            let raw = unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_2(
                    pb,
                    selector,
                    types_array.expose_provenance(),
                    owner.expose_provenance(),
                )
            };
            isize::from_ne_bytes(raw.to_ne_bytes())
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> isize;
            // SAFETY: Caller guarantees `selector` is `declareTypes:owner:`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(pb, selector, types_array, owner) }
        }
    }

    pub unsafe fn msg_set_pb_string(
        pb: *mut c_void,
        selector: *mut c_void,
        ns_str: *mut c_void,
        pb_type: *mut c_void,
    ) -> bool {
        #[cfg(target_arch = "powerpc")]
        {
            (unsafe {
                ffi::__ctb_ppc_objc_msgSend_u32_2(
                    pb,
                    selector,
                    ns_str.expose_provenance(),
                    pb_type.expose_provenance(),
                )
            } & 0xff)
                != 0
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> ObjCBool;
            // SAFETY: Caller guarantees `selector` is `setString:forType:`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(pb, selector, ns_str, pb_type) != OBJC_NO }
        }
    }

    pub unsafe fn msg_point_0(
        obj: *mut c_void,
        selector: *mut c_void,
    ) -> NSPoint {
        #[cfg(target_arch = "powerpc")]
        {
            let mut out = NSPoint { x: 0.0, y: 0.0 };
            // SAFETY: PowerOpen 32-bit PowerPC returns all aggregates via hidden `r3`
            // pointer using `objc_msgSend_stret`.
            unsafe {
                ffi::__ctb_ppc_objc_msgSend_stret_point(
                    &raw mut out,
                    obj,
                    selector,
                );
            }
            out
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void) -> NSPoint;
            // SAFETY: On Darwin IA-32 (`abi-return-struct-as-int`), x86_64, and aarch64,
            // 2-float/2-double `NSPoint` (8 or 16 bytes) is returned in registers via `objc_msgSend`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    pub unsafe fn msg_rect_0(
        obj: *mut c_void,
        selector: *mut c_void,
    ) -> NSRect {
        #[cfg(target_arch = "powerpc")]
        {
            let mut out = NSRect {
                origin: NSPoint { x: 0.0, y: 0.0 },
                size: NSSize {
                    width: 0.0,
                    height: 0.0,
                },
            };
            unsafe {
                ffi::__ctb_ppc_objc_msgSend_stret_rect(
                    &raw mut out,
                    obj,
                    selector,
                );
            }
            out
        }
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            type FnType =
                unsafe extern "C" fn(*mut NSRect, *mut c_void, *mut c_void);
            let mut out = NSRect {
                origin: NSPoint { x: 0.0, y: 0.0 },
                size: NSSize {
                    width: 0.0,
                    height: 0.0,
                },
            };
            // SAFETY: On Darwin IA-32 (16B) and x86_64 (32B), `NSRect` uses `objc_msgSend_stret`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend_stret,
                )
            };
            unsafe { f(&raw mut out, obj, selector) };
            out
        }
        #[cfg(target_arch = "aarch64")]
        {
            type FnType =
                unsafe extern "C" fn(*mut c_void, *mut c_void) -> NSRect;
            // SAFETY: On arm64, 4-double `NSRect` is returned in `d0..d3` via `objc_msgSend`.
            let f: FnType = unsafe {
                std::mem::transmute::<unsafe extern "C" fn(), FnType>(
                    ffi::objc_msgSend,
                )
            };
            unsafe { f(obj, selector) }
        }
    }

    pub fn cfstring_from_str(text: &str) -> Result<*mut c_void> {
        let len = isize::try_from(text.len())
            .context("CFString byte length exceeds isize::MAX")?;
        // SAFETY: `text.as_ptr()` is valid for `len` UTF-8 bytes.
        let cf = unsafe {
            ffi::CFStringCreateWithBytes(
                ptr::null(),
                text.as_ptr(),
                len,
                CF_STRING_ENCODING_UTF8,
                0,
            )
        };
        ensure!(!cf.is_null(), "CFStringCreateWithBytes returned null");
        Ok(cf)
    }

    /// Allocates an owned (`+1` retain count) `NSString*` from UTF-8 `text`
    /// across Rhapsody 5.3 / OpenStep (`initWithData:encoding:` /
    /// `initWithCString:length:`) and Mac OS X 10.0+ (`initWithBytes:length:encoding:`).
    pub fn nsstring_from_str(
        classes: &CocoaClasses,
        sels: &Selectors,
        text: &str,
    ) -> Result<*mut c_void> {
        // SAFETY: Allocates and initializes an owned `NSString*` via Objective-C selectors.
        unsafe {
            if msg_bool_id(
                classes.ns_string,
                sels.instances_respond_to_selector,
                sels.init_with_bytes_length_encoding,
            ) {
                let raw = msg_id_0(classes.ns_string, sels.alloc);
                let ns = msg_init_bytes_encoding(
                    raw,
                    sels.init_with_bytes_length_encoding,
                    text.as_ptr(),
                    text.len(),
                    NS_UTF8_STRING_ENCODING,
                );
                if !ns.is_null() {
                    return Ok(ns);
                }
            }
            if msg_bool_id(
                classes.ns_string,
                sels.instances_respond_to_selector,
                sels.init_with_data_encoding,
            ) {
                let d_raw = msg_id_0(classes.ns_data, sels.alloc);
                let data = msg_init_bytes_len(
                    d_raw,
                    sels.init_with_bytes_length,
                    text.as_ptr(),
                    text.len(),
                );
                if !data.is_null() {
                    let s_raw = msg_id_0(classes.ns_string, sels.alloc);
                    let ns = msg_init_data_encoding(
                        s_raw,
                        sels.init_with_data_encoding,
                        data,
                        NS_UTF8_STRING_ENCODING,
                    );
                    msg_void_0(data, sels.release);
                    if !ns.is_null() {
                        return Ok(ns);
                    }
                }
            }
            let s_raw = msg_id_0(classes.ns_string, sels.alloc);
            let ns = msg_init_bytes_len(
                s_raw,
                sels.init_with_cstring_length,
                text.as_ptr(),
                text.len(),
            );
            ensure!(!ns.is_null(), "NSString allocation failed");
            Ok(ns)
        }
    }

    pub fn lookup_nsstring_global(
        classes: &CocoaClasses,
        sels: &Selectors,
        framework_dylib_path: &CStr,
        symbol: &CStr,
        fallback_literal: &str,
    ) -> Result<*mut c_void> {
        // SAFETY: `framework_dylib_path` and `symbol` are valid C strings; if the
        // exported `NSString * const` symbol is present, dereferencing it yields
        // the process-lifetime constant `NSString*`.
        unsafe {
            let handle = ffi::dlopen(
                framework_dylib_path.as_ptr(),
                RTLD_LAZY | RTLD_LOCAL,
            );
            if !handle.is_null() {
                let sym = ffi::dlsym(handle, symbol.as_ptr());
                if !sym.is_null() {
                    let ns_str = *(sym.cast::<*mut c_void>());
                    if !ns_str.is_null() {
                        return Ok(ns_str);
                    }
                }
            }
        }
        nsstring_from_str(classes, sels, fallback_literal)
    }

    pub fn activate_process(initial: bool) {
        #[cfg(target_arch = "powerpc")]
        unsafe {
            ffi::__ctb_ppc_macos_gui_activate_process(i32::from(initial));
        }
        #[cfg(not(target_arch = "powerpc"))]
        unsafe {
            if initial {
                let _ = ffi::NSGetUncaughtExceptionHandler();
                let _ = ffi::NSApplicationLoad();
            }
            let mut psn = ProcessSerialNumber {
                high_long_of_psn: 0,
                low_long_of_psn: 2,
            };
            let _ = ffi::GetCurrentProcess(&raw mut psn);
            if initial {
                let _ = ffi::TransformProcessType(
                    &raw const psn,
                    PROCESS_TRANSFORM_FOREGROUND,
                );
            }
            let _ = ffi::SetFrontProcess(&raw const psn);
        }
    }

    pub fn query_main_display_height(
        classes: &CocoaClasses,
        sels: &Selectors,
    ) -> usize {
        #[cfg(target_arch = "powerpc")]
        let cg_h = unsafe { ffi::__ctb_ppc_macos_main_display_height() };
        #[cfg(not(target_arch = "powerpc"))]
        let cg_h = unsafe { ffi::CGDisplayPixelsHigh(ffi::CGMainDisplayID()) };

        if cg_h > 0 {
            return cg_h;
        }

        // Rhapsody 5.3 / OpenStep fallback: query `[[NSScreen mainScreen] frame]`.
        // Ensure `[NSApplication sharedApplication]` has connected to the
        // Display PostScript WindowServer first so `_PScountframebuffers`
        // never dereferences a null `DPSContext` on Rhapsody 5.3.
        if !classes.ns_screen.is_null() {
            if !classes.ns_application.is_null() {
                // SAFETY: `+sharedApplication` is idempotent on OpenStep 4.2+.
                let _ = unsafe {
                    msg_id_0(classes.ns_application, sels.shared_application)
                };
            }
            // SAFETY: `[NSScreen mainScreen]` and `-[NSScreen frame]` are OpenStep 4.2+ selectors.
            let main_scr = unsafe { msg_id_0(classes.ns_screen, sels.main_screen) };
            if !main_scr.is_null() {
                let rect = unsafe { msg_rect_0(main_scr, sels.frame) };
                // Reason for fallback: non-finite screen height defaults to standard 768px placement height
                #[cfg(target_pointer_width = "64")]
                let h_f32 = f64_to_f32_approx(rect.size.height).unwrap_or(768.0);
                #[cfg(target_pointer_width = "32")]
                let h_f32 = rect.size.height;
                if let Ok(h_u16) =
                    f32_to_u16_approx(h_f32.clamp(240.0, 8192.0).round())
                {
                    return usize::from(h_u16);
                }
            }
        }
        768
    }
}
