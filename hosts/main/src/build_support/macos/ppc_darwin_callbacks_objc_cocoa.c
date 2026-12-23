/* SPDX-License-Identifier: AGPL-3.0-or-later */
/*
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT ANY
 * WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
 * A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License along
 * with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

/* ========================================================================== *
 * 7. PowerOpen Objective-C Cocoa Helpers for `macos_backend.rs`              *
 * ========================================================================== */

void *__ctb_ppc_objc_getClass(const char *name);
void *__ctb_ppc_sel_registerName(const char *name);
uintptr_t __ctb_ppc_objc_msgSend_u32_0(void *obj, void *sel);
uintptr_t __ctb_ppc_objc_msgSend_u32_1(void *obj, void *sel, uintptr_t a0);
uintptr_t __ctb_ppc_objc_msgSend_u32_2(
    void *obj,
    void *sel,
    uintptr_t a0,
    uintptr_t a1
);
uintptr_t __ctb_ppc_objc_msgSend_u32_3(
    void *obj,
    void *sel,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2
);
uintptr_t __ctb_ppc_objc_msgSend_u32_4(
    void *obj,
    void *sel,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2,
    uintptr_t a3
);
void *__ctb_ppc_objc_msgSend_id_f64(void *obj, void *sel, double secs);
void *__ctb_ppc_objc_msgSend_id_size(
    void *obj,
    void *sel,
    uint32_t w_bits,
    uint32_t h_bits
);
void *__ctb_ppc_objc_msgSend_id_rect(
    void *obj,
    void *sel,
    uint32_t x_bits,
    uint32_t y_bits,
    uint32_t w_bits,
    uint32_t h_bits
);
void *__ctb_ppc_objc_msgSend_init_win(
    void *obj,
    void *sel,
    uint32_t x_bits,
    uint32_t y_bits,
    uint32_t w_bits,
    uint32_t h_bits,
    uint32_t style_mask,
    uint32_t backing,
    uint32_t defer
);
void *__ctb_ppc_objc_msgSend_init_bitmap(
    void *obj,
    void *sel,
    void *planes,
    int32_t width,
    int32_t height,
    int32_t bps,
    int32_t spp,
    uint32_t has_alpha,
    uint32_t is_planar,
    void *color_space_name,
    int32_t bytes_per_row,
    int32_t bits_per_pixel
);
void __ctb_ppc_objc_msgSend_stret_point(void *out_pt, void *obj, void *sel);
void __ctb_ppc_objc_msgSend_stret_rect(void *out_rect, void *obj, void *sel);
void __ctb_ppc_macos_gui_activate_process(int initial);
uintptr_t __ctb_ppc_macos_main_display_height(void);

void *__ctb_ppc_objc_getClass(const char *name) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_getClass");
    if (fn == 0 || name == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL1(void *, fn, name);
}

void *__ctb_ppc_sel_registerName(const char *name) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "sel_registerName");
    if (fn == 0 || name == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL1(void *, fn, name);
}

uintptr_t __ctb_ppc_objc_msgSend_u32_0(void *obj, void *sel) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0 || obj == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL2(uintptr_t, fn, obj, sel);
}

uintptr_t __ctb_ppc_objc_msgSend_u32_1(void *obj, void *sel, uintptr_t a0) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0 || obj == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL3(uintptr_t, fn, obj, sel, a0);
}

uintptr_t __ctb_ppc_objc_msgSend_u32_2(
    void *obj,
    void *sel,
    uintptr_t a0,
    uintptr_t a1
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0 || obj == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL4(uintptr_t, fn, obj, sel, a0, a1);
}

uintptr_t __ctb_ppc_objc_msgSend_u32_3(
    void *obj,
    void *sel,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0 || obj == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL5(uintptr_t, fn, obj, sel, a0, a1, a2);
}

uintptr_t __ctb_ppc_objc_msgSend_u32_4(
    void *obj,
    void *sel,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2,
    uintptr_t a3
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0 || obj == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL6(uintptr_t, fn, obj, sel, a0, a1, a2, a3);
}

void *__ctb_ppc_objc_msgSend_id_f64(void *obj, void *sel, double secs) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0) {
        return 0;
    }
    /* PowerOpen: `r3 = obj, r4 = sel, f1 = secs` (`r5, r6` shadowed). */
    register uintptr_t r3 __asm__("r3") = (uintptr_t)obj;
    register uintptr_t r4 __asm__("r4") = (uintptr_t)sel;
    register double f1 __asm__("f1") = secs;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+d"(f1), "+r"(r12)
        :
        : "r5", "r6", "r7", "r8", "r9", "r10",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return (void *)r3;
}

void *__ctb_ppc_objc_msgSend_id_size(
    void *obj,
    void *sel,
    uint32_t w_bits,
    uint32_t h_bits
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL4(void *, fn, obj, sel, w_bits, h_bits);
}

void *__ctb_ppc_objc_msgSend_id_rect(
    void *obj,
    void *sel,
    uint32_t x_bits,
    uint32_t y_bits,
    uint32_t w_bits,
    uint32_t h_bits
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0) {
        return 0;
    }
    return CTB_DARWIN_CALL6(void *, fn, obj, sel, x_bits, y_bits, w_bits, h_bits);
}

void *__ctb_ppc_objc_msgSend_init_win(
    void *obj,
    void *sel,
    uint32_t x_bits,
    uint32_t y_bits,
    uint32_t w_bits,
    uint32_t h_bits,
    uint32_t style_mask,
    uint32_t backing,
    uint32_t defer
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0) {
        return 0;
    }
    /*
     * PowerOpen: 9 parameter words -> `r3..r10` = words 0..7 (`obj`, `sel`,
     * `x`, `y`, `w`, `h`, `style_mask`, `backing`), word 8 (`defer`) at `56(r1)`.
     */
    register uintptr_t r3 __asm__("r3") = (uintptr_t)obj;
    register uintptr_t r4 __asm__("r4") = (uintptr_t)sel;
    register uintptr_t r5 __asm__("r5") = x_bits;
    register uintptr_t r6 __asm__("r6") = y_bits;
    register uintptr_t r7 __asm__("r7") = w_bits;
    register uintptr_t r8 __asm__("r8") = h_bits;
    register uintptr_t r9 __asm__("r9") = style_mask;
    register uintptr_t r10 __asm__("r10") = backing;
    register uintptr_t r11 __asm__("r11") = defer;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -80(1)\n\t"
        "stw 11, 56(1)\n\t"
        "stw 2, 76(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 76(1)\n\t"
        "addi 1, 1, 80"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+r"(r8),
          "+r"(r9), "+r"(r10), "+r"(r11), "+r"(r12)
        :
        : "r0",
          "f0", "f1", "f2", "f3", "f4", "f5", "f6", "f7",
          "f8", "f9", "f10", "f11", "f12", "f13",
          "lr", "ctr", "cr0", "cr1", "cr5", "cr6", "cr7", "memory"
    );
    return (void *)r3;
}

void *__ctb_ppc_objc_msgSend_init_bitmap(
    void *obj,
    void *sel,
    void *planes,
    int32_t width,
    int32_t height,
    int32_t bps,
    int32_t spp,
    uint32_t has_alpha,
    uint32_t is_planar,
    void *color_space_name,
    int32_t bytes_per_row,
    int32_t bits_per_pixel
) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend");
    if (fn == 0) {
        return 0;
    }
    /*
     * PowerOpen: 12 parameter words -> `r3..r10` = words 0..7, and words 8..11
     * (`is_planar`, `color_space_name`, `bytes_per_row`, `bits_per_pixel`) at
     * `56(r1)`, `60(r1)`, `64(r1)`, `68(r1)`.
     */
    uint32_t stack_args[4];
    stack_args[0] = is_planar;
    stack_args[1] = (uint32_t)(uintptr_t)color_space_name;
    stack_args[2] = (uint32_t)bytes_per_row;
    stack_args[3] = (uint32_t)bits_per_pixel;

    register uintptr_t r3 __asm__("r3") = (uintptr_t)obj;
    register uintptr_t r4 __asm__("r4") = (uintptr_t)sel;
    register uintptr_t r5 __asm__("r5") = (uintptr_t)planes;
    register uintptr_t r6 __asm__("r6") = (uintptr_t)width;
    register uintptr_t r7 __asm__("r7") = (uintptr_t)height;
    register uintptr_t r8 __asm__("r8") = (uintptr_t)bps;
    register uintptr_t r9 __asm__("r9") = (uintptr_t)spp;
    register uintptr_t r10 __asm__("r10") = has_alpha;
    register const uint32_t *r11 __asm__("r11") = stack_args;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -80(1)\n\t"
        "lwz 0, 0(11)\n\t"
        "stw 0, 56(1)\n\t"
        "lwz 0, 4(11)\n\t"
        "stw 0, 60(1)\n\t"
        "lwz 0, 8(11)\n\t"
        "stw 0, 64(1)\n\t"
        "lwz 0, 12(11)\n\t"
        "stw 0, 68(1)\n\t"
        "stw 2, 76(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 76(1)\n\t"
        "addi 1, 1, 80"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+r"(r8),
          "+r"(r9), "+r"(r10), "+r"(r11), "+r"(r12)
        :
        : "r0",
          "f0", "f1", "f2", "f3", "f4", "f5", "f6", "f7",
          "f8", "f9", "f10", "f11", "f12", "f13",
          "lr", "ctr", "cr0", "cr1", "cr5", "cr6", "cr7", "memory"
    );
    return (void *)r3;
}

void __ctb_ppc_objc_msgSend_stret_point(void *out_pt, void *obj, void *sel) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend_stret");
    if (fn == 0 || obj == 0) {
        memset(out_pt, 0, 8);
        return;
    }
    /* PowerOpen `stret`: `r3 = out_pt, r4 = obj, r5 = sel`. */
    CTB_DARWIN_CALL3_VOID(fn, out_pt, obj, sel);
}

void __ctb_ppc_objc_msgSend_stret_rect(void *out_rect, void *obj, void *sel) {
    static void *volatile s_fn = 0;
    void *fn = ctb_ppc_libobjc_sym(&s_fn, "objc_msgSend_stret");
    if (fn == 0 || obj == 0) {
        memset(out_rect, 0, 16);
        return;
    }
    /* PowerOpen `stret`: `r3 = out_rect, r4 = obj, r5 = sel`. */
    CTB_DARWIN_CALL3_VOID(fn, out_rect, obj, sel);
}

static void *ctb_ppc_opt_fw_sym(
    void *volatile *cache,
    const char *fw_path,
    const char *sym_name
) {
    void *fn = __atomic_load_n(cache, __ATOMIC_RELAXED);
    if (fn == 0) {
        void *h = dlopen(fw_path, CTB_RTLD_LAZY | CTB_RTLD_LOCAL);
        if (h != 0) {
            fn = dlsym(h, sym_name);
        }
        if (fn == 0) {
            fn = dlsym((void *)(intptr_t)-2, sym_name);
        }
        if (fn == 0) {
            fn = CTB_PPC_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_PPC_SENTINEL) ? 0 : fn;
}

void __ctb_ppc_macos_gui_activate_process(int initial) {
    /* Initialize the Objective-C runtime BEFORE loading Foundation/AppKit so
     * `libobjc`'s dyld image-addition hooks register all Cocoa classes. */
    (void)ctb_ppc_ensure_objc_initialized();
    if (initial != 0) {
        void *fn_fw = dlopen(
            "/System/Library/Frameworks/Foundation.framework/Foundation",
            CTB_RTLD_LAZY | CTB_RTLD_GLOBAL
        );
        void *ak = dlopen(
            "/System/Library/Frameworks/AppKit.framework/AppKit",
            CTB_RTLD_LAZY | CTB_RTLD_GLOBAL
        );
        if (fn_fw != 0) {
            (void)dlsym(fn_fw, "NSDefaultRunLoopMode");
        }
        if (ak != 0) {
            (void)dlsym(ak, "NSApp");
        }
        static void *volatile s_nsappload = 0;
        void *fn_load = ctb_ppc_opt_fw_sym(
            &s_nsappload,
            "/System/Library/Frameworks/AppKit.framework/AppKit",
            "NSApplicationLoad"
        );
        if (fn_load != 0) {
            (void)CTB_DARWIN_CALL0(uint32_t, fn_load);
        }
    }

    struct {
        uint32_t high;
        uint32_t low;
    } psn = { 0u, 2u };

    static void *volatile s_get_cur = 0;
    static void *volatile s_transform = 0;
    static void *volatile s_set_front = 0;
    const char *as_fw =
        "/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices";
    const char *cb_fw =
        "/System/Library/Frameworks/Carbon.framework/Carbon";

    void *fn_get = ctb_ppc_opt_fw_sym(&s_get_cur, as_fw, "GetCurrentProcess");
    if (fn_get == 0) {
        static void *volatile s_get_cur_cb = 0;
        fn_get = ctb_ppc_opt_fw_sym(&s_get_cur_cb, cb_fw, "GetCurrentProcess");
    }
    if (fn_get != 0) {
        (void)CTB_DARWIN_CALL1(int, fn_get, &psn);
    }

    if (initial != 0) {
        void *fn_tr = ctb_ppc_opt_fw_sym(
            &s_transform, as_fw, "TransformProcessType"
        );
        if (fn_tr == 0) {
            static void *volatile s_tr_cb = 0;
            fn_tr = ctb_ppc_opt_fw_sym(&s_tr_cb, cb_fw, "TransformProcessType");
        }
        if (fn_tr != 0) {
            (void)CTB_DARWIN_CALL2(int, fn_tr, &psn, 1u);
        }
    }

    void *fn_sf = ctb_ppc_opt_fw_sym(&s_set_front, as_fw, "SetFrontProcess");
    if (fn_sf == 0) {
        static void *volatile s_sf_cb = 0;
        fn_sf = ctb_ppc_opt_fw_sym(&s_sf_cb, cb_fw, "SetFrontProcess");
    }
    if (fn_sf != 0) {
        (void)CTB_DARWIN_CALL1(int, fn_sf, &psn);
    }
}

uintptr_t __ctb_ppc_macos_main_display_height(void) {
    static void *volatile s_main_id = 0;
    static void *volatile s_pix_high = 0;
    const char *as_fw =
        "/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices";
    void *fn_id = ctb_ppc_opt_fw_sym(&s_main_id, as_fw, "CGMainDisplayID");
    void *fn_h  = ctb_ppc_opt_fw_sym(&s_pix_high, as_fw, "CGDisplayPixelsHigh");
    if (fn_id == 0 || fn_h == 0) {
        return 0u;
    }
    uint32_t disp = CTB_DARWIN_CALL0(uint32_t, fn_id);
    return CTB_DARWIN_CALL1(uintptr_t, fn_h, disp);
}
