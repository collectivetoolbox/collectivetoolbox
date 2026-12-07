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

/* ========================================================================== *
 * 6. Reverse-Callback Bridges (`pthread_*`, `cxa_atexit`, `signal`, etc.)    *
 * ========================================================================== */

extern void *__ctb_ppc_pthread_trampoline(void *arg);
extern void __ctb_ppc_once_trampoline(void);
extern void __ctb_ppc_atfork_prepare_trampoline(void);
extern void __ctb_ppc_atfork_parent_trampoline(void);
extern void __ctb_ppc_atfork_child_trampoline(void);
extern void __ctb_ppc_cxa_atexit_trampoline(void *arg);
extern void __ctb_ppc_signal_trampoline(int sig, siginfo_t *info, void *uctx);

struct ctb_ppc_pthread_ctx {
    void  *(*start_routine)(void *);
    void  *arg;
    size_t stack_size;
    int    is_cthread;
};

static void ctb_rhapsody_tsd_cleanup_self(void);
static void ctb_fast_tsd_register_thread(
    uintptr_t cur_sp,
    size_t    hint_stack_size,
    int       is_main
);
static void ctb_fast_tsd_unregister_by_sp(uintptr_t cur_sp);

void *__ctb_ppc_pthread_run(void *raw_ctx);
void *__ctb_ppc_pthread_run(void *raw_ctx) {
    struct ctb_ppc_pthread_ctx *ctx = (struct ctb_ppc_pthread_ctx *)raw_ctx;
    void *(*fn)(void *) = ctx->start_routine;
    void *arg = ctx->arg;
    size_t stack_size = ctx->stack_size;
    int is_ct = ctx->is_cthread;
    free(ctx);
    ctb_fast_tsd_register_thread(
        (uintptr_t)__builtin_frame_address(0),
        stack_size,
        0
    );
    void *res = fn(arg);
    ctb_fast_tsd_unregister_by_sp((uintptr_t)__builtin_frame_address(0));
    if (is_ct) {
        ctb_rhapsody_tsd_cleanup_self();
    }
    return res;
}

int pthread_create(
    pthread_t *thread,
    const pthread_attr_t *attr,
    void *(*start_routine)(void *),
    void *arg
) {
    static void *volatile s_fn = 0;
    static void *volatile s_cfork = 0;
    void *raw_create = ctb_ppc_sym(&s_fn, "pthread_create");
    if (start_routine == 0) {
        return EINVAL;
    }
    if (raw_create == 0) {
        void *raw_cfork = ctb_ppc_sym(&s_cfork, "cthread_fork");
        if (raw_cfork == 0) {
            return ENOSYS;
        }
        struct ctb_ppc_pthread_ctx *ctx = (struct ctb_ppc_pthread_ctx *)malloc(
            sizeof(struct ctb_ppc_pthread_ctx)
        );
        if (ctx == 0) {
            return ENOMEM;
        }
        ctx->start_routine = start_routine;
        ctx->arg = arg;
        ctx->stack_size = 0;
        ctx->is_cthread = 1;
        void *ct = CTB_DARWIN_CALL2(
            void *, raw_cfork, __ctb_ppc_pthread_trampoline, ctx
        );
        if (ct == 0) {
            free(ctx);
            return EAGAIN;
        }
        if (thread != 0) {
            *thread = (pthread_t)ct;
        }
        return 0;
    }
    size_t hint_stack_size = 0;
    if (attr != 0) {
        static void *volatile s_attr_getsz = 0;
        void *raw_getsz = ctb_ppc_sym(&s_attr_getsz, "pthread_attr_getstacksize");
        if (raw_getsz != 0) {
            size_t sz = 0;
            if (CTB_DARWIN_CALL2(int, raw_getsz, attr, &sz) == 0) {
                hint_stack_size = sz;
            }
        }
    }
    struct ctb_ppc_pthread_ctx *ctx = (struct ctb_ppc_pthread_ctx *)malloc(
        sizeof(struct ctb_ppc_pthread_ctx)
    );
    if (ctx == 0) {
        return ENOMEM;
    }
    ctx->start_routine = start_routine;
    ctx->arg = arg;
    ctx->stack_size = hint_stack_size;
    ctx->is_cthread = 0;
    int rc = CTB_DARWIN_CALL4(
        int, raw_create, thread, attr, __ctb_ppc_pthread_trampoline, ctx
    );
    if (rc != 0) {
        free(ctx);
    }
    return rc;
}

#define CTB_PPC_TSD_SLOTS 64

#define CTB_DECL_TSD_TRAMP(n) extern void __ctb_ppc_tsd_tramp_##n(void *);
CTB_DECL_TSD_TRAMP(0)  CTB_DECL_TSD_TRAMP(1)  CTB_DECL_TSD_TRAMP(2)  CTB_DECL_TSD_TRAMP(3)
CTB_DECL_TSD_TRAMP(4)  CTB_DECL_TSD_TRAMP(5)  CTB_DECL_TSD_TRAMP(6)  CTB_DECL_TSD_TRAMP(7)
CTB_DECL_TSD_TRAMP(8)  CTB_DECL_TSD_TRAMP(9)  CTB_DECL_TSD_TRAMP(10) CTB_DECL_TSD_TRAMP(11)
CTB_DECL_TSD_TRAMP(12) CTB_DECL_TSD_TRAMP(13) CTB_DECL_TSD_TRAMP(14) CTB_DECL_TSD_TRAMP(15)
CTB_DECL_TSD_TRAMP(16) CTB_DECL_TSD_TRAMP(17) CTB_DECL_TSD_TRAMP(18) CTB_DECL_TSD_TRAMP(19)
CTB_DECL_TSD_TRAMP(20) CTB_DECL_TSD_TRAMP(21) CTB_DECL_TSD_TRAMP(22) CTB_DECL_TSD_TRAMP(23)
CTB_DECL_TSD_TRAMP(24) CTB_DECL_TSD_TRAMP(25) CTB_DECL_TSD_TRAMP(26) CTB_DECL_TSD_TRAMP(27)
CTB_DECL_TSD_TRAMP(28) CTB_DECL_TSD_TRAMP(29) CTB_DECL_TSD_TRAMP(30) CTB_DECL_TSD_TRAMP(31)
CTB_DECL_TSD_TRAMP(32) CTB_DECL_TSD_TRAMP(33) CTB_DECL_TSD_TRAMP(34) CTB_DECL_TSD_TRAMP(35)
CTB_DECL_TSD_TRAMP(36) CTB_DECL_TSD_TRAMP(37) CTB_DECL_TSD_TRAMP(38) CTB_DECL_TSD_TRAMP(39)
CTB_DECL_TSD_TRAMP(40) CTB_DECL_TSD_TRAMP(41) CTB_DECL_TSD_TRAMP(42) CTB_DECL_TSD_TRAMP(43)
CTB_DECL_TSD_TRAMP(44) CTB_DECL_TSD_TRAMP(45) CTB_DECL_TSD_TRAMP(46) CTB_DECL_TSD_TRAMP(47)
CTB_DECL_TSD_TRAMP(48) CTB_DECL_TSD_TRAMP(49) CTB_DECL_TSD_TRAMP(50) CTB_DECL_TSD_TRAMP(51)
CTB_DECL_TSD_TRAMP(52) CTB_DECL_TSD_TRAMP(53) CTB_DECL_TSD_TRAMP(54) CTB_DECL_TSD_TRAMP(55)
CTB_DECL_TSD_TRAMP(56) CTB_DECL_TSD_TRAMP(57) CTB_DECL_TSD_TRAMP(58) CTB_DECL_TSD_TRAMP(59)
CTB_DECL_TSD_TRAMP(60) CTB_DECL_TSD_TRAMP(61) CTB_DECL_TSD_TRAMP(62) CTB_DECL_TSD_TRAMP(63)

static void (*const s_tsd_tramps[CTB_PPC_TSD_SLOTS])(void *) = {
    __ctb_ppc_tsd_tramp_0,  __ctb_ppc_tsd_tramp_1,  __ctb_ppc_tsd_tramp_2,  __ctb_ppc_tsd_tramp_3,
    __ctb_ppc_tsd_tramp_4,  __ctb_ppc_tsd_tramp_5,  __ctb_ppc_tsd_tramp_6,  __ctb_ppc_tsd_tramp_7,
    __ctb_ppc_tsd_tramp_8,  __ctb_ppc_tsd_tramp_9,  __ctb_ppc_tsd_tramp_10, __ctb_ppc_tsd_tramp_11,
    __ctb_ppc_tsd_tramp_12, __ctb_ppc_tsd_tramp_13, __ctb_ppc_tsd_tramp_14, __ctb_ppc_tsd_tramp_15,
    __ctb_ppc_tsd_tramp_16, __ctb_ppc_tsd_tramp_17, __ctb_ppc_tsd_tramp_18, __ctb_ppc_tsd_tramp_19,
    __ctb_ppc_tsd_tramp_20, __ctb_ppc_tsd_tramp_21, __ctb_ppc_tsd_tramp_22, __ctb_ppc_tsd_tramp_23,
    __ctb_ppc_tsd_tramp_24, __ctb_ppc_tsd_tramp_25, __ctb_ppc_tsd_tramp_26, __ctb_ppc_tsd_tramp_27,
    __ctb_ppc_tsd_tramp_28, __ctb_ppc_tsd_tramp_29, __ctb_ppc_tsd_tramp_30, __ctb_ppc_tsd_tramp_31,
    __ctb_ppc_tsd_tramp_32, __ctb_ppc_tsd_tramp_33, __ctb_ppc_tsd_tramp_34, __ctb_ppc_tsd_tramp_35,
    __ctb_ppc_tsd_tramp_36, __ctb_ppc_tsd_tramp_37, __ctb_ppc_tsd_tramp_38, __ctb_ppc_tsd_tramp_39,
    __ctb_ppc_tsd_tramp_40, __ctb_ppc_tsd_tramp_41, __ctb_ppc_tsd_tramp_42, __ctb_ppc_tsd_tramp_43,
    __ctb_ppc_tsd_tramp_44, __ctb_ppc_tsd_tramp_45, __ctb_ppc_tsd_tramp_46, __ctb_ppc_tsd_tramp_47,
    __ctb_ppc_tsd_tramp_48, __ctb_ppc_tsd_tramp_49, __ctb_ppc_tsd_tramp_50, __ctb_ppc_tsd_tramp_51,
    __ctb_ppc_tsd_tramp_52, __ctb_ppc_tsd_tramp_53, __ctb_ppc_tsd_tramp_54, __ctb_ppc_tsd_tramp_55,
    __ctb_ppc_tsd_tramp_56, __ctb_ppc_tsd_tramp_57, __ctb_ppc_tsd_tramp_58, __ctb_ppc_tsd_tramp_59,
    __ctb_ppc_tsd_tramp_60, __ctb_ppc_tsd_tramp_61, __ctb_ppc_tsd_tramp_62, __ctb_ppc_tsd_tramp_63,
};

struct ctb_ppc_tsd_entry {
    int            in_use;
    pthread_key_t  key;
    void         (*dtor)(void *);
};

static volatile uint8_t s_tsd_lock = 0;
static struct ctb_ppc_tsd_entry s_tsd_entries[CTB_PPC_TSD_SLOTS];

/*
 * User-space stack-bounds TSD fast cache for 32-bit PowerPC Darwin/Rhapsody.
 *
 * On PowerPC 750/7400 (G3/G4), `SPRG3` is supervisor-only, so `libSystem`'s
 * `pthread_getspecific` executes a privileged `sc` (`0x7ff2`) kernel trap on
 * every call (and Rhapsody calls `cthread_self()` + spinlock). Crates such as
 * `boa_gc` dereference `thread_local!` millions of times per second.
 *
 * Each active thread registered by our runtime owns a strictly disjoint stack
 * address range `[low, low + size)`, packed as `(low_page_4k << 12) | pages_4k`
 * in a single atomic 32-bit word (`bounds`) so tear-free lockless lookups take
 * ~10 ALU/load instructions and zero kernel traps. Any uncached stack (such as
 * `sigaltstack`, foreign OS threads, or destructor teardown after `bounds` is
 * cleared) falls through to the authoritative `libSystem` / Rhapsody TSD table.
 */
#define CTB_FAST_TSD_MAX_THREADS 64u
#define CTB_FAST_TSD_MAX_KEYS    512u

struct ctb_fast_tsd_slot {
    uint32_t bounds;
    void    *vals[CTB_FAST_TSD_MAX_KEYS];
};

static uint8_t s_fast_key_owned[CTB_FAST_TSD_MAX_KEYS];
static struct ctb_fast_tsd_slot s_fast_threads[CTB_FAST_TSD_MAX_THREADS];
static uint32_t s_fast_mru_slot = 0;
static uint32_t s_fast_slot_limit = 0;
static int s_fast_main_registered = 0;
static int s_fast_cleanup_ready = 0;
static pthread_key_t s_fast_cleanup_key = 0;

static void ctb_fast_tsd_unregister_by_sp(uintptr_t cur_sp) {
    uint32_t lim = __atomic_load_n(&s_fast_slot_limit, __ATOMIC_RELAXED);
    for (uint32_t i = 0; i < lim; i++) {
        uint32_t b = __atomic_load_n(&s_fast_threads[i].bounds, __ATOMIC_RELAXED);
        if (b == 0) {
            continue;
        }
        uintptr_t low = (uintptr_t)(b & 0xFFFFF000u);
        uintptr_t sz  = ((uintptr_t)(b & 0x00000FFFu)) << 12;
        if (cur_sp - low < sz) {
            ctb_atomic64_lock(&s_tsd_lock);
            __atomic_store_n(&s_fast_threads[i].bounds, 0u, __ATOMIC_RELEASE);
            ctb_atomic64_unlock(&s_tsd_lock);
            return;
        }
    }
}

static void ctb_fast_tsd_ensure_cleanup_key(void) {
    if (__atomic_load_n(&s_fast_cleanup_ready, __ATOMIC_RELAXED) != 0) {
        return;
    }
    static void *volatile s_fn_kc = 0;
    void *raw_kc = ctb_ppc_sym(&s_fn_kc, "pthread_key_create");
    if (raw_kc == 0) {
        __atomic_store_n(&s_fast_cleanup_ready, -1, __ATOMIC_RELEASE);
        return;
    }
    int slot = -1;
    ctb_atomic64_lock(&s_tsd_lock);
    if (s_fast_cleanup_ready == 0) {
        for (int i = CTB_PPC_TSD_SLOTS - 1; i >= 0; i--) {
            if (!s_tsd_entries[i].in_use) {
                s_tsd_entries[i].in_use = 1;
                s_tsd_entries[i].dtor = 0;
                slot = i;
                break;
            }
        }
        if (slot < 0) {
            __atomic_store_n(&s_fast_cleanup_ready, -1, __ATOMIC_RELEASE);
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
    if (slot < 0) {
        return;
    }
    pthread_key_t k = 0;
    int rc = CTB_DARWIN_CALL2(int, raw_kc, &k, s_tsd_tramps[slot]);
    ctb_atomic64_lock(&s_tsd_lock);
    if (rc == 0 && s_fast_cleanup_ready == 0) {
        s_tsd_entries[slot].key = k;
        s_fast_cleanup_key = k;
        __atomic_store_n(&s_fast_cleanup_ready, 1, __ATOMIC_RELEASE);
    } else {
        s_tsd_entries[slot].in_use = 0;
        s_tsd_entries[slot].dtor = 0;
        if (s_fast_cleanup_ready == 0) {
            __atomic_store_n(&s_fast_cleanup_ready, -1, __ATOMIC_RELEASE);
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
}

static void *ctb_raw_tsd_get_slow(pthread_key_t key);

static void ctb_fast_tsd_register_thread(
    uintptr_t cur_sp,
    size_t    hint_stack_size,
    int       is_main
) {
    uintptr_t sp_low = 0;
    uintptr_t sp_high = 0;

    static void *volatile s_fn_self = 0;
    static void *volatile s_fn_saddr = 0;
    static void *volatile s_fn_ssize = 0;
    void *fn_self  = ctb_ppc_sym(&s_fn_self, "pthread_self");
    void *fn_saddr = ctb_ppc_sym(&s_fn_saddr, "pthread_get_stackaddr_np");
    void *fn_ssize = ctb_ppc_sym(&s_fn_ssize, "pthread_get_stacksize_np");
    if (fn_self != 0 && fn_saddr != 0 && fn_ssize != 0) {
        pthread_t self = CTB_DARWIN_CALL0(pthread_t, fn_self);
        uintptr_t addr = (uintptr_t)CTB_DARWIN_CALL1(void *, fn_saddr, self);
        size_t sz = CTB_DARWIN_CALL1(size_t, fn_ssize, self);
        if (sz >= 8192u && addr >= sz && cur_sp >= addr - sz && cur_sp < addr) {
            sp_low  = (addr - sz + 4095u) & ~(uintptr_t)4095u;
            sp_high = addr & ~(uintptr_t)4095u;
        } else if (sz >= 8192u && cur_sp >= addr && cur_sp < addr + sz) {
            sp_low  = (addr + 4095u) & ~(uintptr_t)4095u;
            sp_high = (addr + sz) & ~(uintptr_t)4095u;
        }
    }

    if (sp_high == 0 || cur_sp < sp_low || cur_sp >= sp_high) {
        if (is_main) {
            if (cur_sp >= 0xbf800000UL && cur_sp < 0xc0000000UL) {
                sp_high = 0xc0000000UL;
                size_t win = 2u * 1024u * 1024u;
                sp_low = (cur_sp > win)
                    ? ((cur_sp - win) & ~(uintptr_t)4095u)
                    : 0xbf800000UL;
            } else {
                sp_high = (cur_sp + 4095u) & ~(uintptr_t)4095u;
                size_t win = 256u * 1024u;
                sp_low = (cur_sp > win)
                    ? ((cur_sp - win) & ~(uintptr_t)4095u)
                    : 4096u;
            }
        } else {
            sp_high = (cur_sp + 4095u) & ~(uintptr_t)4095u;
            size_t win = (hint_stack_size >= 16384u)
                ? (hint_stack_size - 4096u)
                : (256u * 1024u);
            sp_low = (sp_high > win)
                ? ((sp_high - win + 4095u) & ~(uintptr_t)4095u)
                : 4096u;
        }
    }

    if (sp_high <= sp_low || cur_sp < sp_low || cur_sp >= sp_high) {
        return;
    }

    uintptr_t max_bytes = (uintptr_t)0xFFFu << 12;
    if (sp_high - sp_low > max_bytes) {
        sp_low = sp_high - max_bytes;
        if (cur_sp < sp_low) {
            return;
        }
    }

    ctb_fast_tsd_ensure_cleanup_key();
    if (__atomic_load_n(&s_fast_cleanup_ready, __ATOMIC_RELAXED) == 1) {
        static void *volatile s_fn_set = 0;
        void *raw_set = ctb_ppc_sym(&s_fn_set, "pthread_setspecific");
        if (raw_set != 0) {
            (void)CTB_DARWIN_CALL2(
                int, raw_set, s_fast_cleanup_key, (const void *)(uintptr_t)1u
            );
        }
    }

    void *initial_vals[CTB_FAST_TSD_MAX_KEYS];
    memset(initial_vals, 0, sizeof(initial_vals));
    if (is_main) {
        for (uint32_t k = 0; k < CTB_FAST_TSD_MAX_KEYS; k++) {
            if (__atomic_load_n(&s_fast_key_owned[k], __ATOMIC_RELAXED) != 0) {
                initial_vals[k] = ctb_raw_tsd_get_slow((pthread_key_t)k);
            }
        }
    }

    ctb_atomic64_lock(&s_tsd_lock);
    for (uint32_t u = 0; u < CTB_FAST_TSD_MAX_THREADS; u++) {
        uint32_t ub = __atomic_load_n(&s_fast_threads[u].bounds, __ATOMIC_RELAXED);
        if (ub == 0) {
            continue;
        }
        uintptr_t u_low  = (uintptr_t)(ub & 0xFFFFF000u);
        uintptr_t u_high = u_low + (((uintptr_t)(ub & 0x00000FFFu)) << 12);
        if (sp_low < u_high && u_low < sp_high) {
            if (u_high <= cur_sp && u_high > sp_low) {
                sp_low = u_high;
            } else if (u_low > cur_sp && u_low < sp_high) {
                sp_high = u_low;
            } else {
                ctb_atomic64_unlock(&s_tsd_lock);
                return;
            }
        }
    }

    uintptr_t pages = (sp_high > sp_low) ? ((sp_high - sp_low) >> 12) : 0;
    if (pages > 0 && pages <= 0xFFFu && cur_sp >= sp_low && cur_sp < sp_high) {
        for (uint32_t i = 0; i < CTB_FAST_TSD_MAX_THREADS; i++) {
            if (__atomic_load_n(&s_fast_threads[i].bounds, __ATOMIC_RELAXED) == 0) {
                memcpy(
                    s_fast_threads[i].vals,
                    initial_vals,
                    sizeof(s_fast_threads[i].vals)
                );
                uint32_t packed = (uint32_t)(sp_low & 0xFFFFF000u) | (uint32_t)pages;
                if (i + 1u > s_fast_slot_limit) {
                    __atomic_store_n(&s_fast_slot_limit, i + 1u, __ATOMIC_RELEASE);
                }
                __atomic_store_n(&s_fast_threads[i].bounds, packed, __ATOMIC_RELEASE);
                __atomic_store_n(&s_fast_mru_slot, i, __ATOMIC_RELAXED);
                break;
            }
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
}

static void ctb_fast_tsd_try_register_main(uintptr_t cur_sp) {
    int expected = 0;
    if (__atomic_compare_exchange_n(
            &s_fast_main_registered,
            &expected,
            1,
            false,
            __ATOMIC_ACQ_REL,
            __ATOMIC_RELAXED
        )) {
        ctb_fast_tsd_register_thread(cur_sp, 0, 1);
    }
}

void __ctb_ppc_tsd_dtor_run(void *value, int slot);
void __ctb_ppc_tsd_dtor_run(void *value, int slot) {
    ctb_fast_tsd_unregister_by_sp((uintptr_t)__builtin_frame_address(0));
    if (slot < 0 || slot >= CTB_PPC_TSD_SLOTS) {
        return;
    }
    ctb_atomic64_lock(&s_tsd_lock);
    void (*dtor)(void *) = s_tsd_entries[slot].in_use ? s_tsd_entries[slot].dtor : 0;
    ctb_atomic64_unlock(&s_tsd_lock);
    if (dtor != 0) {
        dtor(value);
    }
}

#define CTB_RHAP_TSD_MAX_THREADS 64
struct ctb_rhapsody_tsd_thread {
    int       active;
    uintptr_t tid;
    void     *vals[CTB_PPC_TSD_SLOTS + 1];
};
static int s_rhap_key_used[CTB_PPC_TSD_SLOTS + 1];
static void (*s_rhap_key_dtor[CTB_PPC_TSD_SLOTS + 1])(void *);
static struct ctb_rhapsody_tsd_thread s_rhap_threads[CTB_RHAP_TSD_MAX_THREADS];

static void ctb_rhapsody_tsd_cleanup_self(void) {
    uintptr_t tid = (uintptr_t)pthread_self();
    for (int pass = 0; pass < 4; pass++) {
        int any_called = 0;
        for (int k = 1; k <= CTB_PPC_TSD_SLOTS; k++) {
            void (*dtor)(void *) = 0;
            void *val = 0;
            ctb_atomic64_lock(&s_tsd_lock);
            if (s_rhap_key_used[k] && s_rhap_key_dtor[k] != 0) {
                for (int t = 0; t < CTB_RHAP_TSD_MAX_THREADS; t++) {
                    if (s_rhap_threads[t].active && s_rhap_threads[t].tid == tid) {
                        val = s_rhap_threads[t].vals[k];
                        s_rhap_threads[t].vals[k] = 0;
                        dtor = s_rhap_key_dtor[k];
                        break;
                    }
                }
            }
            ctb_atomic64_unlock(&s_tsd_lock);
            if (val != 0 && dtor != 0) {
                any_called = 1;
                dtor(val);
            }
        }
        if (!any_called) {
            break;
        }
    }
    ctb_atomic64_lock(&s_tsd_lock);
    for (int t = 0; t < CTB_RHAP_TSD_MAX_THREADS; t++) {
        if (s_rhap_threads[t].active && s_rhap_threads[t].tid == tid) {
            s_rhap_threads[t].active = 0;
            break;
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
}

static void ctb_fast_tsd_mark_key_created(pthread_key_t k) {
    unsigned long idx = (unsigned long)k;
    if (idx >= CTB_FAST_TSD_MAX_KEYS) {
        return;
    }
    ctb_atomic64_lock(&s_tsd_lock);
    for (uint32_t t = 0; t < CTB_FAST_TSD_MAX_THREADS; t++) {
        __atomic_store_n(&s_fast_threads[t].vals[idx], 0, __ATOMIC_RELAXED);
    }
    __atomic_store_n(&s_fast_key_owned[idx], 1u, __ATOMIC_RELEASE);
    ctb_atomic64_unlock(&s_tsd_lock);
}

static void ctb_fast_tsd_mark_key_deleted(pthread_key_t k) {
    unsigned long idx = (unsigned long)k;
    if (idx >= CTB_FAST_TSD_MAX_KEYS) {
        return;
    }
    ctb_atomic64_lock(&s_tsd_lock);
    __atomic_store_n(&s_fast_key_owned[idx], 0u, __ATOMIC_RELEASE);
    for (uint32_t t = 0; t < CTB_FAST_TSD_MAX_THREADS; t++) {
        __atomic_store_n(&s_fast_threads[t].vals[idx], 0, __ATOMIC_RELAXED);
    }
    ctb_atomic64_unlock(&s_tsd_lock);
}

int pthread_key_create(pthread_key_t *key, void (*destructor)(void *)) {
    static void *volatile s_fn = 0;
    void *raw_create = ctb_ppc_sym(&s_fn, "pthread_key_create");
    if (raw_create == 0) {
        if (key == 0) {
            return EINVAL;
        }
        int chosen = -1;
        ctb_atomic64_lock(&s_tsd_lock);
        for (int k = 1; k <= CTB_PPC_TSD_SLOTS; k++) {
            if (!s_rhap_key_used[k]) {
                s_rhap_key_used[k] = 1;
                s_rhap_key_dtor[k] = destructor;
                for (int t = 0; t < CTB_RHAP_TSD_MAX_THREADS; t++) {
                    s_rhap_threads[t].vals[k] = 0;
                }
                chosen = k;
                break;
            }
        }
        ctb_atomic64_unlock(&s_tsd_lock);
        if (chosen < 0) {
            return EAGAIN;
        }
        *key = (pthread_key_t)chosen;
        ctb_fast_tsd_mark_key_created(*key);
        return 0;
    }
    if (destructor == 0) {
        int rc0 = CTB_DARWIN_CALL2(int, raw_create, key, 0);
        if (rc0 == 0 && key != 0) {
            ctb_fast_tsd_mark_key_created(*key);
        }
        return rc0;
    }
    int slot = -1;
    ctb_atomic64_lock(&s_tsd_lock);
    for (int i = 0; i < CTB_PPC_TSD_SLOTS; i++) {
        if (!s_tsd_entries[i].in_use) {
            s_tsd_entries[i].in_use = 1;
            s_tsd_entries[i].dtor = destructor;
            slot = i;
            break;
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
    if (slot < 0) {
        return EAGAIN;
    }
    int rc = CTB_DARWIN_CALL2(int, raw_create, key, s_tsd_tramps[slot]);
    ctb_atomic64_lock(&s_tsd_lock);
    if (rc == 0 && key != 0) {
        s_tsd_entries[slot].key = *key;
    } else {
        s_tsd_entries[slot].in_use = 0;
        s_tsd_entries[slot].dtor = 0;
    }
    ctb_atomic64_unlock(&s_tsd_lock);
    if (rc == 0 && key != 0) {
        ctb_fast_tsd_mark_key_created(*key);
    }
    return rc;
}

int pthread_key_delete(pthread_key_t key) {
    static void *volatile s_fn = 0;
    void *raw_del = ctb_ppc_sym(&s_fn, "pthread_key_delete");
    ctb_fast_tsd_mark_key_deleted(key);
    if (raw_del == 0) {
        unsigned long k = (unsigned long)key;
        if (k == 0 || k > CTB_PPC_TSD_SLOTS) {
            return EINVAL;
        }
        ctb_atomic64_lock(&s_tsd_lock);
        s_rhap_key_used[k] = 0;
        s_rhap_key_dtor[k] = 0;
        ctb_atomic64_unlock(&s_tsd_lock);
        return 0;
    }
    ctb_atomic64_lock(&s_tsd_lock);
    for (int i = 0; i < CTB_PPC_TSD_SLOTS; i++) {
        if (s_tsd_entries[i].in_use && s_tsd_entries[i].key == key) {
            s_tsd_entries[i].in_use = 0;
            s_tsd_entries[i].dtor = 0;
            break;
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
    return CTB_DARWIN_CALL1(int, raw_del, key);
}

static void *ctb_raw_tsd_get_slow(pthread_key_t key) {
    static void *volatile s_fn = 0;
    void *raw_get = ctb_ppc_sym(&s_fn, "pthread_getspecific");
    if (raw_get != 0) {
        return CTB_DARWIN_CALL1(void *, raw_get, key);
    }
    unsigned long k = (unsigned long)key;
    if (k == 0 || k > CTB_PPC_TSD_SLOTS) {
        return 0;
    }
    uintptr_t tid = (uintptr_t)pthread_self();
    void *out = 0;
    ctb_atomic64_lock(&s_tsd_lock);
    if (s_rhap_key_used[k]) {
        for (int t = 0; t < CTB_RHAP_TSD_MAX_THREADS; t++) {
            if (s_rhap_threads[t].active && s_rhap_threads[t].tid == tid) {
                out = s_rhap_threads[t].vals[k];
                break;
            }
        }
    }
    ctb_atomic64_unlock(&s_tsd_lock);
    return out;
}

void *pthread_getspecific(pthread_key_t key) {
    uintptr_t sp = (uintptr_t)__builtin_frame_address(0);
    unsigned long k = (unsigned long)key;
    if (__builtin_expect(k < CTB_FAST_TSD_MAX_KEYS, 1)
        && __builtin_expect(
            __atomic_load_n(&s_fast_key_owned[k], __ATOMIC_RELAXED) != 0,
            1
        )) {
        uint32_t mru = __atomic_load_n(&s_fast_mru_slot, __ATOMIC_RELAXED);
        if (mru < CTB_FAST_TSD_MAX_THREADS) {
            uint32_t b = __atomic_load_n(&s_fast_threads[mru].bounds, __ATOMIC_RELAXED);
            uintptr_t low = (uintptr_t)(b & 0xFFFFF000u);
            uintptr_t sz  = ((uintptr_t)(b & 0x00000FFFu)) << 12;
            if (__builtin_expect(sp - low < sz, 1)) {
                return __atomic_load_n(&s_fast_threads[mru].vals[k], __ATOMIC_RELAXED);
            }
        }
        uint32_t lim = __atomic_load_n(&s_fast_slot_limit, __ATOMIC_RELAXED);
        for (uint32_t i = 0; i < lim; i++) {
            uint32_t b = __atomic_load_n(&s_fast_threads[i].bounds, __ATOMIC_RELAXED);
            uintptr_t low = (uintptr_t)(b & 0xFFFFF000u);
            uintptr_t sz  = ((uintptr_t)(b & 0x00000FFFu)) << 12;
            if (sp - low < sz) {
                __atomic_store_n(&s_fast_mru_slot, i, __ATOMIC_RELAXED);
                return __atomic_load_n(&s_fast_threads[i].vals[k], __ATOMIC_RELAXED);
            }
        }
        if (__builtin_expect(
                __atomic_load_n(&s_fast_main_registered, __ATOMIC_RELAXED) == 0
                && sp >= 0xb8000000UL && sp < 0xc0000000UL,
                0
            )) {
            ctb_fast_tsd_try_register_main(sp);
            uint32_t mru2 = __atomic_load_n(&s_fast_mru_slot, __ATOMIC_RELAXED);
            if (mru2 < CTB_FAST_TSD_MAX_THREADS) {
                uint32_t b2 = __atomic_load_n(&s_fast_threads[mru2].bounds, __ATOMIC_RELAXED);
                uintptr_t low2 = (uintptr_t)(b2 & 0xFFFFF000u);
                uintptr_t sz2  = ((uintptr_t)(b2 & 0x00000FFFu)) << 12;
                if (sp - low2 < sz2) {
                    return __atomic_load_n(&s_fast_threads[mru2].vals[k], __ATOMIC_RELAXED);
                }
            }
        }
    }
    return ctb_raw_tsd_get_slow(key);
}

int pthread_setspecific(pthread_key_t key, const void *value) {
    uintptr_t sp = (uintptr_t)__builtin_frame_address(0);
    static void *volatile s_fn = 0;
    void *raw_set = ctb_ppc_sym(&s_fn, "pthread_setspecific");
    int rc = ENOMEM;
    if (raw_set != 0) {
        rc = CTB_DARWIN_CALL2(int, raw_set, key, value);
    } else {
        unsigned long rk = (unsigned long)key;
        if (rk == 0 || rk > CTB_PPC_TSD_SLOTS) {
            return EINVAL;
        }
        uintptr_t tid = (uintptr_t)pthread_self();
        ctb_atomic64_lock(&s_tsd_lock);
        if (!s_rhap_key_used[rk]) {
            rc = EINVAL;
        } else {
            int slot = -1;
            for (int t = 0; t < CTB_RHAP_TSD_MAX_THREADS; t++) {
                if (s_rhap_threads[t].active && s_rhap_threads[t].tid == tid) {
                    slot = t;
                    break;
                }
            }
            if (slot < 0) {
                for (int t = 0; t < CTB_RHAP_TSD_MAX_THREADS; t++) {
                    if (!s_rhap_threads[t].active) {
                        memset(&s_rhap_threads[t], 0, sizeof(s_rhap_threads[t]));
                        s_rhap_threads[t].active = 1;
                        s_rhap_threads[t].tid = tid;
                        slot = t;
                        break;
                    }
                }
            }
            if (slot >= 0) {
                s_rhap_threads[slot].vals[rk] = (void *)(uintptr_t)value;
                rc = 0;
            }
        }
        ctb_atomic64_unlock(&s_tsd_lock);
    }

    unsigned long k = (unsigned long)key;
    if (rc == 0
        && k < CTB_FAST_TSD_MAX_KEYS
        && __atomic_load_n(&s_fast_key_owned[k], __ATOMIC_RELAXED) != 0) {
        if (__atomic_load_n(&s_fast_main_registered, __ATOMIC_RELAXED) == 0
            && sp >= 0xb8000000UL && sp < 0xc0000000UL) {
            ctb_fast_tsd_try_register_main(sp);
        }
        uint32_t lim = __atomic_load_n(&s_fast_slot_limit, __ATOMIC_RELAXED);
        for (uint32_t i = 0; i < lim; i++) {
            uint32_t b = __atomic_load_n(&s_fast_threads[i].bounds, __ATOMIC_RELAXED);
            uintptr_t low = (uintptr_t)(b & 0xFFFFF000u);
            uintptr_t sz  = ((uintptr_t)(b & 0x00000FFFu)) << 12;
            if (sp - low < sz) {
                __atomic_store_n(
                    &s_fast_threads[i].vals[k],
                    (void *)(uintptr_t)value,
                    __ATOMIC_RELAXED
                );
                __atomic_store_n(&s_fast_mru_slot, i, __ATOMIC_RELAXED);
                break;
            }
        }
    }
    return rc;
}

struct ctb_ppc_once_stack {
    void (*fns[16])(void);
    int depth;
};

static volatile uint8_t s_once_key_lock = 0;
static int volatile s_once_key_ready = 0;
static pthread_key_t s_once_tls_key = 0;

static struct ctb_ppc_once_stack *ctb_get_once_stack(void) {
    if (__atomic_load_n(&s_once_key_ready, __ATOMIC_ACQUIRE) == 0) {
        ctb_atomic64_lock(&s_once_key_lock);
        if (s_once_key_ready == 0) {
            static void *volatile s_kcreate = 0;
            void *raw_kc = ctb_ppc_sym(&s_kcreate, "pthread_key_create");
            if (raw_kc != 0
                && CTB_DARWIN_CALL2(int, raw_kc, &s_once_tls_key, 0) == 0) {
                __atomic_store_n(&s_once_key_ready, 1, __ATOMIC_RELEASE);
            }
        }
        ctb_atomic64_unlock(&s_once_key_lock);
    }
    if (s_once_key_ready == 0) {
        return 0;
    }
    struct ctb_ppc_once_stack *st =
        (struct ctb_ppc_once_stack *)pthread_getspecific(s_once_tls_key);
    if (st == 0) {
        st = (struct ctb_ppc_once_stack *)calloc(1, sizeof(*st));
        if (st != 0) {
            (void)pthread_setspecific(s_once_tls_key, st);
        }
    }
    return st;
}

void __ctb_ppc_once_run(void);
void __ctb_ppc_once_run(void) {
    struct ctb_ppc_once_stack *st = ctb_get_once_stack();
    if (st != 0 && st->depth > 0) {
        void (*fn)(void) = st->fns[st->depth - 1];
        if (fn != 0) {
            fn();
        }
    }
}

int pthread_once(pthread_once_t *once_control, void (*init_routine)(void)) {
    static void *volatile s_fn = 0;
    if (once_control == 0 || init_routine == 0) {
        return EINVAL;
    }
    void *raw_once = ctb_ppc_sym(&s_fn, "pthread_once");
    if (raw_once == 0) {
        volatile uint32_t *state = &((volatile uint32_t *)once_control)[1];
        if (__atomic_load_n(state, __ATOMIC_ACQUIRE) == 2u) {
            return 0;
        }
        uint32_t exp = 0u;
        if (__atomic_compare_exchange_n(
                state, &exp, 1u, 0, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)) {
            init_routine();
            __atomic_store_n(state, 2u, __ATOMIC_RELEASE);
            return 0;
        }
        while (__atomic_load_n(state, __ATOMIC_ACQUIRE) != 2u) {
            (void)sched_yield();
        }
        return 0;
    }
    struct ctb_ppc_once_stack *st = ctb_get_once_stack();
    if (st == 0 || st->depth >= 16) {
        return ENOMEM;
    }
    st->fns[st->depth++] = init_routine;
    int rc = CTB_DARWIN_CALL2(
        int, raw_once, once_control, __ctb_ppc_once_trampoline
    );
    st->depth--;
    return rc;
}

#define CTB_MAX_ATFORK 64
struct ctb_atfork_entry {
    void (*prepare)(void);
    void (*parent)(void);
    void (*child)(void);
};
static volatile uint8_t s_atfork_lock = 0;
static int s_atfork_registered = 0;
static size_t s_atfork_count = 0;
static struct ctb_atfork_entry s_atfork_list[CTB_MAX_ATFORK];

void __ctb_ppc_atfork_prepare_run(void);
void __ctb_ppc_atfork_parent_run(void);
void __ctb_ppc_atfork_child_run(void);

void __ctb_ppc_atfork_prepare_run(void) {
    /* POSIX: prepare handlers run in reverse order of registration. */
    size_t n = __atomic_load_n(&s_atfork_count, __ATOMIC_ACQUIRE);
    while (n > 0) {
        n--;
        void (*fn)(void) = s_atfork_list[n].prepare;
        if (fn != 0) {
            fn();
        }
    }
}

void __ctb_ppc_atfork_parent_run(void) {
    size_t n = __atomic_load_n(&s_atfork_count, __ATOMIC_ACQUIRE);
    for (size_t i = 0; i < n; i++) {
        void (*fn)(void) = s_atfork_list[i].parent;
        if (fn != 0) {
            fn();
        }
    }
}

void __ctb_ppc_atfork_child_run(void) {
    size_t n = __atomic_load_n(&s_atfork_count, __ATOMIC_ACQUIRE);
    for (size_t i = 0; i < n; i++) {
        void (*fn)(void) = s_atfork_list[i].child;
        if (fn != 0) {
            fn();
        }
    }
}

int pthread_atfork(
    void (*prepare)(void),
    void (*parent)(void),
    void (*child)(void)
) {
    static void *volatile s_fn = 0;
    void *raw_atfork = ctb_ppc_sym(&s_fn, "pthread_atfork");
    if (raw_atfork == 0) {
        /* Darwin 7 (Mac OS X 10.3 Panther) has no pthread_atfork(); returning
         * 0 allows rand/OpenSSL reseeding hooks to initialize cleanly. */
        return 0;
    }
    ctb_atomic64_lock(&s_atfork_lock);
    if (s_atfork_count >= CTB_MAX_ATFORK) {
        ctb_atomic64_unlock(&s_atfork_lock);
        return ENOMEM;
    }
    int need_hook = !s_atfork_registered;
    if (need_hook) {
        s_atfork_registered = 1;
    }
    size_t idx = s_atfork_count;
    s_atfork_list[idx].prepare = prepare;
    s_atfork_list[idx].parent = parent;
    s_atfork_list[idx].child = child;
    __atomic_store_n(&s_atfork_count, idx + 1, __ATOMIC_RELEASE);
    ctb_atomic64_unlock(&s_atfork_lock);

    if (need_hook) {
        int rc = CTB_DARWIN_CALL3(
            int,
            raw_atfork,
            __ctb_ppc_atfork_prepare_trampoline,
            __ctb_ppc_atfork_parent_trampoline,
            __ctb_ppc_atfork_child_trampoline
        );
        if (rc != 0) {
            return rc;
        }
    }
    return 0;
}

struct ctb_cxa_atexit_node {
    void (*func)(void *);
    void *arg;
};

void __ctb_ppc_cxa_atexit_run(void *raw_node);
void __ctb_ppc_cxa_atexit_run(void *raw_node) {
    struct ctb_cxa_atexit_node *node = (struct ctb_cxa_atexit_node *)raw_node;
    if (node != 0) {
        void (*fn)(void *) = node->func;
        void *arg = node->arg;
        free(node);
        if (fn != 0) {
            fn(arg);
        }
    }
}

int __cxa_atexit(void (*func)(void *), void *arg, void *dso_handle);
int __cxa_atexit(void (*func)(void *), void *arg, void *dso_handle) {
    static void *volatile s_fn = 0;
    void *raw_cxa = ctb_ppc_sym(&s_fn, "__cxa_atexit");
    if (raw_cxa == 0 || func == 0) {
        return -1;
    }
    struct ctb_cxa_atexit_node *node = (struct ctb_cxa_atexit_node *)malloc(
        sizeof(struct ctb_cxa_atexit_node)
    );
    if (node == 0) {
        return -1;
    }
    node->func = func;
    node->arg = arg;
    int rc = CTB_DARWIN_CALL3(
        int, raw_cxa, __ctb_ppc_cxa_atexit_trampoline, node, dso_handle
    );
    if (rc != 0) {
        free(node);
    }
    return rc;
}

static void ctb_atexit_adapter(void *raw_fn) {
    void (*fn)(void) = (void (*)(void))(uintptr_t)raw_fn;
    if (fn != 0) {
        fn();
    }
}

int atexit(void (*func)(void)) {
    return __cxa_atexit(ctb_atexit_adapter, (void *)(uintptr_t)func, 0);
}

#define CTB_DARWIN_NSIG 32
struct ctb_sig_slot {
    volatile uintptr_t handler;
    volatile int       is_siginfo;
};
static volatile uint8_t s_sig_lock = 0;
static volatile int s_kernel_lacks_sa_siginfo = -1;
static struct ctb_sig_slot s_sig_slots[CTB_DARWIN_NSIG];

void __ctb_ppc_signal_run(int sig, siginfo_t *info, void *uctx);
void __ctb_ppc_signal_run(int sig, siginfo_t *info, void *uctx) {
    if (sig <= 0 || sig >= CTB_DARWIN_NSIG) {
        return;
    }
    uintptr_t h = __atomic_load_n(&s_sig_slots[sig].handler, __ATOMIC_ACQUIRE);
    int is_si = __atomic_load_n(&s_sig_slots[sig].is_siginfo, __ATOMIC_ACQUIRE);
    if (h == 0 || h == 1 || h == (uintptr_t)-1) {
        return;
    }
    if (is_si) {
        siginfo_t fallback_info;
        int lacks_si = __atomic_load_n(
            &s_kernel_lacks_sa_siginfo, __ATOMIC_RELAXED
        );
        if (lacks_si > 0 || (uintptr_t)info < 4096u) {
            /*
             * Rhapsody 5.3 (Mac OS X Server 1.0) predates POSIX SA_SIGINFO and
             * invokes 4.4BSD `(int sig, int code, struct sigcontext *)` where
             * `r4` (`info`) is 0 (NULL) for software signals, a small fault
             * subcode for traps, or the faulting virtual address (`DAR`, often
             * `>= 4096`) for hardware `SIGBUS`/`SIGSEGV` faults. Synthesize a
             * stack-allocated zeroed `siginfo_t` so Rust's stack-overflow
             * handler and `signal-hook-registry` / `tokio::signal` never
             * dereference `r4` as a `siginfo_t *`.
             */
            memset(&fallback_info, 0, sizeof(fallback_info));
            fallback_info.si_signo = sig;
            if (sig == SIGBUS || sig == SIGSEGV) {
                fallback_info.si_addr = (void *)info;
            } else {
                fallback_info.si_code = (int)(uintptr_t)info;
            }
            info = &fallback_info;
        }
        typedef void (*sa_fn_t)(int, siginfo_t *, void *);
        ((sa_fn_t)h)(sig, info, uctx);
    } else {
        typedef void (*sig_fn_t)(int);
        ((sig_fn_t)h)(sig);
    }
}

int sigaction(int sig, const struct sigaction *act, struct sigaction *oact) {
    static void *volatile s_fn = 0;
    void *raw_sa = ctb_ppc_sym(&s_fn, "sigaction");
    if (raw_sa == 0) {
        errno = ENOSYS;
        return -1;
    }
    if (sig <= 0 || sig >= CTB_DARWIN_NSIG) {
        errno = EINVAL;
        return -1;
    }
    if (__atomic_load_n(&s_kernel_lacks_sa_siginfo, __ATOMIC_RELAXED) < 0) {
        static void *volatile s_pt_self = 0;
        int lacks_si = (ctb_ppc_sym(&s_pt_self, "pthread_self") == 0) ? 1 : 0;
        __atomic_store_n(
            &s_kernel_lacks_sa_siginfo, lacks_si, __ATOMIC_RELEASE
        );
    }

    struct sigaction wrapped;
    const struct sigaction *pass_act = act;
    uintptr_t new_h = 0;
    int new_si = 0;
    int have_new = (act != 0);

    if (act != 0) {
        wrapped = *act;
        new_h = (uintptr_t)act->sa_handler;
        new_si = (act->sa_flags & SA_SIGINFO) != 0;
        if (new_h != (uintptr_t)SIG_DFL && new_h != (uintptr_t)SIG_IGN) {
            wrapped.sa_sigaction = __ctb_ppc_signal_trampoline;
        }
        pass_act = &wrapped;
    }

    struct sigaction raw_old;
    memset(&raw_old, 0, sizeof(raw_old));
    int rc = CTB_DARWIN_CALL3(
        int, raw_sa, sig, pass_act, (oact != 0) ? &raw_old : 0
    );
    if (rc != 0) {
        return rc;
    }

    ctb_atomic64_lock(&s_sig_lock);
    uintptr_t prev_h = __atomic_load_n(&s_sig_slots[sig].handler, __ATOMIC_RELAXED);
    if (have_new) {
        __atomic_store_n(&s_sig_slots[sig].is_siginfo, new_si, __ATOMIC_RELEASE);
        __atomic_store_n(&s_sig_slots[sig].handler, new_h, __ATOMIC_RELEASE);
    }
    ctb_atomic64_unlock(&s_sig_lock);

    if (oact != 0) {
        *oact = raw_old;
        if ((uintptr_t)raw_old.sa_sigaction
            == (uintptr_t)__ctb_ppc_signal_trampoline) {
            oact->sa_handler = (void (*)(int))prev_h;
        }
    }
    return 0;
}

void (*signal(int sig, void (*func)(int)))(int) {
    struct sigaction act;
    struct sigaction oact;
    memset(&act, 0, sizeof(act));
    act.sa_handler = func;
    act.sa_flags = SA_RESTART;
    if (sigaction(sig, &act, &oact) != 0) {
        return SIG_ERR;
    }
    return oact.sa_handler;
}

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
