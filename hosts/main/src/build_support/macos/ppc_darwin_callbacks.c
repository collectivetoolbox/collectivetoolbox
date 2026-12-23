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
 * 32-bit PowerPC SVR4-to-Darwin ABI shims for:
 *   1. `sigsetjmp` / `siglongjmp` signal-mask helpers (`crt1_ppc.S`)
 *   2. 64-bit `__atomic_*_8` striped-spinlock runtime builtins (`AtomicU64`)
 *   3. Pure-SVR4 `qsort` and `bsearch` (keep SVR4 comparators in-ABI)
 *   4. Variadic `vsnprintf` / `snprintf` / `vfprintf` / `fprintf` / `printf` /
 *      `vsyslog` / `syslog` / `sscanf` / `open` / `fcntl` / `ioctl` /
 *      `shm_open` / `sem_open`
 *   5. Reverse-callback bridges (`pthread_create`, `pthread_key_create`,
 *      `pthread_once`, `pthread_atfork`, `__cxa_atexit`, `atexit`, `signal`,
 *      `sigaction`)
 *   6. Cocoa `objc_msgSend` / `objc_msgSend_stret` PowerOpen helpers for
 *      `src/installer/gui/macos_backend.rs`
 */

#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <semaphore.h>
#include <signal.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "ppc_darwin_abi.h"

#define CTB_RTLD_LAZY   0x1
#define CTB_RTLD_LOCAL  0x4
#define CTB_RTLD_GLOBAL 0x8
extern void *dlopen(const char *path, int mode);
extern void *dlsym(void *handle, const char *symbol);
extern int sched_yield(void);

#define CTB_PPC_SENTINEL ((void *)(uintptr_t)1)

static void *ctb_ppc_sym(void *volatile *cache, const char *name);

static void *volatile s_ppc_objc_handle = 0;
static int volatile s_ppc_objc_init_state = 0;

/*
 * Ensures the Objective-C runtime (`libobjc.A.dylib` on Mac OS X 10.0+, or
 * `System.framework` on Mac OS X Server 1.0 / Rhapsody 5.3) is loaded and
 * `_objcInit()` has run before any Objective-C class/selector lookup or Cocoa
 * framework load. On pre-10.3 releases (Rhapsody 5.3 and Mac OS X 10.0–10.2),
 * Apple's `crt1.o` invoked `_objcInit()` explicitly rather than relying on a
 * dyld library initializer, so dynamically loading Cocoa frameworks without
 * running `_objcInit()` leaves `libobjc`'s class hash table uninitialized.
 */
static void *ctb_ppc_ensure_objc_initialized(void) {
    int state = __atomic_load_n(&s_ppc_objc_init_state, __ATOMIC_ACQUIRE);
    if (state != 2) {
        int expected = 0;
        if (__atomic_compare_exchange_n(
                &s_ppc_objc_init_state,
                &expected,
                1,
                false,
                __ATOMIC_ACQ_REL,
                __ATOMIC_ACQUIRE)) {
            void *h = dlopen(
                "/usr/lib/libobjc.A.dylib",
                CTB_RTLD_LAZY | CTB_RTLD_GLOBAL
            );
            if (h == 0) {
                h = CTB_PPC_SENTINEL;
            }
            __atomic_store_n(&s_ppc_objc_handle, h, __ATOMIC_RELEASE);

            void *fn_init = 0;
            if (h != CTB_PPC_SENTINEL) {
                fn_init = dlsym(h, "_objcInit");
            }
            if (fn_init == 0) {
                static void *volatile s_sys_objc_init = 0;
                fn_init = ctb_ppc_sym(&s_sys_objc_init, "_objcInit");
            }
            if (fn_init != 0) {
                CTB_DARWIN_CALL0_VOID(fn_init);
            }
            __atomic_store_n(&s_ppc_objc_init_state, 2, __ATOMIC_RELEASE);
        } else {
            while (__atomic_load_n(&s_ppc_objc_init_state, __ATOMIC_ACQUIRE) != 2) {
                (void)sched_yield();
            }
        }
    }
    return __atomic_load_n(&s_ppc_objc_handle, __ATOMIC_RELAXED);
}

static void *ctb_ppc_libsystem(void) {
    static void *volatile s_handle = 0;
    void *h = __atomic_load_n(&s_handle, __ATOMIC_RELAXED);
    if (h == 0) {
        h = dlopen("/usr/lib/libSystem.B.dylib", CTB_RTLD_LAZY | CTB_RTLD_LOCAL);
        if (h == 0) {
            h = dlopen(
                "/System/Library/Frameworks/System.framework/Versions/B/System",
                CTB_RTLD_LAZY | CTB_RTLD_LOCAL
            );
        }
        if (h == 0) {
            h = CTB_PPC_SENTINEL;
        }
        __atomic_store_n(&s_handle, h, __ATOMIC_RELEASE);
    }
    return (h == CTB_PPC_SENTINEL) ? 0 : h;
}

static void *ctb_ppc_sym(void *volatile *cache, const char *name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_RELAXED);
    if (fn == 0) {
        void *h = ctb_ppc_libsystem();
        fn = (h != 0) ? dlsym(h, name) : 0;
        if (fn == 0) {
            /* Darwin 7 (10.3 Panther) `dlopen` on already-loaded libSystem
             * may not expose all symbols via the handle; fall back to
             * `RTLD_DEFAULT` (`(void *)-2`). Since `ppc_link.rs` does not
             * export shim symbols in `extdef_syms`, `RTLD_DEFAULT` resolves
             * directly to `libSystem.B.dylib`. */
            fn = dlsym((void *)(intptr_t)-2, name);
        }
        if (fn == 0) {
            fn = CTB_PPC_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_PPC_SENTINEL) ? 0 : fn;
}

static void *ctb_ppc_libobjc_sym(void *volatile *cache, const char *name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_RELAXED);
    if (fn == 0) {
        void *h = ctb_ppc_ensure_objc_initialized();
        if (h != 0 && h != CTB_PPC_SENTINEL) {
            fn = dlsym(h, name);
        }
        if (fn == 0) {
            /* On Rhapsody 5.3 (Mac OS X Server 1.0), Objective-C runtime
             * functions live directly inside `System.framework`. */
            fn = ctb_ppc_sym(cache, name);
            if (fn != 0) {
                return fn;
            }
        }
        if (fn == 0) {
            fn = CTB_PPC_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_PPC_SENTINEL) ? 0 : fn;
}

/* ========================================================================== *
 * 1. `sigsetjmp` / `siglongjmp` Signal Mask Helpers                          *
 * ========================================================================== */

void __ctb_ppc_save_sigmask(uint32_t *out_mask);
void __ctb_ppc_restore_sigmask(const uint32_t *in_mask);

void __ctb_ppc_save_sigmask(uint32_t *out_mask) {
    sigset_t cur = 0;
    (void)sigprocmask(SIG_BLOCK, 0, &cur);
    *out_mask = (uint32_t)cur;
}

void __ctb_ppc_restore_sigmask(const uint32_t *in_mask) {
    sigset_t m = (sigset_t)(*in_mask);
    (void)sigprocmask(SIG_SETMASK, &m, 0);
}

/* ========================================================================== *
 * 2. Striped-Spinlock 64-Bit `__atomic_*_8` Builtins                         *
 * ========================================================================== */

static volatile uint8_t s_atomic64_locks[64];

static inline volatile uint8_t *ctb_atomic64_slot(const volatile void *ptr) {
    uintptr_t idx = (((uintptr_t)ptr) >> 3) & 63u;
    return &s_atomic64_locks[idx];
}

static inline void ctb_atomic64_lock(volatile uint8_t *lk) {
    while (__atomic_test_and_set(lk, __ATOMIC_ACQUIRE)) {
        /* spin */
    }
}

static inline void ctb_atomic64_unlock(volatile uint8_t *lk) {
    __atomic_clear(lk, __ATOMIC_RELEASE);
}

uint64_t __atomic_load_8(const volatile void *ptr, int memorder);
void __atomic_store_8(volatile void *ptr, uint64_t val, int memorder);
uint64_t __atomic_exchange_8(volatile void *ptr, uint64_t val, int memorder);
bool __atomic_compare_exchange_8(
    volatile void *ptr,
    void *expected,
    uint64_t desired,
    bool weak,
    int success_memorder,
    int failure_memorder
);
uint64_t __atomic_fetch_add_8(volatile void *ptr, uint64_t val, int memorder);
uint64_t __atomic_fetch_sub_8(volatile void *ptr, uint64_t val, int memorder);
uint64_t __atomic_fetch_and_8(volatile void *ptr, uint64_t val, int memorder);
uint64_t __atomic_fetch_or_8(volatile void *ptr, uint64_t val, int memorder);
uint64_t __atomic_fetch_xor_8(volatile void *ptr, uint64_t val, int memorder);
uint64_t __atomic_fetch_nand_8(volatile void *ptr, uint64_t val, int memorder);
bool __atomic_is_lock_free(size_t size, const volatile void *ptr);

uint64_t __atomic_load_8(const volatile void *ptr, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t v = *(const volatile uint64_t *)ptr;
    ctb_atomic64_unlock(lk);
    return v;
}

void __atomic_store_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    *(volatile uint64_t *)ptr = val;
    ctb_atomic64_unlock(lk);
}

uint64_t __atomic_exchange_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = val;
    ctb_atomic64_unlock(lk);
    return old;
}

bool __atomic_compare_exchange_8(
    volatile void *ptr,
    void *expected,
    uint64_t desired,
    bool weak,
    int success_memorder,
    int failure_memorder
) {
    (void)weak;
    (void)success_memorder;
    (void)failure_memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t cur = *(volatile uint64_t *)ptr;
    uint64_t exp_val;
    memcpy(&exp_val, expected, sizeof(uint64_t));
    bool ok = (cur == exp_val);
    if (ok) {
        *(volatile uint64_t *)ptr = desired;
    } else {
        memcpy(expected, &cur, sizeof(uint64_t));
    }
    ctb_atomic64_unlock(lk);
    return ok;
}

uint64_t __atomic_fetch_add_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = old + val;
    ctb_atomic64_unlock(lk);
    return old;
}

uint64_t __atomic_fetch_sub_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = old - val;
    ctb_atomic64_unlock(lk);
    return old;
}

uint64_t __atomic_fetch_and_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = old & val;
    ctb_atomic64_unlock(lk);
    return old;
}

uint64_t __atomic_fetch_or_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = old | val;
    ctb_atomic64_unlock(lk);
    return old;
}

uint64_t __atomic_fetch_xor_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = old ^ val;
    ctb_atomic64_unlock(lk);
    return old;
}

uint64_t __atomic_fetch_nand_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    volatile uint8_t *lk = ctb_atomic64_slot(ptr);
    ctb_atomic64_lock(lk);
    uint64_t old = *(volatile uint64_t *)ptr;
    *(volatile uint64_t *)ptr = ~(old & val);
    ctb_atomic64_unlock(lk);
    return old;
}

bool ctb_atomic_is_lock_free(size_t size, const volatile void *ptr)
    CTB_ASM_SYM("__atomic_is_lock_free");
bool ctb_atomic_is_lock_free(size_t size, const volatile void *ptr) {
    if (size == 0 || size > 4 || (size & (size - 1)) != 0) {
        return false;
    }
    return (((uintptr_t)ptr) & (size - 1)) == 0;
}

/* ========================================================================== *
 * 3. Pure-SVR4 `qsort` and `bsearch`                                         *
 * ========================================================================== */

static void ctb_swap_bytes(uint8_t *a, uint8_t *b, size_t width) {
    while (width > 0) {
        uint8_t tmp = *a;
        *a++ = *b;
        *b++ = tmp;
        width--;
    }
}

static void ctb_sift_down(
    uint8_t *base,
    size_t start,
    size_t end,
    size_t width,
    int (*compar)(const void *, const void *)
) {
    size_t root = start;
    while (root <= (end - 1) / 2) {
        size_t child = root * 2 + 1;
        size_t swap_idx = root;
        if (compar(base + swap_idx * width, base + child * width) < 0) {
            swap_idx = child;
        }
        if (child + 1 <= end
            && compar(base + swap_idx * width, base + (child + 1) * width) < 0) {
            swap_idx = child + 1;
        }
        if (swap_idx == root) {
            return;
        }
        ctb_swap_bytes(base + root * width, base + swap_idx * width, width);
        root = swap_idx;
    }
}

void qsort(
    void *base,
    size_t nel,
    size_t width,
    int (*compar)(const void *, const void *)
) {
    if (base == 0 || compar == 0 || nel < 2 || width == 0) {
        return;
    }
    uint8_t *arr = (uint8_t *)base;
    size_t start = (nel - 2) / 2;
    for (;;) {
        ctb_sift_down(arr, start, nel - 1, width, compar);
        if (start == 0) {
            break;
        }
        start--;
    }
    size_t end = nel - 1;
    while (end > 0) {
        ctb_swap_bytes(arr + end * width, arr, width);
        end--;
        ctb_sift_down(arr, 0, end, width, compar);
    }
}

void *bsearch(
    const void *key,
    const void *base,
    size_t nel,
    size_t width,
    int (*compar)(const void *, const void *)
) {
    if (key == 0 || base == 0 || compar == 0 || nel == 0 || width == 0) {
        return 0;
    }
    const uint8_t *arr = (const uint8_t *)base;
    size_t lo = 0;
    size_t hi = nel;
    while (lo < hi) {
        size_t mid = lo + (hi - lo) / 2;
        const void *elem = arr + mid * width;
        int cmp = compar(key, elem);
        if (cmp == 0) {
            return (void *)(uintptr_t)elem;
        }
        if (cmp < 0) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    return 0;
}

/* ========================================================================== *
 * 4. Variadic `vsnprintf` / `snprintf` / `fprintf` / `syslog` / `sscanf`     *
 * ========================================================================== */

static inline int ctb_ppc_snprintf_u32(
    const void *fn,
    char *dst,
    size_t cap,
    const char *spec,
    uint32_t v
) {
    return CTB_DARWIN_CALL4(int, fn, dst, cap, spec, v);
}

static inline int ctb_ppc_snprintf_u64(
    const void *fn,
    char *dst,
    size_t cap,
    const char *spec,
    uint64_t v
) {
    /*
     * Darwin PowerOpen variadic int64 argument #4 (`r3=dst, r4=cap, r5=spec`):
     * consecutive GPR pair `r6:r7` (high word in `r6`, low word in `r7`).
     */
    return CTB_DARWIN_CALL5(
        int,
        fn,
        dst,
        cap,
        spec,
        (uint32_t)(v >> 32),
        (uint32_t)v
    );
}

static inline int ctb_ppc_snprintf_f64(
    const void *fn,
    char *dst,
    size_t cap,
    const char *spec,
    double v
) {
    /*
     * Darwin PowerOpen variadic double argument #4 (`r3=dst, r4=cap, r5=spec`):
     * passed in `f1` AND mirrored into GPR pair `r6:r7`.
     */
    union {
        double   d;
        uint64_t u;
    } bits;
    bits.d = v;
    register uintptr_t r3 __asm__("r3") = (uintptr_t)dst;
    register uintptr_t r4 __asm__("r4") = (uintptr_t)cap;
    register uintptr_t r5 __asm__("r5") = (uintptr_t)spec;
    register uintptr_t r6 __asm__("r6") = (uintptr_t)(bits.u >> 32);
    register uintptr_t r7 __asm__("r7") = (uintptr_t)bits.u;
    register double f1 __asm__("f1") = v;
    register const void *r12 __asm__("r12") = fn;
    __asm__ volatile(
        "stwu 1, -64(1)\n\t"
        "stw 2, 60(1)\n\t"
        "mtctr 12\n\t"
        "bctrl\n\t"
        "lwz 2, 60(1)\n\t"
        "addi 1, 1, 64"
        : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+d"(f1), "+r"(r12)
        :
        : "r8", "r9", "r10",
          CTB_PPC_DARWIN_CLOBBERS_BASE
    );
    return (int)r3;
}

static size_t ctb_append_int_dec(char *out, size_t pos, size_t cap, int val) {
    char tmp[16];
    unsigned int u;
    if (val < 0) {
        if (pos + 1 < cap) {
            out[pos++] = '-';
        }
        u = (unsigned int)(-(val + 1)) + 1u;
    } else {
        u = (unsigned int)val;
    }
    int n = 0;
    do {
        tmp[n++] = (char)('0' + (u % 10u));
        u /= 10u;
    } while (u > 0);
    while (n > 0 && pos + 1 < cap) {
        out[pos++] = tmp[--n];
    }
    return pos;
}

static void ctb_emit_byte(char *dst, size_t size, size_t *total, char c) {
    size_t idx = *total;
    if (dst != 0 && size > 0 && idx + 1 < size) {
        dst[idx] = c;
    }
    *total = idx + 1;
}

int vsnprintf(char *dst, size_t size, const char *fmt, va_list ap) {
    static void *volatile s_darwin_snprintf = 0;
    void *raw_snprintf = ctb_ppc_sym(&s_darwin_snprintf, "snprintf");

    if (fmt == 0) {
        if (dst != 0 && size > 0) {
            dst[0] = '\0';
        }
        return 0;
    }

    size_t total = 0;
    const char *p = fmt;

    while (*p != '\0') {
        if (*p != '%') {
            ctb_emit_byte(dst, size, &total, *p++);
            continue;
        }
        p++; /* skip '%' */
        if (*p == '%') {
            ctb_emit_byte(dst, size, &total, *p++);
            continue;
        }

        char spec[64];
        size_t sp = 0;
        spec[sp++] = '%';

        /* 1. Flags */
        while (*p == '-' || *p == '+' || *p == ' ' || *p == '#'
               || *p == '0' || *p == '\'') {
            if (sp + 2 < sizeof(spec)) {
                spec[sp++] = *p;
            }
            p++;
        }

        /* 2. Field width */
        if (*p == '*') {
            p++;
            int w = va_arg(ap, int);
            sp = ctb_append_int_dec(spec, sp, sizeof(spec) - 4, w);
        } else {
            while (*p >= '0' && *p <= '9') {
                if (sp + 2 < sizeof(spec)) {
                    spec[sp++] = *p;
                }
                p++;
            }
        }

        /* 3. Precision */
        if (*p == '.') {
            if (sp + 2 < sizeof(spec)) {
                spec[sp++] = '.';
            }
            p++;
            if (*p == '*') {
                p++;
                int prec = va_arg(ap, int);
                if (prec >= 0) {
                    sp = ctb_append_int_dec(spec, sp, sizeof(spec) - 4, prec);
                } else {
                    /* Negative dynamic precision means omit precision (`.*`). */
                    sp--;
                }
            } else {
                while (*p >= '0' && *p <= '9') {
                    if (sp + 2 < sizeof(spec)) {
                        spec[sp++] = *p;
                    }
                    p++;
                }
            }
        }

        /* 4. Length modifier */
        int is_64 = 0;
        int is_long_dbl = 0;
        if (*p == 'h') {
            p++;
            if (*p == 'h') {
                p++;
                if (sp + 3 < sizeof(spec)) {
                    spec[sp++] = 'h';
                    spec[sp++] = 'h';
                }
            } else if (sp + 2 < sizeof(spec)) {
                spec[sp++] = 'h';
            }
        } else if (*p == 'l') {
            p++;
            if (*p == 'l') {
                p++;
                is_64 = 1;
                if (sp + 3 < sizeof(spec)) {
                    spec[sp++] = 'l';
                    spec[sp++] = 'l';
                }
            } else if (sp + 2 < sizeof(spec)) {
                spec[sp++] = 'l';
            }
        } else if (*p == 'j') {
            p++;
            is_64 = 1;
            if (sp + 3 < sizeof(spec)) {
                spec[sp++] = 'l';
                spec[sp++] = 'l';
            }
        } else if (*p == 'z' || *p == 't') {
            /* 32-bit ILP32: size_t and ptrdiff_t are 32-bit; normalize to 'l'. */
            p++;
            if (sp + 2 < sizeof(spec)) {
                spec[sp++] = 'l';
            }
        } else if (*p == 'L') {
            p++;
            is_long_dbl = 1;
        }

        char conv = *p;
        if (conv == '\0') {
            break;
        }
        p++;
        spec[sp++] = conv;
        spec[sp] = '\0';

        char *sub_dst = 0;
        size_t sub_cap = 0;
        if (dst != 0 && size > 0 && total < size) {
            sub_dst = dst + total;
            sub_cap = size - total;
        }

        int chunk = 0;
        switch (conv) {
            case 'd':
            case 'i': {
                if (is_64) {
                    int64_t v = va_arg(ap, int64_t);
                    if (raw_snprintf != 0) {
                        chunk = ctb_ppc_snprintf_u64(
                            raw_snprintf, sub_dst, sub_cap, spec, (uint64_t)v
                        );
                    }
                } else {
                    int v = va_arg(ap, int);
                    if (raw_snprintf != 0) {
                        chunk = ctb_ppc_snprintf_u32(
                            raw_snprintf, sub_dst, sub_cap, spec, (uint32_t)v
                        );
                    }
                }
                break;
            }
            case 'u':
            case 'o':
            case 'x':
            case 'X': {
                if (is_64) {
                    uint64_t v = va_arg(ap, uint64_t);
                    if (raw_snprintf != 0) {
                        chunk = ctb_ppc_snprintf_u64(
                            raw_snprintf, sub_dst, sub_cap, spec, v
                        );
                    }
                } else {
                    unsigned int v = va_arg(ap, unsigned int);
                    if (raw_snprintf != 0) {
                        chunk = ctb_ppc_snprintf_u32(
                            raw_snprintf, sub_dst, sub_cap, spec, (uint32_t)v
                        );
                    }
                }
                break;
            }
            case 'c': {
                int v = va_arg(ap, int);
                if (raw_snprintf != 0) {
                    chunk = ctb_ppc_snprintf_u32(
                        raw_snprintf, sub_dst, sub_cap, spec, (uint32_t)v
                    );
                } else {
                    ctb_emit_byte(dst, size, &total, (char)v);
                }
                break;
            }
            case 's': {
                const char *s = va_arg(ap, const char *);
                if (s == 0) {
                    s = "(null)";
                }
                if (raw_snprintf != 0) {
                    chunk = ctb_ppc_snprintf_u32(
                        raw_snprintf,
                        sub_dst,
                        sub_cap,
                        spec,
                        (uint32_t)(uintptr_t)s
                    );
                } else {
                    while (*s != '\0') {
                        ctb_emit_byte(dst, size, &total, *s++);
                    }
                }
                break;
            }
            case 'p': {
                const void *ptr = va_arg(ap, const void *);
                if (raw_snprintf != 0) {
                    chunk = ctb_ppc_snprintf_u32(
                        raw_snprintf,
                        sub_dst,
                        sub_cap,
                        spec,
                        (uint32_t)(uintptr_t)ptr
                    );
                }
                break;
            }
            case 'f':
            case 'F':
            case 'e':
            case 'E':
            case 'g':
            case 'G':
            case 'a':
            case 'A': {
                double dv = is_long_dbl
                    ? (double)va_arg(ap, long double)
                    : va_arg(ap, double);
                if (raw_snprintf != 0) {
                    chunk = ctb_ppc_snprintf_f64(
                        raw_snprintf, sub_dst, sub_cap, spec, dv
                    );
                }
                break;
            }
            case 'n': {
                if (is_64) {
                    int64_t *np = va_arg(ap, int64_t *);
                    if (np != 0) {
                        *np = (int64_t)total;
                    }
                } else {
                    int *np = va_arg(ap, int *);
                    if (np != 0) {
                        *np = (int)total;
                    }
                }
                break;
            }
            default: {
                ctb_emit_byte(dst, size, &total, conv);
                break;
            }
        }

        if (chunk < 0) {
            return -1;
        }
        total += (size_t)chunk;
    }

    if (dst != 0 && size > 0) {
        size_t term = (total < size) ? total : (size - 1);
        dst[term] = '\0';
    }
    return (int)total;
}

int snprintf(char *dst, size_t size, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int rc = vsnprintf(dst, size, fmt, ap);
    va_end(ap);
    return rc;
}

int vfprintf(FILE *stream, const char *fmt, va_list ap) {
    char stack_buf[512];
    va_list ap_copy;
    va_copy(ap_copy, ap);
    int needed = vsnprintf(stack_buf, sizeof(stack_buf), fmt, ap);
    if (needed < 0) {
        va_end(ap_copy);
        return -1;
    }
    if ((size_t)needed < sizeof(stack_buf)) {
        va_end(ap_copy);
        if (needed > 0 && stream != 0) {
            (void)fwrite(stack_buf, 1, (size_t)needed, stream);
        }
        return needed;
    }
    char *heap_buf = (char *)malloc((size_t)needed + 1);
    if (heap_buf == 0) {
        va_end(ap_copy);
        if (stream != 0) {
            (void)fwrite(stack_buf, 1, sizeof(stack_buf) - 1, stream);
        }
        return -1;
    }
    (void)vsnprintf(heap_buf, (size_t)needed + 1, fmt, ap_copy);
    va_end(ap_copy);
    if (stream != 0) {
        (void)fwrite(heap_buf, 1, (size_t)needed, stream);
    }
    free(heap_buf);
    return needed;
}

int fprintf(FILE *stream, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int rc = vfprintf(stream, fmt, ap);
    va_end(ap);
    return rc;
}

int vprintf(const char *fmt, va_list ap) {
    return vfprintf(stdout, fmt, ap);
}

int printf(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int rc = vfprintf(stdout, fmt, ap);
    va_end(ap);
    return rc;
}

void vsyslog(int priority, const char *message, va_list ap) {
    static void *volatile s_syslog = 0;
    void *raw_syslog = ctb_ppc_sym(&s_syslog, "syslog");
    if (raw_syslog == 0) {
        return;
    }
    char buf[1024];
    (void)vsnprintf(buf, sizeof(buf), message, ap);
    CTB_DARWIN_CALL3_VOID(raw_syslog, priority, "%s", buf);
}

void syslog(int priority, const char *message, ...) {
    va_list ap;
    va_start(ap, message);
    vsyslog(priority, message, ap);
    va_end(ap);
}

static size_t ctb_count_scanf_outputs(const char *fmt) {
    size_t count = 0;
    if (fmt == 0) {
        return 0;
    }
    const char *p = fmt;
    while (*p != '\0') {
        if (*p != '%') {
            p++;
            continue;
        }
        p++;
        if (*p == '%' || *p == '\0') {
            if (*p == '%') {
                p++;
            }
            continue;
        }
        bool suppressed = false;
        if (*p == '*') {
            suppressed = true;
            p++;
        }
        while (*p >= '0' && *p <= '9') {
            p++;
        }
        while (*p == 'h' || *p == 'l' || *p == 'j' || *p == 'z'
               || *p == 't' || *p == 'L') {
            p++;
        }
        if (*p == '[') {
            p++;
            if (*p == '^') {
                p++;
            }
            if (*p == ']') {
                p++;
            }
            while (*p != '\0' && *p != ']') {
                p++;
            }
        }
        if (*p != '\0') {
            p++;
            if (!suppressed) {
                count++;
            }
        }
    }
    return count;
}

int sscanf(const char *str, const char *fmt, ...) {
    static void *volatile s_sscanf = 0;
    void *raw_sscanf = ctb_ppc_sym(&s_sscanf, "sscanf");
    if (raw_sscanf == 0 || str == 0 || fmt == 0) {
        return -1;
    }
    size_t n = ctb_count_scanf_outputs(fmt);
    if (n > 5) {
        n = 5;
    }
    void *ptrs[5] = { 0, 0, 0, 0, 0 };
    va_list ap;
    va_start(ap, fmt);
    for (size_t i = 0; i < n; i++) {
        ptrs[i] = va_arg(ap, void *);
    }
    va_end(ap);
    return CTB_DARWIN_CALL7(
        int, raw_sscanf, str, fmt, ptrs[0], ptrs[1], ptrs[2], ptrs[3], ptrs[4]
    );
}

/* ========================================================================== *
 * 5. Variadic POSIX Forwarders (`open`, `fcntl`, `ioctl`, `shm_open`, etc.)  *
 * ========================================================================== */

extern int ctb_open_unix2003(const char *path, int oflag, ...)
    CTB_ASM_SYM("open$UNIX2003");
extern int ctb_fcntl_unix2003(int fd, int cmd, ...)
    CTB_ASM_SYM("fcntl$UNIX2003");

int open(const char *path, int oflag, ...) {
    mode_t mode = 0;
    if ((oflag & O_CREAT) != 0) {
        va_list ap;
        va_start(ap, oflag);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
    }
    return ctb_open_unix2003(path, oflag, (int)mode);
}

int fcntl(int fd, int cmd, ...) {
    va_list ap;
    va_start(ap, cmd);
    intptr_t arg = va_arg(ap, intptr_t);
    va_end(ap);
    return ctb_fcntl_unix2003(fd, cmd, arg);
}

int ioctl(int fd, unsigned long request, ...) {
    static void *volatile s_ioctl = 0;
    void *raw_ioctl = ctb_ppc_sym(&s_ioctl, "ioctl");
    if (raw_ioctl == 0) {
        errno = ENOSYS;
        return -1;
    }
    va_list ap;
    va_start(ap, request);
    uintptr_t arg = va_arg(ap, uintptr_t);
    va_end(ap);
    return CTB_DARWIN_CALL3(int, raw_ioctl, fd, request, arg);
}

int shm_open(const char *name, int oflag, ...) {
    static void *volatile s_shm_open = 0;
    static void *volatile s_pt_self = 0;
    int mode = 0;
    va_list ap;
    va_start(ap, oflag);
    mode = va_arg(ap, int);
    va_end(ap);

    int want_cloexec = (oflag & 0x01000000) != 0;
    int stripped = oflag & ~0x01000000;

    /* Rhapsody 5.3 (which lacks `pthread_self`) exports a stub `shm_open` whose
     * kernel syscall is `nosys` (`SIGSYS`); only call native `shm_open` on
     * Darwin 1.x+ where POSIX pthreads and XNU POSIX shm are present. */
    void *has_pt = ctb_ppc_sym(&s_pt_self, "pthread_self");
    void *raw_shm_open = (has_pt != 0) ? ctb_ppc_sym(&s_shm_open, "shm_open") : 0;
    if (raw_shm_open != 0) {
        int fd = CTB_DARWIN_CALL3(int, raw_shm_open, name, stripped, mode);
        if (fd >= 0) {
            if (want_cloexec) {
                int cur = fcntl(fd, F_GETFD, 0);
                if (cur >= 0) {
                    (void)fcntl(fd, F_SETFD, cur | FD_CLOEXEC);
                }
            }
            return fd;
        }
        if (errno != ENOSYS) {
            return -1;
        }
    }

    /* Rhapsody 5.3 fallback: back POSIX named shared memory with `/tmp/.ctb_shm_*`. */
    if (name == 0 || name[0] == '\0') {
        errno = EINVAL;
        return -1;
    }
    const char *s = (name[0] == '/') ? (name + 1) : name;
    if (s[0] == '\0') {
        errno = EINVAL;
        return -1;
    }
    char path[128];
    static const char prefix[] = "/tmp/.ctb_shm_";
    size_t pos = sizeof(prefix) - 1u;
    memcpy(path, prefix, pos);
    for (size_t i = 0; s[i] != '\0'; i++) {
        if (pos + 1u >= sizeof(path)) {
            errno = ENAMETOOLONG;
            return -1;
        }
        char ch = s[i];
        if (ch == '/') {
            errno = EINVAL;
            return -1;
        }
        path[pos++] = ch;
    }
    path[pos] = '\0';
    return ctb_open_unix2003(path, oflag, mode);
}

sem_t *sem_open(const char *name, int oflag, ...) {
    static void *volatile s_sem_open = 0;
    void *raw_sem_open = ctb_ppc_sym(&s_sem_open, "sem_open");
    if (raw_sem_open == 0) {
        errno = ENOSYS;
        return (sem_t *)(uintptr_t)-1;
    }
    if ((oflag & O_CREAT) != 0) {
        va_list ap;
        va_start(ap, oflag);
        int mode = va_arg(ap, int);
        unsigned int val = va_arg(ap, unsigned int);
        va_end(ap);
        return CTB_DARWIN_CALL4(sem_t *, raw_sem_open, name, oflag, mode, val);
    }
    return CTB_DARWIN_CALL2(sem_t *, raw_sem_open, name, oflag);
}

#include "ppc_darwin_callbacks_pthread_signal.c"
#include "ppc_darwin_callbacks_objc_cocoa.c"
