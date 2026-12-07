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

//! Native macOS (`AppKit` / `CoreFoundation` / `HIServices`) software-rendered
//! `egui` backend compatible from Mac OS X 10.4 Tiger (`Darwin 8`) through
//! modern macOS (`powerpc`, `x86`, `x86_64`, and `aarch64`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::ffi::{CStr, c_char, c_void};
use std::ptr;
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
use ctb_utilities::math::approx_float::f32_to_u16_approx;
#[cfg(target_pointer_width = "64")]
use ctb_utilities::math::approx_float::f64_to_f32_approx;
use egui::{
    Pos2, RawInput, Rect, SafeAreaInsets, ViewportId, ViewportIdMap,
    ViewportInfo,
};
use egui_software_backend::{
    App, BufferMutRef, ColorFieldOrder, EguiSoftwareRender, SoftwareBackend,
    SoftwareBackendAppConfiguration,
};

#[cfg(target_pointer_width = "32")]
type CGFloat = f32;
#[cfg(target_pointer_width = "64")]
type CGFloat = f64;

type ObjCBool = u8;
const OBJC_NO: ObjCBool = 0;
const OBJC_YES: ObjCBool = 1;

const RTLD_LAZY: i32 = 0x1;
const RTLD_LOCAL: i32 = 0x4;

const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const NS_UTF8_STRING_ENCODING: usize = 4;
#[cfg(not(target_arch = "powerpc"))]
const PROCESS_TRANSFORM_FOREGROUND: u32 = 1;

const NS_WINDOW_STYLE_TITLED: usize = 1 << 0;
const NS_WINDOW_STYLE_CLOSABLE: usize = 1 << 1;
const NS_WINDOW_STYLE_MINIATURIZABLE: usize = 1 << 2;
const NS_BACKING_STORE_BUFFERED: usize = 2;

const NS_EVENT_LEFT_MOUSE_DOWN: usize = 1;
const NS_EVENT_LEFT_MOUSE_UP: usize = 2;
const NS_EVENT_RIGHT_MOUSE_DOWN: usize = 3;
const NS_EVENT_RIGHT_MOUSE_UP: usize = 4;
const NS_EVENT_MOUSE_MOVED: usize = 5;
const NS_EVENT_LEFT_MOUSE_DRAGGED: usize = 6;
const NS_EVENT_RIGHT_MOUSE_DRAGGED: usize = 7;
const NS_EVENT_KEY_DOWN: usize = 10;
const NS_EVENT_KEY_UP: usize = 11;
const NS_EVENT_FLAGS_CHANGED: usize = 12;
const NS_EVENT_OTHER_MOUSE_DOWN: usize = 25;
const NS_EVENT_OTHER_MOUSE_UP: usize = 26;
const NS_EVENT_OTHER_MOUSE_DRAGGED: usize = 27;

const NS_SHIFT_KEY_MASK: usize = 1 << 17;
const NS_CONTROL_KEY_MASK: usize = 1 << 18;
const NS_ALTERNATE_KEY_MASK: usize = 1 << 19;
const NS_COMMAND_KEY_MASK: usize = 1 << 20;

#[cfg(not(target_arch = "powerpc"))]
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ProcessSerialNumber {
    high_long_of_psn: u32,
    low_long_of_psn: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSPoint {
    x: CGFloat,
    y: CGFloat,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSSize {
    width: CGFloat,
    height: CGFloat,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSRect {
    origin: NSPoint,
    size: NSSize,
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "macOS system framework FFI declarations")]
mod ffi {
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
mod runtime {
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

/// Detects whether macOS Dark Mode (`AppleInterfaceStyle == "Dark"`) is active.
/// On Mac OS X 10.4 Tiger through 10.13 High Sierra, returns `Some(false)`.
#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "CoreFoundation CFPreferences FFI lookup")]
pub(crate) fn detect_macos_dark_mode() -> Option<bool> {
    let key = runtime::cfstring_from_str("AppleInterfaceStyle").ok()?;
    let domain =
        runtime::cfstring_from_str("kCFPreferencesAnyApplication").ok()?;
    // SAFETY: `key` and `domain` are non-null `CFStringRef`s released below.
    let val = unsafe { ffi::CFPreferencesCopyAppValue(key, domain) };
    // SAFETY: Releasing owned `CFStringRef`s created by `CFStringCreateWithBytes`.
    unsafe {
        ffi::CFRelease(key);
        ffi::CFRelease(domain);
    }
    if val.is_null() {
        return Some(false);
    }
    let mut is_dark = false;
    // SAFETY: `val` is a non-null `CFPropertyListRef` owned by this caller.
    unsafe {
        if ffi::CFGetTypeID(val) == ffi::CFStringGetTypeID() {
            let mut buf: [c_char; 32] = [0; 32];
            if ffi::CFStringGetCString(
                val,
                buf.as_mut_ptr(),
                32,
                CF_STRING_ENCODING_UTF8,
            ) != 0
            {
                let s = CStr::from_ptr(buf.as_ptr()).to_string_lossy();
                is_dark = s.eq_ignore_ascii_case("dark");
            }
        }
        ffi::CFRelease(val);
    }
    Some(is_dark)
}

#[cfg(target_os = "macos")]
struct Selectors {
    alloc: *mut c_void,
    init: *mut c_void,
    release: *mut c_void,
    responds_to_selector: *mut c_void,
    instances_respond_to_selector: *mut c_void,
    init_with_bytes_length_encoding: *mut c_void,
    init_with_data_encoding: *mut c_void,
    init_with_bytes_length: *mut c_void,
    init_with_cstring_length: *mut c_void,
    c_string: *mut c_void,
    main_screen: *mut c_void,
    frame: *mut c_void,
    shared_application: *mut c_void,
    finish_launching: *mut c_void,
    activate_ignoring_other_apps: *mut c_void,
    send_event: *mut c_void,
    update_windows: *mut c_void,
    next_event: *mut c_void,
    date_with_time_interval_since_now: *mut c_void,
    init_window: *mut c_void,
    set_title: *mut c_void,
    set_accepts_mouse_moved: *mut c_void,
    set_released_when_closed: *mut c_void,
    set_content_view: *mut c_void,
    make_key_and_order_front: *mut c_void,
    is_visible: *mut c_void,
    flush_window: *mut c_void,
    close: *mut c_void,
    init_with_frame: *mut c_void,
    set_image_scaling: *mut c_void,
    set_editable: *mut c_void,
    set_animates: *mut c_void,
    set_image: *mut c_void,
    display: *mut c_void,
    init_bitmap_rep: *mut c_void,
    bitmap_data: *mut c_void,
    init_with_size: *mut c_void,
    add_representation: *mut c_void,
    ev_type: *mut c_void,
    ev_window: *mut c_void,
    ev_location_in_window: *mut c_void,
    ev_modifier_flags: *mut c_void,
    ev_key_code: *mut c_void,
    ev_is_a_repeat: *mut c_void,
    ev_characters: *mut c_void,
    utf8_string: *mut c_void,
    general_pasteboard: *mut c_void,
    array_with_object: *mut c_void,
    declare_types: *mut c_void,
    set_pb_string: *mut c_void,
    string_for_type: *mut c_void,
    pb_types: *mut c_void,
}

#[cfg(target_os = "macos")]
impl Selectors {
    fn load() -> Self {
        use runtime::sel;
        Self {
            alloc: sel(c"alloc"),
            init: sel(c"init"),
            release: sel(c"release"),
            responds_to_selector: sel(c"respondsToSelector:"),
            instances_respond_to_selector: sel(c"instancesRespondToSelector:"),
            init_with_bytes_length_encoding: sel(
                c"initWithBytes:length:encoding:",
            ),
            init_with_data_encoding: sel(c"initWithData:encoding:"),
            init_with_bytes_length: sel(c"initWithBytes:length:"),
            init_with_cstring_length: sel(c"initWithCString:length:"),
            c_string: sel(c"cString"),
            main_screen: sel(c"mainScreen"),
            frame: sel(c"frame"),
            shared_application: sel(c"sharedApplication"),
            finish_launching: sel(c"finishLaunching"),
            activate_ignoring_other_apps: sel(c"activateIgnoringOtherApps:"),
            send_event: sel(c"sendEvent:"),
            update_windows: sel(c"updateWindows"),
            next_event: sel(
                c"nextEventMatchingMask:untilDate:inMode:dequeue:",
            ),
            date_with_time_interval_since_now: sel(
                c"dateWithTimeIntervalSinceNow:",
            ),
            init_window: sel(
                c"initWithContentRect:styleMask:backing:defer:",
            ),
            set_title: sel(c"setTitle:"),
            set_accepts_mouse_moved: sel(c"setAcceptsMouseMovedEvents:"),
            set_released_when_closed: sel(c"setReleasedWhenClosed:"),
            set_content_view: sel(c"setContentView:"),
            make_key_and_order_front: sel(c"makeKeyAndOrderFront:"),
            is_visible: sel(c"isVisible"),
            flush_window: sel(c"flushWindow"),
            close: sel(c"close"),
            init_with_frame: sel(c"initWithFrame:"),
            set_image_scaling: sel(c"setImageScaling:"),
            set_editable: sel(c"setEditable:"),
            set_animates: sel(c"setAnimates:"),
            set_image: sel(c"setImage:"),
            display: sel(c"display"),
            init_bitmap_rep: sel(
                c"initWithBitmapDataPlanes:pixelsWide:pixelsHigh:bitsPerSample:samplesPerPixel:hasAlpha:isPlanar:colorSpaceName:bytesPerRow:bitsPerPixel:",
            ),
            bitmap_data: sel(c"bitmapData"),
            init_with_size: sel(c"initWithSize:"),
            add_representation: sel(c"addRepresentation:"),
            ev_type: sel(c"type"),
            ev_window: sel(c"window"),
            ev_location_in_window: sel(c"locationInWindow"),
            ev_modifier_flags: sel(c"modifierFlags"),
            ev_key_code: sel(c"keyCode"),
            ev_is_a_repeat: sel(c"isARepeat"),
            ev_characters: sel(c"characters"),
            utf8_string: sel(c"UTF8String"),
            general_pasteboard: sel(c"generalPasteboard"),
            array_with_object: sel(c"arrayWithObject:"),
            declare_types: sel(c"declareTypes:owner:"),
            set_pb_string: sel(c"setString:forType:"),
            string_for_type: sel(c"stringForType:"),
            pb_types: sel(c"types"),
        }
    }
}

#[cfg(target_os = "macos")]
struct CocoaClasses {
    ns_autorelease_pool: *mut c_void,
    ns_string: *mut c_void,
    ns_data: *mut c_void,
    ns_screen: *mut c_void,
    ns_application: *mut c_void,
    ns_date: *mut c_void,
    ns_window: *mut c_void,
    ns_image_view: *mut c_void,
    ns_bitmap_image_rep: *mut c_void,
    ns_image: *mut c_void,
    ns_pasteboard: *mut c_void,
    ns_array: *mut c_void,
}

#[cfg(target_os = "macos")]
impl CocoaClasses {
    fn load() -> Result<Self> {
        use runtime::get_class;
        Ok(Self {
            ns_autorelease_pool: get_class(c"NSAutoreleasePool")?,
            ns_string: get_class(c"NSString")?,
            ns_data: get_class(c"NSData")?,
            ns_screen: get_class(c"NSScreen")?,
            ns_application: get_class(c"NSApplication")?,
            ns_date: get_class(c"NSDate")?,
            ns_window: get_class(c"NSWindow")?,
            ns_image_view: get_class(c"NSImageView")?,
            ns_bitmap_image_rep: get_class(c"NSBitmapImageRep")?,
            ns_image: get_class(c"NSImage")?,
            ns_pasteboard: get_class(c"NSPasteboard")?,
            ns_array: get_class(c"NSArray")?,
        })
    }
}

#[cfg(target_os = "macos")]
#[allow(
    unsafe_code,
    clippy::too_many_lines,
    reason = "macOS Cocoa windowing and event loop initialization"
)]
pub(crate) fn run_app_with_macos_backend<T: App>(
    settings: &SoftwareBackendAppConfiguration,
    egui_app_factory: impl FnOnce(egui::Context) -> T,
) -> Result<()> {
    // Load Foundation/AppKit and promote standalone Mach-O executables to
    // foreground GUI processes when supported by the running OS.
    runtime::activate_process(true);

    let classes = CocoaClasses::load()?;
    let sels = Selectors::load();

    // SAFETY: Standard `[[NSAutoreleasePool alloc] init]` for setup scope.
    let setup_pool = unsafe {
        let raw = runtime::msg_id_0(classes.ns_autorelease_pool, sels.alloc);
        runtime::msg_id_0(raw, sels.init)
    };

    let run_loop_mode = runtime::lookup_nsstring_global(
        &classes,
        &sels,
        c"/System/Library/Frameworks/Foundation.framework/Foundation",
        c"NSDefaultRunLoopMode",
        "NSDefaultRunLoopMode",
    )?;
    // In OpenStep, Rhapsody, and macOS AppKit, `NSStringPboardType`'s runtime
    // string value is `"NeXT plain ascii pasteboard type"` (retained from
    // NeXTSTEP for `pbs` wire compatibility), NOT `"NSStringPboardType"`.
    let pboard_string_type = runtime::lookup_nsstring_global(
        &classes,
        &sels,
        c"/System/Library/Frameworks/AppKit.framework/AppKit",
        c"NSStringPboardType",
        "NeXT plain ascii pasteboard type",
    )?;
    let device_rgb_space = runtime::lookup_nsstring_global(
        &classes,
        &sels,
        c"/System/Library/Frameworks/AppKit.framework/AppKit",
        c"NSDeviceRGBColorSpace",
        "NSDeviceRGBColorSpace",
    )?;

    // Reason for fallback: when callers omit an explicit inner_size on ViewportBuilder, default to the standard 600x500 installer window dimensions
    let size = settings
        .viewport_builder
        .inner_size
        .unwrap_or(egui::Vec2::new(600.0, 500.0));
    let width_u16 = f32_to_u16_approx(size.x.clamp(320.0, 4096.0).round())?;
    let height_u16 = f32_to_u16_approx(size.y.clamp(240.0, 4096.0).round())?;
    let width = usize::from(width_u16);
    let height = usize::from(height_u16);

    // SAFETY: Initialize `NSApp` and its WindowServer connection before
    // querying `NSScreen` so pre-Quartz Display PostScript (`_PScountframebuffers`
    // on Mac OS X Server 1.0 / Rhapsody 5.3) has an active `DPSContext`.
    let ns_app = unsafe {
        let app =
            runtime::msg_id_0(classes.ns_application, sels.shared_application);
        ensure!(
            !app.is_null(),
            "NSApplication sharedApplication returned null"
        );
        runtime::msg_void_0(app, sels.finish_launching);
        app
    };

    // Position the installer near the top-left of the desktop (below the 22px
    // menu bar and well clear of the Dock) so external windows opened on the
    // right do not overlap it.
    let screen_h = runtime::query_main_display_height(&classes, &sels);
    let cocoa_origin_y = screen_h.saturating_sub(height).saturating_sub(68);
    let win_w_cg = CGFloat::from(width_u16);
    let win_h_cg = CGFloat::from(height_u16);
    // Reason for fallback: if CGDisplayPixelsHigh reports an oversized virtual display height exceeding u16::MAX, place the window at a safe visible y=120 offset
    let origin_y_u16 = u16::try_from(cocoa_origin_y).unwrap_or(120);
    let content_rect = NSRect {
        origin: NSPoint {
            x: CGFloat::from(8u16),
            y: CGFloat::from(origin_y_u16),
        },
        size: NSSize {
            width: win_w_cg,
            height: win_h_cg,
        },
    };

    // SAFETY: Creates buffered `NSWindow` + `NSImageView`, sets window title,
    // and orders window front with keyboard focus.
    let (ns_window, image_view) = unsafe {
        let style = NS_WINDOW_STYLE_TITLED
            | NS_WINDOW_STYLE_CLOSABLE
            | NS_WINDOW_STYLE_MINIATURIZABLE;
        let win_alloc = runtime::msg_id_0(classes.ns_window, sels.alloc);
        let win = runtime::msg_init_window(
            win_alloc,
            sels.init_window,
            content_rect,
            style,
            NS_BACKING_STORE_BUFFERED,
            OBJC_NO,
        );
        ensure!(!win.is_null(), "Failed to create NSWindow");
        runtime::msg_void_bool(win, sels.set_released_when_closed, OBJC_NO);
        runtime::msg_void_bool(win, sels.set_accepts_mouse_moved, OBJC_YES);

        if let Some(title) = settings.viewport_builder.title.as_deref() {
            if let Ok(ns_title) =
                runtime::nsstring_from_str(&classes, &sels, title)
            {
                runtime::msg_void_id(win, sels.set_title, ns_title);
                runtime::msg_void_0(ns_title, sels.release);
            }
        }

        let view_frame = NSRect {
            origin: NSPoint { x: 0.0, y: 0.0 },
            size: NSSize {
                width: win_w_cg,
                height: win_h_cg,
            },
        };
        let iv_alloc = runtime::msg_id_0(classes.ns_image_view, sels.alloc);
        let iv =
            runtime::msg_id_rect(iv_alloc, sels.init_with_frame, view_frame);
        ensure!(!iv.is_null(), "Failed to create NSImageView");
        runtime::msg_void_usize(iv, sels.set_image_scaling, 0);
        runtime::msg_void_bool(iv, sels.set_editable, OBJC_NO);
        if runtime::msg_bool_id(iv, sels.responds_to_selector, sels.set_animates)
        {
            runtime::msg_void_bool(iv, sels.set_animates, OBJC_NO);
        }
        runtime::msg_void_id(win, sels.set_content_view, iv);
        (win, iv)
    };

    let egui_context = egui::Context::default();
    let mut app = egui_app_factory(egui_context.clone());
    let mut software_backend = SoftwareBackend::new();
    let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Rgba)
        .with_allow_raster_opt(settings.allow_raster_opt)
        .with_convert_tris_to_rects(settings.convert_tris_to_rects)
        .with_caching(settings.caching);

    let pixel_count = width.saturating_mul(height);
    let mut pixels = vec![[255u8; 4]; pixel_count];
    let mut last_uploaded_pixels: Vec<[u8; 4]> = Vec::new();
    let mut force_upload = true;
    let mut window_shown = false;
    let mut rendered_frames: u8 = 0;
    let mut frames_to_render: u8 = 3;
    let mut next_repaint_deadline: Option<Instant> = None;
    let mut current_modifiers = egui::Modifiers::default();
    let mut deferred_input_events: Vec<egui::Event> = Vec::new();
    let start_time = Instant::now();
    let frame_interval = Duration::from_millis(16);
    let mut should_quit = false;

    // SAFETY: Release setup autorelease pool before entering frame loop.
    unsafe {
        if !setup_pool.is_null() {
            runtime::msg_void_0(setup_pool, sels.release);
        }
    }

    while !should_quit {
        let frame_start = Instant::now();
        // SAFETY: Per-frame `NSAutoreleasePool` prevents Cocoa temporary objects
        // (`NSEvent`, `NSDate`, `NSString`) from accumulating across frames.
        let frame_pool = unsafe {
            let raw =
                runtime::msg_id_0(classes.ns_autorelease_pool, sels.alloc);
            runtime::msg_id_0(raw, sels.init)
        };

        let mut input_events = std::mem::take(&mut deferred_input_events);
        let mut saw_cocoa_event = false;
        let mut yielded_after_button = false;

        loop {
            // SAFETY: Poll next queued `NSEvent` non-blockingly (`0.0` timeout).
            let ev = unsafe {
                let poll_date = runtime::msg_id_f64(
                    classes.ns_date,
                    sels.date_with_time_interval_since_now,
                    0.0,
                );
                runtime::msg_next_event(
                    ns_app,
                    sels.next_event,
                    usize::MAX,
                    poll_date,
                    run_loop_mode,
                    OBJC_YES,
                )
            };
            if ev.is_null() {
                break;
            }
            saw_cocoa_event = true;
            let prev_len = input_events.len();
            if dispatch_cocoa_event(
                &classes,
                &sels,
                ns_app,
                ns_window,
                NSSize {
                    width: win_w_cg,
                    height: win_h_cg,
                },
                pboard_string_type,
                ev,
                &mut current_modifiers,
                &mut input_events,
            ) {
                should_quit = true;
                break;
            }
            // Process each mouse button transition or Tab focus-advance key in
            // its own egui pass: trailing PointerMoved events would otherwise
            // overwrite interact_pos before click hit-testing, and egui stores
            // only a single FocusDirection per pass for Key::Tab.
            if input_events.get(prev_len..).is_some_and(|added| {
                added.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::PointerButton { .. }
                            | egui::Event::Key {
                                key: egui::Key::Tab,
                                pressed: true,
                                ..
                            }
                    )
                })
            }) {
                yielded_after_button = true;
                break;
            }
        }

        // Check if the user closed the window via the Aqua red close button.
        // SAFETY: `ns_window` is valid until loop exit (`releasedWhenClosed == NO`).
        if !should_quit
            && window_shown
            && unsafe { !runtime::msg_bool_0(ns_window, sels.is_visible) }
        {
            should_quit = true;
        }

        if saw_cocoa_event || !input_events.is_empty() {
            frames_to_render = frames_to_render.max(2);
        }
        if let Some(deadline) = next_repaint_deadline {
            if Instant::now() >= deadline {
                frames_to_render = frames_to_render.max(1);
            }
        }

        if !should_quit && frames_to_render > 0 {
            frames_to_render = frames_to_render.saturating_sub(1);

            let raw_input = build_macos_raw_input(
                f32::from(width_u16),
                f32::from(height_u16),
                Some(start_time.elapsed().as_secs_f64()),
                current_modifiers,
                input_events,
            );

            let full_output = egui_context.run(raw_input, |ctx| {
                app.update(ctx, &mut software_backend);
            });

            for cmd in &full_output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = cmd {
                    write_pasteboard_string(
                        &classes,
                        &sels,
                        pboard_string_type,
                        text,
                    );
                }
            }

            let mut close_requested = false;
            let mut repaint_delay = Duration::MAX;
            if let Some(vp_out) =
                full_output.viewport_output.get(&ViewportId::ROOT)
            {
                repaint_delay = vp_out.repaint_delay;
                for command in &vp_out.commands {
                    match command {
                        egui::ViewportCommand::Close => close_requested = true,
                        egui::ViewportCommand::Title(title) => {
                            if let Ok(ns_title) =
                                runtime::nsstring_from_str(
                                    &classes, &sels, title,
                                )
                            {
                                // SAFETY: Sets NSWindow title and releases owned NSString.
                                unsafe {
                                    runtime::msg_void_id(
                                        ns_window,
                                        sels.set_title,
                                        ns_title,
                                    );
                                    runtime::msg_void_0(
                                        ns_title,
                                        sels.release,
                                    );
                                }
                            }
                        }
                        egui::ViewportCommand::RequestCut => {
                            deferred_input_events.push(egui::Event::Cut);
                        }
                        egui::ViewportCommand::RequestCopy => {
                            deferred_input_events.push(egui::Event::Copy);
                        }
                        egui::ViewportCommand::RequestPaste => {
                            if let Some(text) = read_pasteboard_string(
                                &classes,
                                &sels,
                                pboard_string_type,
                            ) {
                                let normalized = text.replace("\r\n", "\n");
                                if !normalized.is_empty() {
                                    deferred_input_events
                                        .push(egui::Event::Paste(normalized));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }

            if !deferred_input_events.is_empty() {
                frames_to_render = frames_to_render.max(2);
            }
            if repaint_delay.is_zero() {
                frames_to_render = frames_to_render.max(1);
                next_repaint_deadline = None;
            } else {
                next_repaint_deadline =
                    Instant::now().checked_add(repaint_delay);
            }

            let primitives = egui_context
                .tessellate(full_output.shapes, full_output.pixels_per_point);

            let mut buffer_ref = BufferMutRef::new(&mut pixels, width, height);
            buffer_ref.data.fill([255, 255, 255, 255]);
            renderer.render(
                &mut buffer_ref,
                &primitives,
                &full_output.textures_delta,
                full_output.pixels_per_point,
            );
            for px in buffer_ref.data.iter_mut() {
                px[3] = 255;
            }

            rendered_frames = rendered_frames.saturating_add(1);
            if rendered_frames >= 2
                && (force_upload
                    || buffer_ref.data != last_uploaded_pixels.as_slice())
            {
                present_rgba_frame(
                    &classes,
                    &sels,
                    ns_window,
                    image_view,
                    device_rgb_space,
                    width_u16,
                    height_u16,
                    buffer_ref.data,
                )?;
                last_uploaded_pixels.clear();
                last_uploaded_pixels.extend_from_slice(buffer_ref.data);
                force_upload = false;
            }

            if !window_shown && rendered_frames >= 2 && !close_requested {
                // SAFETY: Orders the populated NSWindow front and activates NSApp
                // only after the settled 2-pass initial egui frame is in the view.
                unsafe {
                    runtime::msg_void_id(
                        ns_window,
                        sels.make_key_and_order_front,
                        ptr::null_mut(),
                    );
                    runtime::msg_void_bool(
                        ns_app,
                        sels.activate_ignoring_other_apps,
                        OBJC_YES,
                    );
                    runtime::msg_void_0(ns_window, sels.flush_window);
                }
                window_shown = true;
            }

            if close_requested {
                should_quit = true;
            }
        }

        // SAFETY: Release per-frame autorelease pool.
        unsafe {
            if !frame_pool.is_null() {
                runtime::msg_void_0(frame_pool, sels.release);
            }
        }

        if !should_quit && window_shown && !yielded_after_button {
            if let Some(rem) = frame_interval.checked_sub(frame_start.elapsed())
            {
                std::thread::sleep(rem);
            }
        }
    }

    app.on_exit(&egui_context);
    // SAFETY: Close and release our retained `NSImageView` and `NSWindow`.
    unsafe {
        runtime::msg_void_0(ns_window, sels.close);
        runtime::msg_void_0(image_view, sels.release);
        runtime::msg_void_0(ns_window, sels.release);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[expect(
    clippy::too_many_arguments,
    reason = "frame presentation bridges Cocoa classes, selectors, and pixel slice"
)]
#[allow(unsafe_code, reason = "NSBitmapImageRep / NSImage pixel upload")]
fn present_rgba_frame(
    classes: &CocoaClasses,
    sels: &Selectors,
    ns_window: *mut c_void,
    image_view: *mut c_void,
    device_rgb_space: *mut c_void,
    width_u16: u16,
    height_u16: u16,
    pixels: &[[u8; 4]],
) -> Result<()> {
    let width = usize::from(width_u16);
    let height = usize::from(height_u16);
    let w_isize = isize::try_from(width_u16).context("width exceeds isize")?;
    let h_isize =
        isize::try_from(height_u16).context("height exceeds isize")?;
    let row_bytes = width.checked_mul(4).context("row stride overflow")?;
    let row_isize =
        isize::try_from(row_bytes).context("row stride exceeds isize")?;
    let total_bytes = row_bytes
        .checked_mul(height)
        .context("frame byte length overflow")?;

    // SAFETY: Passing `planes = null` tells `NSBitmapImageRep` to allocate and
    // own its internal pixel buffer; we copy `total_bytes` of opaque RGBA into it.
    unsafe {
        let rep_alloc =
            runtime::msg_id_0(classes.ns_bitmap_image_rep, sels.alloc);
        let rep = runtime::msg_init_bitmap_rep(
            rep_alloc,
            sels.init_bitmap_rep,
            ptr::null_mut(),
            w_isize,
            h_isize,
            8,
            4,
            OBJC_YES,
            OBJC_NO,
            device_rgb_space,
            row_isize,
            32,
        );
        ensure!(!rep.is_null(), "NSBitmapImageRep allocation failed");
        let dst = runtime::msg_u8ptr_0(rep, sels.bitmap_data);
        ensure!(!dst.is_null(), "NSBitmapImageRep bitmapData is null");
        ptr::copy_nonoverlapping(
            pixels.as_ptr().cast::<u8>(),
            dst,
            total_bytes,
        );

        let img_size = NSSize {
            width: CGFloat::from(width_u16),
            height: CGFloat::from(height_u16),
        };
        let img_alloc = runtime::msg_id_0(classes.ns_image, sels.alloc);
        let img =
            runtime::msg_id_size(img_alloc, sels.init_with_size, img_size);
        ensure!(!img.is_null(), "NSImage allocation failed");
        runtime::msg_void_id(img, sels.add_representation, rep);
        runtime::msg_void_id(image_view, sels.set_image, img);
        runtime::msg_void_0(image_view, sels.display);
        runtime::msg_void_0(ns_window, sels.flush_window);
        runtime::msg_void_0(img, sels.release);
        runtime::msg_void_0(rep, sels.release);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "Cocoa event translation covers mouse, keyboard, modifiers, and clipboard"
)]
#[allow(unsafe_code, reason = "NSEvent Objective-C message inspection")]
fn dispatch_cocoa_event(
    classes: &CocoaClasses,
    sels: &Selectors,
    ns_app: *mut c_void,
    ns_window: *mut c_void,
    view_size: NSSize,
    pboard_string_type: *mut c_void,
    ev: *mut c_void,
    current_modifiers: &mut egui::Modifiers,
    output: &mut Vec<egui::Event>,
) -> bool {
    // SAFETY: `ev` is a valid `NSEvent*` dequeued from `NSApp`.
    let ev_type = unsafe { runtime::msg_usize_0(ev, sels.ev_type) };

    match ev_type {
        NS_EVENT_LEFT_MOUSE_DOWN
        | NS_EVENT_LEFT_MOUSE_UP
        | NS_EVENT_RIGHT_MOUSE_DOWN
        | NS_EVENT_RIGHT_MOUSE_UP
        | NS_EVENT_MOUSE_MOVED
        | NS_EVENT_LEFT_MOUSE_DRAGGED
        | NS_EVENT_RIGHT_MOUSE_DRAGGED
        | NS_EVENT_OTHER_MOUSE_DOWN
        | NS_EVENT_OTHER_MOUSE_UP
        | NS_EVENT_OTHER_MOUSE_DRAGGED => {
            // SAFETY: Query event window, location, modifiers, and view bounds.
            let ev_win = unsafe { runtime::msg_id_0(ev, sels.ev_window) };
            if ev_win != ns_window {
                unsafe {
                    runtime::msg_void_id(ns_app, sels.send_event, ev);
                }
                return false;
            }

            let flags =
                unsafe { runtime::msg_usize_0(ev, sels.ev_modifier_flags) };
            *current_modifiers = modifiers_from_cocoa_flags(flags);

            let loc =
                unsafe { runtime::msg_point_0(ev, sels.ev_location_in_window) };
            let Some(pos) = cocoa_point_to_egui_pos(loc, view_size) else {
                // Click/drag in the Aqua title bar (e.g. close/minimize/move):
                // hand directly to NSApp so standard window chrome works.
                unsafe {
                    runtime::msg_void_id(ns_app, sels.send_event, ev);
                    runtime::msg_void_0(ns_app, sels.update_windows);
                }
                return false;
            };

            let is_down = matches!(
                ev_type,
                NS_EVENT_LEFT_MOUSE_DOWN
                    | NS_EVENT_RIGHT_MOUSE_DOWN
                    | NS_EVENT_OTHER_MOUSE_DOWN
            );
            if is_down {
                // Activate immediately on content click (click-through) so a
                // single click after switching from an external window focuses
                // the clicked egui control right away.
                runtime::activate_process(false);
                unsafe {
                    runtime::msg_void_bool(
                        ns_app,
                        sels.activate_ignoring_other_apps,
                        OBJC_YES,
                    );
                    runtime::msg_void_id(
                        ns_window,
                        sels.make_key_and_order_front,
                        ptr::null_mut(),
                    );
                }
            }

            output.push(egui::Event::PointerMoved(pos));
            match ev_type {
                NS_EVENT_LEFT_MOUSE_DOWN | NS_EVENT_LEFT_MOUSE_UP => {
                    output.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: ev_type == NS_EVENT_LEFT_MOUSE_DOWN,
                        modifiers: *current_modifiers,
                    });
                }
                NS_EVENT_RIGHT_MOUSE_DOWN | NS_EVENT_RIGHT_MOUSE_UP => {
                    output.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Secondary,
                        pressed: ev_type == NS_EVENT_RIGHT_MOUSE_DOWN,
                        modifiers: *current_modifiers,
                    });
                }
                NS_EVENT_OTHER_MOUSE_DOWN | NS_EVENT_OTHER_MOUSE_UP => {
                    output.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Middle,
                        pressed: ev_type == NS_EVENT_OTHER_MOUSE_DOWN,
                        modifiers: *current_modifiers,
                    });
                }
                _ => {}
            }
            false
        }
        NS_EVENT_FLAGS_CHANGED => {
            // SAFETY: Query modifier flags from `NSEvent`.
            let flags =
                unsafe { runtime::msg_usize_0(ev, sels.ev_modifier_flags) };
            *current_modifiers = modifiers_from_cocoa_flags(flags);
            false
        }
        NS_EVENT_KEY_DOWN | NS_EVENT_KEY_UP => {
            let pressed = ev_type == NS_EVENT_KEY_DOWN;
            // SAFETY: Query modifier flags, virtual keyCode, repeat flag, and characters.
            let flags =
                unsafe { runtime::msg_usize_0(ev, sels.ev_modifier_flags) };
            *current_modifiers = modifiers_from_cocoa_flags(flags);
            let keycode = unsafe { runtime::msg_u16_0(ev, sels.ev_key_code) };
            let repeat = if pressed {
                unsafe { runtime::msg_bool_0(ev, sels.ev_is_a_repeat) }
            } else {
                false
            };

            let shortcut_active =
                current_modifiers.command || current_modifiers.ctrl;
            if pressed && shortcut_active {
                match keycode {
                    12 | 13 if current_modifiers.mac_cmd => {
                        // Cmd+Q (12) or Cmd+W (13)
                        return true;
                    }
                    8 => {
                        output.push(egui::Event::Copy);
                        return false;
                    }
                    7 => {
                        output.push(egui::Event::Cut);
                        return false;
                    }
                    9 => {
                        if let Some(text) = read_pasteboard_string(
                            classes,
                            sels,
                            pboard_string_type,
                        ) {
                            let normalized = text.replace("\r\n", "\n");
                            if !normalized.is_empty() {
                                output.push(egui::Event::Paste(normalized));
                            }
                        }
                        return false;
                    }
                    _ => {}
                }
            }

            if let Some(key) = egui_key_from_mac_keycode(keycode) {
                output.push(egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat,
                    modifiers: *current_modifiers,
                });
            }

            if pressed && !shortcut_active {
                // SAFETY: `[ev characters]` returns an autoreleased `NSString*`.
                let ns_chars =
                    unsafe { runtime::msg_id_0(ev, sels.ev_characters) };
                if let Some(raw_text) = nsstring_to_rust(sels, ns_chars) {
                    let clean = sanitize_cocoa_text_input(&raw_text);
                    if !clean.is_empty() {
                        output.push(egui::Event::Text(clean));
                    }
                }
            }
            false
        }
        _ => {
            // Forward system/AppKit events so WindowServer activation, window
            // movement, and focus notifications run normally.
            unsafe {
                runtime::msg_void_id(ns_app, sels.send_event, ev);
                runtime::msg_void_0(ns_app, sels.update_windows);
            }
            false
        }
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "NSString UTF8String extraction")]
fn nsstring_to_rust(sels: &Selectors, ns_str: *mut c_void) -> Option<String> {
    if ns_str.is_null() {
        return None;
    }
    // SAFETY: `ns_str` is a valid `NSString*`; prefer `UTF8String` (10.0+),
    // falling back to OpenStep `cString` on Rhapsody 5.3.
    let c_ptr = unsafe {
        if runtime::msg_bool_id(
            ns_str,
            sels.responds_to_selector,
            sels.utf8_string,
        ) {
            runtime::msg_cstr_0(ns_str, sels.utf8_string)
        } else {
            runtime::msg_cstr_0(ns_str, sels.c_string)
        }
    };
    if c_ptr.is_null() {
        return None;
    }
    // SAFETY: `c_ptr` is valid for the duration of the active autorelease pool.
    let text = unsafe { CStr::from_ptr(c_ptr) }
        .to_string_lossy()
        .into_owned();
    Some(text)
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "NSPasteboard read via Objective-C runtime")]
fn read_pasteboard_string(
    classes: &CocoaClasses,
    sels: &Selectors,
    pboard_string_type: *mut c_void,
) -> Option<String> {
    // SAFETY: Syncs `[pb types]` with `pbs` and reads `NSStringPboardType`
    // (`"NeXT plain ascii pasteboard type"` on Mac OS X 10.0+ and literal
    // `"NSStringPboardType"` on Rhapsody 5.3 / Mac OS X Server 1.0).
    unsafe {
        let pb =
            runtime::msg_id_0(classes.ns_pasteboard, sels.general_pasteboard);
        if pb.is_null() {
            return None;
        }
        let _ = runtime::msg_id_0(pb, sels.pb_types);
        let ns_str =
            runtime::msg_id_id(pb, sels.string_for_type, pboard_string_type);
        if let Some(text) = nsstring_to_rust(sels, ns_str) {
            if !text.is_empty() {
                return Some(text);
            }
        }
        let Ok(rhap_type) =
            runtime::nsstring_from_str(classes, sels, "NSStringPboardType")
        else {
            return None;
        };
        let alt_ns =
            runtime::msg_id_id(pb, sels.string_for_type, rhap_type);
        let alt_text = nsstring_to_rust(sels, alt_ns);
        runtime::msg_void_0(rhap_type, sels.release);
        alt_text
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "NSPasteboard write via Objective-C runtime")]
fn write_pasteboard_string(
    classes: &CocoaClasses,
    sels: &Selectors,
    pboard_string_type: *mut c_void,
    text: &str,
) {
    let Ok(ns_text) = runtime::nsstring_from_str(classes, sels, text) else {
        return;
    };
    // SAFETY: Declares `NSStringPboardType` on `generalPasteboard` and writes `ns_text`.
    unsafe {
        let pb =
            runtime::msg_id_0(classes.ns_pasteboard, sels.general_pasteboard);
        if !pb.is_null() {
            let types = runtime::msg_id_id(
                classes.ns_array,
                sels.array_with_object,
                pboard_string_type,
            );
            if !types.is_null() {
                let _ = runtime::msg_declare_types(
                    pb,
                    sels.declare_types,
                    types,
                    ptr::null_mut(),
                );
                let _ = runtime::msg_set_pb_string(
                    pb,
                    sels.set_pb_string,
                    ns_text,
                    pboard_string_type,
                );
            }
        }
        runtime::msg_void_0(ns_text, sels.release);
    }
}

fn build_macos_raw_input(
    width: f32,
    height: f32,
    time: Option<f64>,
    modifiers: egui::Modifiers,
    events: Vec<egui::Event>,
) -> RawInput {
    let screen_rect =
        Rect::from_min_size(Pos2::ZERO, egui::vec2(width, height));
    let mut viewports = ViewportIdMap::default();
    viewports.insert(
        ViewportId::ROOT,
        ViewportInfo {
            native_pixels_per_point: Some(1.0),
            inner_rect: Some(screen_rect),
            ..ViewportInfo::default()
        },
    );

    RawInput {
        viewport_id: ViewportId::ROOT,
        viewports,
        screen_rect: Some(screen_rect),
        max_texture_side: Some(8192),
        time,
        predicted_dt: 1.0 / 60.0,
        modifiers,
        events,
        hovered_files: Vec::new(),
        dropped_files: Vec::new(),
        focused: true,
        system_theme: None,
        safe_area_insets: Some(SafeAreaInsets::default()),
    }
}

fn cocoa_point_to_egui_pos(loc: NSPoint, view_size: NSSize) -> Option<Pos2> {
    if !loc.x.is_finite()
        || !loc.y.is_finite()
        || loc.x < 0.0
        || loc.y < 0.0
        || loc.x >= view_size.width
        || loc.y >= view_size.height
    {
        return None;
    }
    let flipped_y = view_size.height - loc.y;
    #[cfg(target_pointer_width = "32")]
    {
        Some(Pos2::new(loc.x, flipped_y))
    }
    #[cfg(target_pointer_width = "64")]
    {
        Some(Pos2::new(
            f64_to_f32_approx(loc.x).ok()?,
            f64_to_f32_approx(flipped_y).ok()?,
        ))
    }
}

fn modifiers_from_cocoa_flags(flags: usize) -> egui::Modifiers {
    let shift = (flags & NS_SHIFT_KEY_MASK) != 0;
    let ctrl = (flags & NS_CONTROL_KEY_MASK) != 0;
    let alt = (flags & NS_ALTERNATE_KEY_MASK) != 0;
    let mac_cmd = (flags & NS_COMMAND_KEY_MASK) != 0;
    egui::Modifiers {
        alt,
        ctrl,
        shift,
        mac_cmd,
        command: mac_cmd || ctrl,
    }
}

fn sanitize_cocoa_text_input(raw: &str) -> String {
    raw.chars()
        .filter(|&c| !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(&c))
        .collect()
}

fn egui_key_from_mac_keycode(keycode: u16) -> Option<egui::Key> {
    match keycode {
        0 => Some(egui::Key::A),
        1 => Some(egui::Key::S),
        2 => Some(egui::Key::D),
        3 => Some(egui::Key::F),
        4 => Some(egui::Key::H),
        5 => Some(egui::Key::G),
        6 => Some(egui::Key::Z),
        7 => Some(egui::Key::X),
        8 => Some(egui::Key::C),
        9 => Some(egui::Key::V),
        11 => Some(egui::Key::B),
        12 => Some(egui::Key::Q),
        13 => Some(egui::Key::W),
        14 => Some(egui::Key::E),
        15 => Some(egui::Key::R),
        16 => Some(egui::Key::Y),
        17 => Some(egui::Key::T),
        18 => Some(egui::Key::Num1),
        19 => Some(egui::Key::Num2),
        20 => Some(egui::Key::Num3),
        21 => Some(egui::Key::Num4),
        22 => Some(egui::Key::Num6),
        23 => Some(egui::Key::Num5),
        24 => Some(egui::Key::Equals),
        25 => Some(egui::Key::Num9),
        26 => Some(egui::Key::Num7),
        27 => Some(egui::Key::Minus),
        28 => Some(egui::Key::Num8),
        29 => Some(egui::Key::Num0),
        30 => Some(egui::Key::CloseBracket),
        31 => Some(egui::Key::O),
        32 => Some(egui::Key::U),
        33 => Some(egui::Key::OpenBracket),
        34 => Some(egui::Key::I),
        35 => Some(egui::Key::P),
        36 | 76 => Some(egui::Key::Enter),
        37 => Some(egui::Key::L),
        38 => Some(egui::Key::J),
        39 => Some(egui::Key::Quote),
        40 => Some(egui::Key::K),
        41 => Some(egui::Key::Semicolon),
        42 => Some(egui::Key::Backslash),
        43 => Some(egui::Key::Comma),
        44 => Some(egui::Key::Slash),
        45 => Some(egui::Key::N),
        46 => Some(egui::Key::M),
        47 => Some(egui::Key::Period),
        48 => Some(egui::Key::Tab),
        49 => Some(egui::Key::Space),
        50 => Some(egui::Key::Backtick),
        51 => Some(egui::Key::Backspace),
        53 => Some(egui::Key::Escape),
        115 => Some(egui::Key::Home),
        116 => Some(egui::Key::PageUp),
        117 => Some(egui::Key::Delete),
        119 => Some(egui::Key::End),
        121 => Some(egui::Key::PageDown),
        123 => Some(egui::Key::ArrowLeft),
        124 => Some(egui::Key::ArrowRight),
        125 => Some(egui::Key::ArrowDown),
        126 => Some(egui::Key::ArrowUp),
        _ => None,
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

    #[crate::ctb_test]
    fn test_mac_keycode_and_modifier_mapping() {
        assert_eq!(egui_key_from_mac_keycode(0), Some(egui::Key::A));
        assert_eq!(egui_key_from_mac_keycode(8), Some(egui::Key::C));
        assert_eq!(egui_key_from_mac_keycode(9), Some(egui::Key::V));
        assert_eq!(egui_key_from_mac_keycode(48), Some(egui::Key::Tab));
        assert_eq!(egui_key_from_mac_keycode(51), Some(egui::Key::Backspace));

        let mods =
            modifiers_from_cocoa_flags(NS_COMMAND_KEY_MASK | NS_SHIFT_KEY_MASK);
        assert!(mods.mac_cmd);
        assert!(mods.command);
        assert!(mods.shift);
        assert!(!mods.ctrl);
        assert!(!mods.alt);
    }

    #[crate::ctb_test]
    fn test_cocoa_text_sanitization_and_coord_flip() {
        // NSEvent puts U+F700..U+F8FF Private Use Area function keys in `characters`
        assert_eq!(
            sanitize_cocoa_text_input("Typed\u{f700}\tPath482\r"),
            "TypedPath482"
        );

        let pt = NSPoint { x: 120.0, y: 400.0 };
        let sz = NSSize {
            width: 600.0,
            height: 500.0,
        };
        assert_eq!(
            cocoa_point_to_egui_pos(pt, sz),
            Some(Pos2::new(120.0, 100.0))
        );

        let titlebar_pt = NSPoint { x: 120.0, y: 505.0 };
        assert_eq!(cocoa_point_to_egui_pos(titlebar_pt, sz), None);
    }
}
