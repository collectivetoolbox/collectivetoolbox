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

/*
 * Shared symbol-naming and SVR4-to-PowerOpen indirect-call helpers for 32-bit
 * Darwin (`i386` Mach-O and `powerpc` ELF -> Mach-O).
 *
 * On `powerpc`, compiler-generated C/Rust code uses the 32-bit SVR4 ELF ABI
 * (`LR` at `4(sp)`, 8-byte frame header, odd/even `uint64_t` pairs, and
 * independent GPR/FPR cursors), whereas function pointers returned by Darwin's
 * `dlsym` or stored in `libSystem` globals (`mach_init_routine`,
 * `_cthread_init_routine`, `dyld`'s `func_lookup`) expect Apple's 32-bit
 * PowerOpen Mach-O ABI (`LR` at `8(sp)`, 24-byte linkage + 32-byte parameter
 * save area, unpadded `uint64_t` GPR pairs, and GPR-shadowed floats).
 *
 * On `i386`, both sides share the IA-32 Darwin ABI, so these helpers compile
 * down to ordinary direct C function-pointer calls.
 */

#ifndef CTB_PPC_DARWIN_ABI_H
#define CTB_PPC_DARWIN_ABI_H

#include <stdint.h>

#ifdef __ELF__
#define CTB_ASM_SYM(name) __asm__(name)
#else
#define CTB_ASM_SYM(name) __asm__("_" name)
#endif

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)

#define CTB_PPC_DARWIN_CLOBBERS_BASE \
    "r0", "r11", \
    "f0", "f2", "f3", "f4", "f5", "f6", "f7", \
    "f8", "f9", "f10", "f11", "f12", "f13", \
    "lr", "ctr", "cr0", "cr1", "cr5", "cr6", "cr7", "memory"

static inline uintptr_t ctb_darwin_call0(const void *fn) {
    register uintptr_t r3 __asm__("r3");
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "=r"(r3), "+r"(r12)
        :
        : "r4", "r5", "r6", "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call1(const void *fn, uintptr_t a0) {
    register uintptr_t r3 __asm__("r3") = a0;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r12)
        :
        : "r4", "r5", "r6", "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call2(
    const void *fn,
    uintptr_t a0,
    uintptr_t a1
) {
    register uintptr_t r3 __asm__("r3") = a0;
    register uintptr_t r4 __asm__("r4") = a1;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r12)
        :
        : "r5", "r6", "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call3(
    const void *fn,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2
) {
    register uintptr_t r3 __asm__("r3") = a0;
    register uintptr_t r4 __asm__("r4") = a1;
    register uintptr_t r5 __asm__("r5") = a2;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r12)
        :
        : "r6", "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call4(
    const void *fn,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2,
    uintptr_t a3
) {
    register uintptr_t r3 __asm__("r3") = a0;
    register uintptr_t r4 __asm__("r4") = a1;
    register uintptr_t r5 __asm__("r5") = a2;
    register uintptr_t r6 __asm__("r6") = a3;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r12)
        :
        : "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call5(
    const void *fn,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2,
    uintptr_t a3,
    uintptr_t a4
) {
    register uintptr_t r3 __asm__("r3") = a0;
    register uintptr_t r4 __asm__("r4") = a1;
    register uintptr_t r5 __asm__("r5") = a2;
    register uintptr_t r6 __asm__("r6") = a3;
    register uintptr_t r7 __asm__("r7") = a4;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+r"(r12)
        :
        : "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call6(
    const void *fn,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2,
    uintptr_t a3,
    uintptr_t a4,
    uintptr_t a5
) {
    register uintptr_t r3 __asm__("r3") = a0;
    register uintptr_t r4 __asm__("r4") = a1;
    register uintptr_t r5 __asm__("r5") = a2;
    register uintptr_t r6 __asm__("r6") = a3;
    register uintptr_t r7 __asm__("r7") = a4;
    register uintptr_t r8 __asm__("r8") = a5;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+r"(r8), "+r"(r12)
        :
        : "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uintptr_t ctb_darwin_call7(
    const void *fn,
    uintptr_t a0,
    uintptr_t a1,
    uintptr_t a2,
    uintptr_t a3,
    uintptr_t a4,
    uintptr_t a5,
    uintptr_t a6
) {
    register uintptr_t r3 __asm__("r3") = a0;
    register uintptr_t r4 __asm__("r4") = a1;
    register uintptr_t r5 __asm__("r5") = a2;
    register uintptr_t r6 __asm__("r6") = a3;
    register uintptr_t r7 __asm__("r7") = a4;
    register uintptr_t r8 __asm__("r8") = a5;
    register uintptr_t r9 __asm__("r9") = a6;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+r"(r8),
          "+r"(r9), "+r"(r12)
        :
        : "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return r3;
}

static inline uint64_t ctb_darwin_call1_ret_u64(const void *fn, uintptr_t a0) {
    register uint32_t r3 __asm__("r3") = (uint32_t)a0;
    register uint32_t r4 __asm__("r4");
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "=r"(r4), "+r"(r12)
        :
        : "r5", "r6", "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return ((uint64_t)r3 << 32) | (uint64_t)r4;
}

static inline uint64_t ctb_darwin_call_u64_i64_ret_u64(
    const void *fn,
    uint64_t a0,
    int64_t a1
) {
    register uint32_t r3 __asm__("r3") = (uint32_t)(a0 >> 32);
    register uint32_t r4 __asm__("r4") = (uint32_t)a0;
    register uint32_t r5 __asm__("r5") = (uint32_t)((uint64_t)a1 >> 32);
    register uint32_t r6 __asm__("r6") = (uint32_t)((uint64_t)a1);
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r12)
        :
        : "r7", "r8", "r9", "r10", "f1",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return ((uint64_t)r3 << 32) | (uint64_t)r4;
}

static inline double ctb_darwin_call_f64_1(const void *fn, double x) {
    register double f1 __asm__("f1") = x;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+d"(f1), "+r"(r12)
        :
        : "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return f1;
}

static inline double ctb_darwin_call_f64_2(const void *fn, double x, double y) {
    register double f1 __asm__("f1") = x;
    register double f2 __asm__("f2") = y;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+d"(f1), "+d"(f2), "+r"(r12)
        :
        : "r0", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11",
          "f0", "f3", "f4", "f5", "f6", "f7",
          "f8", "f9", "f10", "f11", "f12", "f13",
          "lr", "ctr", "cr0", "cr1", "cr5", "cr6", "cr7", "memory"
    );
    return f1;
}

static inline float ctb_darwin_call_f32_1(const void *fn, float x) {
    register float f1 __asm__("f1") = x;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+f"(f1), "+r"(r12)
        :
        : "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return f1;
}

static inline float ctb_darwin_call_f32_2(const void *fn, float x, float y) {
    register float f1 __asm__("f1") = x;
    register float f2 __asm__("f2") = y;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+f"(f1), "+f"(f2), "+r"(r12)
        :
        : "r0", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11",
          "f0", "f3", "f4", "f5", "f6", "f7",
          "f8", "f9", "f10", "f11", "f12", "f13",
          "lr", "ctr", "cr0", "cr1", "cr5", "cr6", "cr7", "memory"
    );
    return f1;
}

static inline long ctb_darwin_call_ptr_u64(
    const void *fn,
    void *p,
    uint64_t u
) {
    return (long)ctb_darwin_call3(
        fn,
        (uintptr_t)p,
        (uintptr_t)(u >> 32),
        (uintptr_t)u
    );
}

static inline intptr_t ctb_darwin_call_iov_off(
    const void *fn,
    int fd,
    const void *iov,
    int iovcnt,
    int64_t offset
) {
    uint64_t uoff = (uint64_t)offset;
    return (intptr_t)ctb_darwin_call5(
        fn,
        (uintptr_t)fd,
        (uintptr_t)iov,
        (uintptr_t)iovcnt,
        (uintptr_t)(uoff >> 32),
        (uintptr_t)uoff
    );
}

static inline int ctb_darwin_call_pidinfo(
    const void *fn,
    int pid,
    int flavor,
    uint64_t arg,
    void *buf,
    int bufsize
) {
    return (int)ctb_darwin_call6(
        fn,
        (uintptr_t)pid,
        (uintptr_t)flavor,
        (uintptr_t)(arg >> 32),
        (uintptr_t)arg,
        (uintptr_t)buf,
        (uintptr_t)bufsize
    );
}

static inline int ctb_darwin_call_sendfile(
    const void *fn,
    int fd,
    int s,
    int64_t offset,
    int64_t *len,
    void *hdtr,
    int flags
) {
    uint64_t uoff = (uint64_t)offset;
    return (int)ctb_darwin_call7(
        fn,
        (uintptr_t)fd,
        (uintptr_t)s,
        (uintptr_t)(uoff >> 32),
        (uintptr_t)uoff,
        (uintptr_t)len,
        (uintptr_t)hdtr,
        (uintptr_t)flags
    );
}

#define CTB_DARWIN_CALL0(ret_t, fn) \
    ((ret_t)ctb_darwin_call0((const void *)(uintptr_t)(fn)))
#define CTB_DARWIN_CALL0_VOID(fn) \
    ((void)ctb_darwin_call0((const void *)(uintptr_t)(fn)))
#define CTB_DARWIN_CALL1(ret_t, fn, a0) \
    ((ret_t)ctb_darwin_call1((const void *)(uintptr_t)(fn), (uintptr_t)(a0)))
#define CTB_DARWIN_CALL1_VOID(fn, a0) \
    ((void)ctb_darwin_call1((const void *)(uintptr_t)(fn), (uintptr_t)(a0)))
#define CTB_DARWIN_CALL2(ret_t, fn, a0, a1) \
    ((ret_t)ctb_darwin_call2( \
        (const void *)(uintptr_t)(fn), (uintptr_t)(a0), (uintptr_t)(a1)))
#define CTB_DARWIN_CALL2_VOID(fn, a0, a1) \
    ((void)ctb_darwin_call2( \
        (const void *)(uintptr_t)(fn), (uintptr_t)(a0), (uintptr_t)(a1)))
#define CTB_DARWIN_CALL3(ret_t, fn, a0, a1, a2) \
    ((ret_t)ctb_darwin_call3( \
        (const void *)(uintptr_t)(fn), \
        (uintptr_t)(a0), (uintptr_t)(a1), (uintptr_t)(a2)))
#define CTB_DARWIN_CALL3_VOID(fn, a0, a1, a2) \
    ((void)ctb_darwin_call3( \
        (const void *)(uintptr_t)(fn), \
        (uintptr_t)(a0), (uintptr_t)(a1), (uintptr_t)(a2)))
#define CTB_DARWIN_CALL4(ret_t, fn, a0, a1, a2, a3) \
    ((ret_t)ctb_darwin_call4( \
        (const void *)(uintptr_t)(fn), \
        (uintptr_t)(a0), (uintptr_t)(a1), (uintptr_t)(a2), (uintptr_t)(a3)))
#define CTB_DARWIN_CALL5(ret_t, fn, a0, a1, a2, a3, a4) \
    ((ret_t)ctb_darwin_call5( \
        (const void *)(uintptr_t)(fn), \
        (uintptr_t)(a0), (uintptr_t)(a1), (uintptr_t)(a2), \
        (uintptr_t)(a3), (uintptr_t)(a4)))
#define CTB_DARWIN_CALL6(ret_t, fn, a0, a1, a2, a3, a4, a5) \
    ((ret_t)ctb_darwin_call6( \
        (const void *)(uintptr_t)(fn), \
        (uintptr_t)(a0), (uintptr_t)(a1), (uintptr_t)(a2), \
        (uintptr_t)(a3), (uintptr_t)(a4), (uintptr_t)(a5)))
#define CTB_DARWIN_CALL7(ret_t, fn, a0, a1, a2, a3, a4, a5, a6) \
    ((ret_t)ctb_darwin_call7( \
        (const void *)(uintptr_t)(fn), \
        (uintptr_t)(a0), (uintptr_t)(a1), (uintptr_t)(a2), \
        (uintptr_t)(a3), (uintptr_t)(a4), (uintptr_t)(a5), (uintptr_t)(a6)))

#else /* !__powerpc__ */

#define CTB_DARWIN_CALL0(ret_t, fn) ((fn)())
#define CTB_DARWIN_CALL0_VOID(fn) ((fn)())
#define CTB_DARWIN_CALL1(ret_t, fn, a0) ((fn)(a0))
#define CTB_DARWIN_CALL1_VOID(fn, a0) ((fn)(a0))
#define CTB_DARWIN_CALL2(ret_t, fn, a0, a1) ((fn)((a0), (a1)))
#define CTB_DARWIN_CALL2_VOID(fn, a0, a1) ((fn)((a0), (a1)))
#define CTB_DARWIN_CALL3(ret_t, fn, a0, a1, a2) ((fn)((a0), (a1), (a2)))
#define CTB_DARWIN_CALL3_VOID(fn, a0, a1, a2) ((fn)((a0), (a1), (a2)))
#define CTB_DARWIN_CALL4(ret_t, fn, a0, a1, a2, a3) \
    ((fn)((a0), (a1), (a2), (a3)))
#define CTB_DARWIN_CALL5(ret_t, fn, a0, a1, a2, a3, a4) \
    ((fn)((a0), (a1), (a2), (a3), (a4)))
#define CTB_DARWIN_CALL6(ret_t, fn, a0, a1, a2, a3, a4, a5) \
    ((fn)((a0), (a1), (a2), (a3), (a4), (a5)))
#define CTB_DARWIN_CALL7(ret_t, fn, a0, a1, a2, a3, a4, a5, a6) \
    ((fn)((a0), (a1), (a2), (a3), (a4), (a5), (a6)))

static inline uint64_t ctb_darwin_call1_ret_u64(const void *fn, uintptr_t a0) {
    typedef uint64_t (*fn_t)(uintptr_t);
    return ((fn_t)fn)(a0);
}

static inline uint64_t ctb_darwin_call_u64_i64_ret_u64(
    const void *fn,
    uint64_t a0,
    int64_t a1
) {
    typedef uint64_t (*fn_t)(uint64_t, int64_t);
    return ((fn_t)fn)(a0, a1);
}

static inline double ctb_darwin_call_f64_1(const void *fn, double x) {
    typedef double (*fn_t)(double);
    return ((fn_t)fn)(x);
}

static inline double ctb_darwin_call_f64_2(const void *fn, double x, double y) {
    typedef double (*fn_t)(double, double);
    return ((fn_t)fn)(x, y);
}

static inline float ctb_darwin_call_f32_1(const void *fn, float x) {
    typedef float (*fn_t)(float);
    return ((fn_t)fn)(x);
}

static inline float ctb_darwin_call_f32_2(const void *fn, float x, float y) {
    typedef float (*fn_t)(float, float);
    return ((fn_t)fn)(x, y);
}

static inline long ctb_darwin_call_ptr_u64(
    const void *fn,
    void *p,
    uint64_t u
) {
    typedef long (*fn_t)(void *, uint64_t);
    return ((fn_t)fn)(p, u);
}

static inline intptr_t ctb_darwin_call_iov_off(
    const void *fn,
    int fd,
    const void *iov,
    int iovcnt,
    int64_t offset
) {
    typedef intptr_t (*fn_t)(int, const void *, int, int64_t);
    return ((fn_t)fn)(fd, iov, iovcnt, offset);
}

static inline int ctb_darwin_call_pidinfo(
    const void *fn,
    int pid,
    int flavor,
    uint64_t arg,
    void *buf,
    int bufsize
) {
    typedef int (*fn_t)(int, int, uint64_t, void *, int);
    return ((fn_t)fn)(pid, flavor, arg, buf, bufsize);
}

static inline int ctb_darwin_call_sendfile(
    const void *fn,
    int fd,
    int s,
    int64_t offset,
    int64_t *len,
    void *hdtr,
    int flags
) {
    typedef int (*fn_t)(int, int, int64_t, int64_t *, void *, int);
    return ((fn_t)fn)(fd, s, offset, len, hdtr, flags);
}

#endif /* __powerpc__ */

#endif /* CTB_PPC_DARWIN_ABI_H */
