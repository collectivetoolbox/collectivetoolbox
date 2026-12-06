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
 * Progressive-enhancement PowerPC compatibility shims for Mac OS X Server 1.0
 * (Rhapsody 5.3, 1999) and Mac OS X 10.0 Public Beta (Darwin 1.2, 2000).
 *
 * Every entry point probes the running OS's native `System.framework` or
 * owning framework first via `dlsym` / `NSLookupAndBindSymbol`, delegating
 * directly to the native PowerOpen implementation whenever present (e.g. on
 * Mac OS X 10.3 Panther, 10.4 Tiger, and 10.5 Leopard), and falling back only
 * on older releases where the symbol or framework did not yet exist.
 */

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)

#include <errno.h>
#include <math.h>
#include <pthread.h>
#include <signal.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/select.h>
#include <sys/time.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>

#include "ppc_darwin_abi.h"

#define CTB_RHAP_RTLD_LAZY  0x1
#define CTB_RHAP_RTLD_LOCAL 0x4
#define CTB_RHAP_SENTINEL   ((void *)(uintptr_t)1)

extern void *dlopen(const char *path, int mode);
extern void *dlsym(void *handle, const char *symbol);
extern int NSIsSymbolNameDefined(const char *symbolName);
extern void *NSLookupAndBindSymbol(const char *symbolName);
extern void *NSAddressOfSymbol(void *symbol);

static void *ctb_rhap_ns_lookup(const char *macho_sym) {
    if (macho_sym == 0 || !NSIsSymbolNameDefined(macho_sym)) {
        return 0;
    }
    void *nsym = NSLookupAndBindSymbol(macho_sym);
    if (nsym == 0) {
        return 0;
    }
    return NSAddressOfSymbol(nsym);
}

static void *ctb_rhap_open_cached(void *volatile *slot, const char *path) {
    void *h = __atomic_load_n(slot, __ATOMIC_RELAXED);
    if (h == 0) {
        h = dlopen(path, CTB_RHAP_RTLD_LAZY | CTB_RHAP_RTLD_LOCAL);
        if (h == 0) {
            h = CTB_RHAP_SENTINEL;
        }
        __atomic_store_n(slot, h, __ATOMIC_RELEASE);
    }
    return (h == CTB_RHAP_SENTINEL) ? 0 : h;
}

static void *ctb_rhap_libsystem_handle(void) {
    static void *volatile s_h1 = 0;
    void *h = ctb_rhap_open_cached(&s_h1, "/usr/lib/libSystem.B.dylib");
    if (h == 0) {
        static void *volatile s_h2 = 0;
        h = ctb_rhap_open_cached(
            &s_h2,
            "/System/Library/Frameworks/System.framework/Versions/B/System"
        );
    }
    return h;
}

static void *ctb_rhap_sys_sym(void *volatile *cache, const char *name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_RELAXED);
    if (fn == 0) {
        void *h = ctb_rhap_libsystem_handle();
        fn = (h != 0) ? dlsym(h, name) : 0;
        if (fn == 0) {
            fn = dlsym((void *)(intptr_t)-2, name);
        }
        if (fn == 0) {
            fn = CTB_RHAP_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_RHAP_SENTINEL) ? 0 : fn;
}

static void *ctb_rhap_fw_sym(
    void *volatile *fw_slot,
    const char *fw_path,
    void *volatile *cache,
    const char *name
) {
    void *fn = __atomic_load_n(cache, __ATOMIC_RELAXED);
    if (fn == 0) {
        void *h = ctb_rhap_open_cached(fw_slot, fw_path);
        fn = (h != 0) ? dlsym(h, name) : 0;
        if (fn == 0) {
            fn = dlsym((void *)(intptr_t)-2, name);
        }
        if (fn == 0) {
            fn = CTB_RHAP_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_RHAP_SENTINEL) ? 0 : fn;
}

static void *volatile s_rhap_cf_handle = 0;
static void *volatile s_rhap_sc_handle = 0;
static void *volatile s_rhap_sec_handle = 0;
static void *volatile s_rhap_iokit_handle = 0;

/* ========================================================================== *
 * 1. `___error` (`errno`), `sched_yield`, `nanosleep`, `pread`, `pwrite`     *
 * ========================================================================== */

int *__error(void) {
    typedef int *(*fn_t)(void);
    static void *volatile s_native = 0;
    static int *volatile s_rhap_errno = 0;
    static int s_boot_errno = 0;

    void *fn = __atomic_load_n(&s_native, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        fn = ctb_rhap_ns_lookup("___error");
        if (fn == 0) {
            int *pe = (int *)ctb_rhap_ns_lookup("_errno");
            if (pe != 0) {
                __atomic_store_n(&s_rhap_errno, pe, __ATOMIC_RELEASE);
            }
            fn = CTB_RHAP_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_RHAP_SENTINEL) {
        return CTB_DARWIN_CALL0(int *, (fn_t)fn);
    }
    int *pe = __atomic_load_n(&s_rhap_errno, __ATOMIC_ACQUIRE);
    return (pe != 0) ? pe : &s_boot_errno;
}

int sched_yield(void);
int sched_yield(void) {
    static void *volatile s_fn = 0;
    static void *volatile s_cyield = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "sched_yield");
    if (native != 0) {
        return CTB_DARWIN_CALL0(int, native);
    }
    void *cy = ctb_rhap_sys_sym(&s_cyield, "cthread_yield");
    if (cy != 0) {
        CTB_DARWIN_CALL0_VOID(cy);
    }
    return 0;
}

int nanosleep(const struct timespec *req, struct timespec *rem) {
    static void *volatile s_fn = 0;
    static void *volatile s_sel = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "nanosleep");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, req, rem);
    }
    if (req == 0 || req->tv_sec < 0 || req->tv_nsec < 0 || req->tv_nsec >= 1000000000L) {
        errno = EINVAL;
        return -1;
    }
    void *sel = ctb_rhap_sys_sym(&s_sel, "select");
    if (sel == 0) {
        errno = ENOSYS;
        return -1;
    }
    struct timeval tv;
    tv.tv_sec = req->tv_sec;
    tv.tv_usec = (suseconds_t)((req->tv_nsec + 999L) / 1000L);
    if (tv.tv_usec >= 1000000) {
        tv.tv_sec += 1;
        tv.tv_usec -= 1000000;
    }
    int rc = CTB_DARWIN_CALL5(int, sel, 0, 0, 0, 0, &tv);
    if (rc == 0 && rem != 0) {
        rem->tv_sec = 0;
        rem->tv_nsec = 0;
    }
    return (rc < 0) ? -1 : 0;
}

static volatile uint8_t s_pread_locks[32];

static inline void ctb_pread_lock(int fd) {
    volatile uint8_t *lk = &s_pread_locks[((unsigned int)fd) & 31u];
    while (__atomic_test_and_set(lk, __ATOMIC_ACQUIRE)) {}
}

static inline void ctb_pread_unlock(int fd) {
    volatile uint8_t *lk = &s_pread_locks[((unsigned int)fd) & 31u];
    __atomic_clear(lk, __ATOMIC_RELEASE);
}

ssize_t pread(int fd, void *buf, size_t nbyte, off_t offset) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pread");
    if (native != 0) {
        uint64_t uoff = (uint64_t)offset;
        return (ssize_t)ctb_darwin_call5(
            native,
            (uintptr_t)fd,
            (uintptr_t)buf,
            (uintptr_t)nbyte,
            (uintptr_t)(uoff >> 32),
            (uintptr_t)uoff
        );
    }
    if (offset < 0) {
        errno = EINVAL;
        return -1;
    }
    ctb_pread_lock(fd);
    off_t saved_off = lseek(fd, 0, SEEK_CUR);
    if (saved_off < 0) {
        ctb_pread_unlock(fd);
        return -1;
    }
    if (lseek(fd, offset, SEEK_SET) < 0) {
        int err = errno;
        (void)lseek(fd, saved_off, SEEK_SET);
        ctb_pread_unlock(fd);
        errno = err;
        return -1;
    }
    ssize_t n = read(fd, buf, nbyte);
    int err = errno;
    (void)lseek(fd, saved_off, SEEK_SET);
    ctb_pread_unlock(fd);
    errno = err;
    return n;
}

ssize_t pwrite(int fd, const void *buf, size_t nbyte, off_t offset) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pwrite");
    if (native != 0) {
        uint64_t uoff = (uint64_t)offset;
        return (ssize_t)ctb_darwin_call5(
            native,
            (uintptr_t)fd,
            (uintptr_t)buf,
            (uintptr_t)nbyte,
            (uintptr_t)(uoff >> 32),
            (uintptr_t)uoff
        );
    }
    if (offset < 0) {
        errno = EINVAL;
        return -1;
    }
    ctb_pread_lock(fd);
    off_t saved_off = lseek(fd, 0, SEEK_CUR);
    if (saved_off < 0) {
        ctb_pread_unlock(fd);
        return -1;
    }
    if (lseek(fd, offset, SEEK_SET) < 0) {
        int err = errno;
        (void)lseek(fd, saved_off, SEEK_SET);
        ctb_pread_unlock(fd);
        errno = err;
        return -1;
    }
    ssize_t n = write(fd, buf, nbyte);
    int err = errno;
    (void)lseek(fd, saved_off, SEEK_SET);
    ctb_pread_unlock(fd);
    errno = err;
    return n;
}

/* ========================================================================== *
 * 2. C99 Floating-Point Math (`trunc`, `round`, `log2`)                      *
 * ========================================================================== */

double trunc(double x) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "trunc");
    if (native != 0) {
        return ctb_darwin_call_f64_1(native, x);
    }
    union {
        double   d;
        uint64_t u;
    } b;
    b.d = x;
    int exp = (int)((b.u >> 52) & 0x7ffu) - 1023;
    if (exp < 0) {
        b.u &= 0x8000000000000000ULL;
        return b.d;
    }
    if (exp >= 52) {
        return x;
    }
    uint64_t mask = (1ULL << (52 - exp)) - 1ULL;
    b.u &= ~mask;
    return b.d;
}

float truncf(float x) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "truncf");
    if (native != 0) {
        return ctb_darwin_call_f32_1(native, x);
    }
    return (float)trunc((double)x);
}

double round(double x) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "round");
    if (native != 0) {
        return ctb_darwin_call_f64_1(native, x);
    }
    if (x != x) {
        return x;
    }
    double t = trunc(x);
    double diff = x - t;
    if (diff >= 0.5) {
        return t + 1.0;
    }
    if (diff <= -0.5) {
        return t - 1.0;
    }
    return t;
}

float roundf(float x) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "roundf");
    if (native != 0) {
        return ctb_darwin_call_f32_1(native, x);
    }
    return (float)round((double)x);
}

double log2(double x) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "log2");
    if (native != 0) {
        return ctb_darwin_call_f64_1(native, x);
    }
    return log(x) * 1.44269504088896340736;
}

float log2f(float x) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "log2f");
    if (native != 0) {
        return ctb_darwin_call_f32_1(native, x);
    }
    return (float)log2((double)x);
}

/* ========================================================================== *
 * 3. Rhapsody 5.3 POSIX `pthread_*` Over Mach `cthreads`                     *
 * ========================================================================== */

pthread_t pthread_self(void) {
    static void *volatile s_fn = 0;
    static void *volatile s_ts = 0;
    static void *volatile s_mts = 0;
    static void *volatile s_cs = 0;
    static void *volatile s_ur = 0;

    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_self");
    if (native != 0) {
        return CTB_DARWIN_CALL0(pthread_t, native);
    }
    void *ts = ctb_rhap_sys_sym(&s_ts, "thread_self");
    if (ts != 0) {
        uintptr_t id = CTB_DARWIN_CALL0(uintptr_t, ts);
        if (id != 0u) {
            return (pthread_t)id;
        }
    }
    void *mts = ctb_rhap_sys_sym(&s_mts, "mach_thread_self");
    if (mts != 0) {
        uintptr_t id = CTB_DARWIN_CALL0(uintptr_t, mts);
        if (id != 0u) {
            return (pthread_t)id;
        }
    }
    void *cs = ctb_rhap_sys_sym(&s_cs, "cthread_self");
    if (cs != 0) {
        uintptr_t id = CTB_DARWIN_CALL0(uintptr_t, cs);
        if (id != 0u) {
            return (pthread_t)id;
        }
    }
    void *ur = ctb_rhap_sys_sym(&s_ur, "ur_cthread_self");
    if (ur != 0) {
        uintptr_t id = CTB_DARWIN_CALL0(uintptr_t, ur);
        if (id != 0u) {
            return (pthread_t)id;
        }
    }
    volatile uintptr_t sp_probe = 0;
    return (pthread_t)(((uintptr_t)&sp_probe >> 19) | 1u);
}

unsigned int pthread_mach_thread_np(pthread_t thread);
unsigned int pthread_mach_thread_np(pthread_t thread) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mach_thread_np");
    if (native != 0) {
        return CTB_DARWIN_CALL1(unsigned int, native, thread);
    }
    return (unsigned int)(uintptr_t)thread;
}

int pthread_join(pthread_t thread, void **value_ptr) {
    static void *volatile s_fn = 0;
    static void *volatile s_cj = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_join");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, thread, value_ptr);
    }
    void *cj = ctb_rhap_sys_sym(&s_cj, "cthread_join");
    if (cj == 0) {
        return ENOSYS;
    }
    void *res = CTB_DARWIN_CALL1(void *, cj, thread);
    if (value_ptr != 0) {
        *value_ptr = res;
    }
    return 0;
}

int pthread_detach(pthread_t thread) {
    static void *volatile s_fn = 0;
    static void *volatile s_cd = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_detach");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, thread);
    }
    void *cd = ctb_rhap_sys_sym(&s_cd, "cthread_detach");
    if (cd != 0) {
        CTB_DARWIN_CALL1_VOID(cd, thread);
    }
    return 0;
}

int pthread_attr_init(pthread_attr_t *attr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_attr_init");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, attr);
    }
    if (attr != 0) {
        memset(attr, 0, sizeof(*attr));
    }
    return 0;
}

int pthread_attr_destroy(pthread_attr_t *attr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_attr_destroy");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, attr);
    }
    return 0;
}

int pthread_attr_setstacksize(pthread_attr_t *attr, size_t stacksize) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_attr_setstacksize");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, attr, stacksize);
    }
    return 0;
}

size_t pthread_get_stacksize_np(pthread_t thread);
size_t pthread_get_stacksize_np(pthread_t thread) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_get_stacksize_np");
    if (native != 0) {
        return CTB_DARWIN_CALL1(size_t, native, thread);
    }
    return 0x80000u; /* 512 KiB Rhapsody cthread default stack */
}

void *pthread_get_stackaddr_np(pthread_t thread);
void *pthread_get_stackaddr_np(pthread_t thread) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_get_stackaddr_np");
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, thread);
    }
    volatile uintptr_t sp_probe = 0;
    uintptr_t top = ((uintptr_t)&sp_probe + 0xffffu) & ~(uintptr_t)0xffffu;
    return (void *)top;
}

int pthread_mutexattr_init(pthread_mutexattr_t *attr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutexattr_init");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, attr);
    }
    if (attr != 0) {
        memset(attr, 0, sizeof(*attr));
    }
    return 0;
}

int pthread_mutexattr_destroy(pthread_mutexattr_t *attr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutexattr_destroy");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, attr);
    }
    return 0;
}

/*
 * Fallback layout inside 44-byte `pthread_mutex_t` (`w = (uint32_t *)mutex`):
 *   `w[0]`: signature (`0x32AAABA2` = `PTHREAD_RECURSIVE_MUTEX_INITIALIZER`)
 *   `w[1]`: lock state (`0` = unlocked, `1` = locked)
 *   `w[2]`: owner thread ID
 *   `w[3]`: extra recursion depth
 *   `w[4]`: `1` if recursive (`PTHREAD_MUTEX_RECURSIVE == 2`)
 */
#define CTB_PTHREAD_RECURSIVE_SIG 0x32AAABA2u

int pthread_mutex_init(
    pthread_mutex_t *mutex,
    const pthread_mutexattr_t *attr
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutex_init");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, mutex, attr);
    }
    if (mutex == 0) {
        return EINVAL;
    }
    uint32_t *w = (uint32_t *)mutex;
    w[0] = 0x32AAABA7u;
    w[1] = 0u;
    w[2] = 0u;
    w[3] = 0u;
    w[4] = (attr != 0 && ((const uint32_t *)attr)[1] == 2u) ? 1u : 0u;
    return 0;
}

int pthread_mutex_destroy(pthread_mutex_t *mutex) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutex_destroy");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, mutex);
    }
    if (mutex == 0) {
        return EINVAL;
    }
    volatile uint32_t *w = (volatile uint32_t *)mutex;
    w[1] = 0u;
    w[2] = 0u;
    w[3] = 0u;
    return 0;
}

int pthread_mutex_lock(pthread_mutex_t *mutex) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutex_lock");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, mutex);
    }
    if (mutex == 0) {
        return EINVAL;
    }
    volatile uint32_t *w = (volatile uint32_t *)mutex;
    int is_rec = (w[4] != 0u) || (w[0] == CTB_PTHREAD_RECURSIVE_SIG);
    uint32_t me = (uint32_t)(uintptr_t)pthread_self();
    if (is_rec
        && __atomic_load_n(&w[1], __ATOMIC_ACQUIRE) == 1u
        && __atomic_load_n(&w[2], __ATOMIC_RELAXED) == me) {
        w[3] = w[3] + 1u;
        return 0;
    }
    unsigned int spins = 0;
    for (;;) {
        uint32_t exp = 0u;
        if (__atomic_compare_exchange_n(
                &w[1], &exp, 1u, 0, __ATOMIC_ACQUIRE, __ATOMIC_RELAXED)) {
            __atomic_store_n(&w[2], me, __ATOMIC_RELAXED);
            w[3] = 0u;
            return 0;
        }
        spins++;
        if ((spins & 63u) == 0u) {
            (void)sched_yield();
        }
    }
}

int pthread_mutex_trylock(pthread_mutex_t *mutex) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutex_trylock");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, mutex);
    }
    if (mutex == 0) {
        return EINVAL;
    }
    volatile uint32_t *w = (volatile uint32_t *)mutex;
    int is_rec = (w[4] != 0u) || (w[0] == CTB_PTHREAD_RECURSIVE_SIG);
    uint32_t me = (uint32_t)(uintptr_t)pthread_self();
    if (is_rec
        && __atomic_load_n(&w[1], __ATOMIC_ACQUIRE) == 1u
        && __atomic_load_n(&w[2], __ATOMIC_RELAXED) == me) {
        w[3] = w[3] + 1u;
        return 0;
    }
    uint32_t exp = 0u;
    if (__atomic_compare_exchange_n(
            &w[1], &exp, 1u, 0, __ATOMIC_ACQUIRE, __ATOMIC_RELAXED)) {
        __atomic_store_n(&w[2], me, __ATOMIC_RELAXED);
        w[3] = 0u;
        return 0;
    }
    return EBUSY;
}

int pthread_mutex_unlock(pthread_mutex_t *mutex) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_mutex_unlock");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, mutex);
    }
    if (mutex == 0) {
        return EINVAL;
    }
    volatile uint32_t *w = (volatile uint32_t *)mutex;
    int is_rec = (w[4] != 0u) || (w[0] == CTB_PTHREAD_RECURSIVE_SIG);
    uint32_t me = (uint32_t)(uintptr_t)pthread_self();
    if (is_rec && w[2] == me && w[3] > 0u) {
        w[3] = w[3] - 1u;
        return 0;
    }
    __atomic_store_n(&w[2], 0u, __ATOMIC_RELAXED);
    __atomic_store_n(&w[1], 0u, __ATOMIC_RELEASE);
    return 0;
}

int pthread_cond_init(pthread_cond_t *cond, const pthread_condattr_t *attr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_init");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, cond, attr);
    }
    if (cond == 0) {
        return EINVAL;
    }
    volatile uint32_t *w = (volatile uint32_t *)cond;
    w[1] = 0u;
    return 0;
}

int pthread_cond_destroy(pthread_cond_t *cond) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_destroy");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, cond);
    }
    return (cond != 0) ? 0 : EINVAL;
}

int pthread_cond_signal(pthread_cond_t *cond) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_signal");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, cond);
    }
    if (cond == 0) {
        return EINVAL;
    }
    volatile uint32_t *seq = &((volatile uint32_t *)cond)[1];
    (void)__atomic_add_fetch(seq, 1u, __ATOMIC_RELEASE);
    return 0;
}

int pthread_cond_broadcast(pthread_cond_t *cond) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_broadcast");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, cond);
    }
    if (cond == 0) {
        return EINVAL;
    }
    volatile uint32_t *seq = &((volatile uint32_t *)cond)[1];
    (void)__atomic_add_fetch(seq, 1u, __ATOMIC_RELEASE);
    return 0;
}

int pthread_cond_wait(pthread_cond_t *cond, pthread_mutex_t *mutex) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_wait");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, cond, mutex);
    }
    if (cond == 0 || mutex == 0) {
        return EINVAL;
    }
    volatile uint32_t *seq = &((volatile uint32_t *)cond)[1];
    uint32_t start_seq = __atomic_load_n(seq, __ATOMIC_ACQUIRE);
    (void)pthread_mutex_unlock(mutex);
    unsigned int spins = 0;
    while (__atomic_load_n(seq, __ATOMIC_ACQUIRE) == start_seq) {
        spins++;
        if (spins < 64u) {
            (void)sched_yield();
        } else {
            struct timespec ts = { 0, 1000000L }; /* 1 ms */
            (void)nanosleep(&ts, 0);
        }
    }
    (void)pthread_mutex_lock(mutex);
    return 0;
}

int pthread_cond_timedwait(
    pthread_cond_t *cond,
    pthread_mutex_t *mutex,
    const struct timespec *abstime
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_timedwait");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, cond, mutex, abstime);
    }
    if (cond == 0 || mutex == 0 || abstime == 0) {
        return EINVAL;
    }
    volatile uint32_t *seq = &((volatile uint32_t *)cond)[1];
    uint32_t start_seq = __atomic_load_n(seq, __ATOMIC_ACQUIRE);
    (void)pthread_mutex_unlock(mutex);
    int rc = 0;
    unsigned int spins = 0;
    while (__atomic_load_n(seq, __ATOMIC_ACQUIRE) == start_seq) {
        struct timeval now;
        (void)gettimeofday(&now, 0);
        if (now.tv_sec > abstime->tv_sec
            || (now.tv_sec == abstime->tv_sec
                && (long)now.tv_usec * 1000L >= abstime->tv_nsec)) {
            rc = ETIMEDOUT;
            break;
        }
        spins++;
        if (spins < 32u) {
            (void)sched_yield();
        } else {
            struct timespec ts = { 0, 1000000L };
            (void)nanosleep(&ts, 0);
        }
    }
    (void)pthread_mutex_lock(mutex);
    return rc;
}

int pthread_cond_timedwait_relative_np(
    pthread_cond_t *cond,
    pthread_mutex_t *mutex,
    const struct timespec *reltime
);
int pthread_cond_timedwait_relative_np(
    pthread_cond_t *cond,
    pthread_mutex_t *mutex,
    const struct timespec *reltime
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_cond_timedwait_relative_np");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, cond, mutex, reltime);
    }
    if (cond == 0 || mutex == 0 || reltime == 0) {
        return EINVAL;
    }
    struct timeval now;
    (void)gettimeofday(&now, 0);
    struct timespec absts;
    absts.tv_sec = now.tv_sec + reltime->tv_sec;
    absts.tv_nsec = (long)now.tv_usec * 1000L + reltime->tv_nsec;
    if (absts.tv_nsec >= 1000000000L) {
        absts.tv_sec += 1;
        absts.tv_nsec -= 1000000000L;
    }
    return pthread_cond_timedwait(cond, mutex, &absts);
}

int pthread_rwlock_init(
    pthread_rwlock_t *rwlock,
    const pthread_rwlockattr_t *attr
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_rwlock_init");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, rwlock, attr);
    }
    return (rwlock != 0) ? 0 : EINVAL;
}

int pthread_rwlock_destroy(pthread_rwlock_t *rwlock) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "pthread_rwlock_destroy");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, rwlock);
    }
    return (rwlock != 0) ? 0 : EINVAL;
}

/* ========================================================================== *
 * 4. Mach VM (`mmap`/`mprotect`/`munmap`) & BSD/Network Fallbacks            *
 * ========================================================================== */

static unsigned int ctb_rhap_task_self(void) {
    static void *volatile s_fn_mts = 0;
    static void *volatile s_fn_ts = 0;
    void *fn = ctb_rhap_sys_sym(&s_fn_mts, "mach_task_self");
    if (fn != 0) {
        return CTB_DARWIN_CALL0(unsigned int, fn);
    }
    const unsigned int *p_mts =
        (const unsigned int *)ctb_rhap_ns_lookup("_mach_task_self_");
    if (p_mts != 0 && *p_mts != 0u) {
        return *p_mts;
    }
    fn = ctb_rhap_sys_sym(&s_fn_ts, "task_self");
    if (fn != 0) {
        return CTB_DARWIN_CALL0(unsigned int, fn);
    }
    const unsigned int *p_ts =
        (const unsigned int *)ctb_rhap_ns_lookup("_task_self_");
    if (p_ts != 0 && *p_ts != 0u) {
        return *p_ts;
    }
    return 0u;
}

int mprotect(void *addr, size_t len, int prot) {
    static void *volatile s_fn = 0;
    static void *volatile s_vmp = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "mprotect");
    if (native != 0) {
        int rc = CTB_DARWIN_CALL3(int, native, addr, len, prot);
        if (rc == 0) {
            return 0;
        }
    }
    /*
     * Rhapsody 5.3's BSD `mprotect` rejects Mach `vm_allocate`/stack pages
     * with `EINVAL`; fall back to Mach `vm_protect(task, addr, len, FALSE, prot)`.
     */
    unsigned int task = ctb_rhap_task_self();
    void *vmp = ctb_rhap_sys_sym(&s_vmp, "vm_protect");
    if (task != 0u && vmp != 0) {
        int kr = (int)ctb_darwin_call5(
            vmp,
            (uintptr_t)task,
            (uintptr_t)addr,
            (uintptr_t)len,
            0u,
            (uintptr_t)(prot & 7)
        );
        if (kr == 0) {
            errno = 0;
            return 0;
        }
    }
    if (native == 0) {
        errno = ENOSYS;
    }
    return -1;
}

int munmap(void *addr, size_t len) {
    static void *volatile s_fn = 0;
    static void *volatile s_vmd = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "munmap");
    if (native != 0) {
        int rc = CTB_DARWIN_CALL2(int, native, addr, len);
        if (rc == 0) {
            return 0;
        }
    }
    unsigned int task = ctb_rhap_task_self();
    void *vmd = ctb_rhap_sys_sym(&s_vmd, "vm_deallocate");
    if (task != 0u && vmd != 0) {
        int kr = CTB_DARWIN_CALL3(int, vmd, task, addr, len);
        if (kr == 0) {
            errno = 0;
            return 0;
        }
    }
    if (native == 0) {
        errno = ENOSYS;
    }
    return -1;
}

int msync(void *addr, size_t len, int flags) {
    static void *volatile s_fn_u03 = 0;
    static void *volatile s_fn = 0;
    static void *volatile s_pt = 0;

    /*
     * Rhapsody 5.3 (which lacks `pthread_self`) exports an `_msync` syscall
     * stub whose kernel entry is `nosys` (`SIGSYS`). On Darwin 1.x+ (`pb`,
     * `mac`, `tiger`, `leopard`), call native `msync$UNIX2003` or `msync`,
     * falling back from UNIX03 `MS_SYNC` (`0x0010`) to 4.4BSD synchronous
     * `flags = 0` if an older kernel rejects `0x0010` with `EINVAL`.
     */
    void *has_pt = ctb_rhap_sys_sym(&s_pt, "pthread_self");
    if (has_pt != 0) {
        void *u03 = ctb_rhap_sys_sym(&s_fn_u03, "msync$UNIX2003");
        if (u03 != 0) {
            return CTB_DARWIN_CALL3(int, u03, addr, len, flags);
        }
        void *native = ctb_rhap_sys_sym(&s_fn, "msync");
        if (native != 0) {
            int rc = CTB_DARWIN_CALL3(int, native, addr, len, flags);
            if (rc != 0 && errno == EINVAL && (flags & 0x0010) != 0) {
                rc = CTB_DARWIN_CALL3(int, native, addr, len, flags & ~0x0010);
            }
            if (rc != 0 && (errno == ENOTSUP || errno == ENOSYS)) {
                /* POSIX shm (`PSHM`) or pre-PSHM kernels without `msync`. */
                errno = 0;
                return 0;
            }
            return rc;
        }
    }
    if (addr == 0 && len != 0u) {
        errno = EINVAL;
        return -1;
    }
    return 0;
}

#define CTB_DARWIN_MAP_PRIVATE 0x0002
#define CTB_DARWIN_MAP_FIXED   0x0010
#define CTB_DARWIN_MAP_ANON    0x1000
#define CTB_DARWIN_MAP_FAILED  ((void *)(intptr_t)-1)

void *mmap(void *addr, size_t len, int prot, int flags, int fd, off_t offset) {
    static void *volatile s_fn = 0;
    static void *volatile s_vma = 0;
    static void *volatile s_mfd = 0;

    void *native = ctb_rhap_sys_sym(&s_fn, "mmap");
    if (native != 0) {
        uint64_t uoff = (uint64_t)offset;
        void *res = (void *)ctb_darwin_call7(
            native,
            (uintptr_t)addr,
            (uintptr_t)len,
            (uintptr_t)prot,
            (uintptr_t)flags,
            (uintptr_t)fd,
            (uintptr_t)(uoff >> 32),
            (uintptr_t)uoff
        );
        if (res != CTB_DARWIN_MAP_FAILED) {
            return res;
        }
    }
    if (len == 0u) {
        errno = EINVAL;
        return CTB_DARWIN_MAP_FAILED;
    }

    int saved_err = (native != 0) ? errno : ENOSYS;
    unsigned int task = ctb_rhap_task_self();
    void *vma = ctb_rhap_sys_sym(&s_vma, "vm_allocate");

    /*
     * 1. Anonymous mappings (`MAP_ANON`, including Rust `stack_overflow.rs`'s
     *    `MAP_PRIVATE | MAP_ANON | MAP_FIXED` stack guard allocation on
     *    Rhapsody 5.3 where 4.4BSD `mmap` rejects `MAP_FIXED` over the Mach
     *    user stack or `MAP_ANON` with `EINVAL`).
     */
    if ((flags & CTB_DARWIN_MAP_ANON) != 0 && task != 0u && vma != 0) {
        if ((flags & CTB_DARWIN_MAP_FIXED) != 0 && addr != 0) {
            uintptr_t out_va = (uintptr_t)addr;
            int kr = CTB_DARWIN_CALL4(int, vma, task, &out_va, len, 0);
            if (kr == 0) {
                if ((prot & 7) != 3 && mprotect(addr, len, prot) != 0) {
                    (void)munmap(addr, len);
                    errno = saved_err;
                    return CTB_DARWIN_MAP_FAILED;
                }
                errno = 0;
                return addr;
            }
            /* Already mapped (e.g. bottom page of Rhapsody Mach stack): adjust protection. */
            if (mprotect(addr, len, 3) == 0) {
                volatile uintptr_t cur_sp = 0;
                uintptr_t end_va = (uintptr_t)addr + len;
                if ((uintptr_t)&cur_sp >= end_va + 4096u
                    || (uintptr_t)&cur_sp + 4096u <= (uintptr_t)addr) {
                    memset(addr, 0, len);
                }
                if ((prot & 7) != 3 && mprotect(addr, len, prot) != 0) {
                    errno = saved_err;
                    return CTB_DARWIN_MAP_FAILED;
                }
                errno = 0;
                return addr;
            }
        } else {
            uintptr_t out_va = (uintptr_t)addr;
            int kr = CTB_DARWIN_CALL4(int, vma, task, &out_va, len, 1);
            if (kr == 0) {
                if ((prot & 7) != 3 && mprotect((void *)out_va, len, prot) != 0) {
                    (void)munmap((void *)out_va, len);
                    errno = saved_err;
                    return CTB_DARWIN_MAP_FAILED;
                }
                errno = 0;
                return (void *)out_va;
            }
        }
    }

    /*
     * 2. File-backed private / read-only mappings on Rhapsody 5.3 (e.g. Mach
     *    `map_fd` or small files on filesystems lacking BSD `vop_mmap`).
     */
    if ((flags & CTB_DARWIN_MAP_ANON) == 0
        && fd >= 0
        && offset >= 0
        && ((flags & CTB_DARWIN_MAP_PRIVATE) != 0 || (prot & 2) == 0)) {
        void *mfd = ctb_rhap_sys_sym(&s_mfd, "map_fd");
        if (mfd != 0 && (uint64_t)offset <= 0xffffffffULL) {
            int findspace = ((flags & CTB_DARWIN_MAP_FIXED) != 0 && addr != 0) ? 0 : 1;
            uintptr_t out_va = (uintptr_t)addr;
            int kr = (int)ctb_darwin_call5(
                mfd,
                (uintptr_t)fd,
                (uintptr_t)offset,
                (uintptr_t)&out_va,
                (uintptr_t)findspace,
                (uintptr_t)len
            );
            if (kr == 0) {
                if ((prot & 7) != 1) {
                    (void)mprotect((void *)out_va, len, prot);
                }
                errno = 0;
                return (void *)out_va;
            }
        }
        if (task != 0u && vma != 0 && len <= (32u * 1024u * 1024u)) {
            int anywhere = ((flags & CTB_DARWIN_MAP_FIXED) != 0 && addr != 0) ? 0 : 1;
            uintptr_t out_va = (uintptr_t)addr;
            if (CTB_DARWIN_CALL4(int, vma, task, &out_va, len, anywhere) == 0) {
                size_t done = 0;
                int ok = 1;
                while (done < len) {
                    size_t chunk = len - done;
                    if (chunk > 65536u) {
                        chunk = 65536u;
                    }
                    ssize_t n = pread(
                        fd,
                        (char *)out_va + done,
                        chunk,
                        offset + (off_t)done
                    );
                    if (n < 0) {
                        ok = 0;
                        break;
                    }
                    if (n == 0) {
                        break;
                    }
                    done += (size_t)n;
                }
                if (ok) {
                    if ((prot & 7) != 3) {
                        (void)mprotect((void *)out_va, len, prot);
                    }
                    errno = 0;
                    return (void *)out_va;
                }
                (void)munmap((void *)out_va, len);
            }
        }
    }

    errno = saved_err;
    return CTB_DARWIN_MAP_FAILED;
}

int sigaltstack(const stack_t * __restrict ss, stack_t * __restrict oss) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "sigaltstack");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, ss, oss);
    }
    if (oss != 0) {
        memset(oss, 0, sizeof(*oss));
    }
    return 0;
}

size_t confstr(int name, char *buf, size_t len) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "confstr");
    if (native != 0) {
        return CTB_DARWIN_CALL3(size_t, native, name, buf, len);
    }
    errno = EINVAL;
    return 0u;
}

int getattrlist(
    const char *path,
    void *attrList,
    void *attrBuf,
    size_t attrBufSize,
    unsigned long options
);
int getattrlist(
    const char *path,
    void *attrList,
    void *attrBuf,
    size_t attrBufSize,
    unsigned long options
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "getattrlist");
    if (native != 0) {
        return (int)ctb_darwin_call5(
            native,
            (uintptr_t)path,
            (uintptr_t)attrList,
            (uintptr_t)attrBuf,
            (uintptr_t)attrBufSize,
            (uintptr_t)options
        );
    }
    errno = ENOTSUP;
    return -1;
}

int shm_unlink(const char *name);
int shm_unlink(const char *name) {
    static void *volatile s_fn = 0;
    static void *volatile s_pt = 0;
    void *has_pt = ctb_rhap_sys_sym(&s_pt, "pthread_self");
    void *native = (has_pt != 0) ? ctb_rhap_sys_sym(&s_fn, "shm_unlink") : 0;
    if (native != 0) {
        int rc = CTB_DARWIN_CALL1(int, native, name);
        if (rc == 0 || errno != ENOSYS) {
            return rc;
        }
    }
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
        if (s[i] == '/') {
            errno = EINVAL;
            return -1;
        }
        path[pos++] = s[i];
    }
    path[pos] = '\0';
    return unlink(path);
}

unsigned int if_nametoindex(const char *ifname);
unsigned int if_nametoindex(const char *ifname) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "if_nametoindex");
    if (native != 0) {
        return CTB_DARWIN_CALL1(unsigned int, native, ifname);
    }
    return 0u;
}

struct ctb_darwin_sockaddr_in {
    uint8_t  sin_len;
    uint8_t  sin_family;
    uint16_t sin_port;
    uint32_t sin_addr;
    char     sin_zero[8];
};

struct ctb_darwin_addrinfo {
    int                         ai_flags;
    int                         ai_family;
    int                         ai_socktype;
    int                         ai_protocol;
    uint32_t                    ai_addrlen;
    char                       *ai_canonname;
    struct ctb_darwin_sockaddr_in *ai_addr;
    struct ctb_darwin_addrinfo *ai_next;
};

struct ctb_rhap_hostent {
    char  *h_name;
    char **h_aliases;
    int    h_addrtype;
    int    h_length;
    char **h_addr_list;
};

#define CTB_RHAP_AI_MAGIC 0xC7BA1F00u

struct ctb_rhap_ai_node {
    struct ctb_darwin_addrinfo    ai;
    uint32_t                      magic;
    struct ctb_darwin_sockaddr_in sa;
};

static int ctb_parse_ipv4_be(const char *s, uint32_t *out_be) {
    if (s == 0) {
        return 0;
    }
    uint32_t parts[4] = { 0, 0, 0, 0 };
    int idx = 0;
    int digits = 0;
    for (const char *p = s; *p != '\0'; p++) {
        if (*p >= '0' && *p <= '9') {
            parts[idx] = parts[idx] * 10u + (uint32_t)(*p - '0');
            if (parts[idx] > 255u) {
                return 0;
            }
            digits++;
        } else if (*p == '.') {
            if (digits == 0 || idx >= 3) {
                return 0;
            }
            idx++;
            digits = 0;
        } else {
            return 0;
        }
    }
    if (idx != 3 || digits == 0) {
        return 0;
    }
    *out_be = (parts[0] << 24) | (parts[1] << 16) | (parts[2] << 8) | parts[3];
    return 1;
}

int getaddrinfo(
    const char *nodename,
    const char *servname,
    const struct ctb_darwin_addrinfo *hints,
    struct ctb_darwin_addrinfo **res
);
int getaddrinfo(
    const char *nodename,
    const char *servname,
    const struct ctb_darwin_addrinfo *hints,
    struct ctb_darwin_addrinfo **res
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "getaddrinfo");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, nodename, servname, hints, res);
    }
    if (res == 0 || (nodename == 0 && servname == 0)) {
        return 8; /* EAI_NONAME */
    }
    if (hints != 0 && hints->ai_family != 0 && hints->ai_family != 2 /* AF_INET */) {
        return 6; /* EAI_FAMILY */
    }
    uint16_t port_be = 0;
    if (servname != 0 && servname[0] != '\0') {
        unsigned long pv = 0;
        for (const char *p = servname; *p != '\0'; p++) {
            if (*p < '0' || *p > '9') {
                return 9; /* EAI_SERVICE */
            }
            pv = pv * 10UL + (unsigned long)(*p - '0');
            if (pv > 65535UL) {
                return 9;
            }
        }
        port_be = (uint16_t)pv; /* big-endian PowerPC host == network order */
    }
    uint32_t ipv4_be = 0;
    if (nodename == 0) {
        int passive = (hints != 0 && (hints->ai_flags & 1 /* AI_PASSIVE */) != 0);
        ipv4_be = passive ? 0x00000000u : 0x7f000001u;
    } else if (strcmp(nodename, "localhost") == 0) {
        ipv4_be = 0x7f000001u;
    } else if (!ctb_parse_ipv4_be(nodename, &ipv4_be)) {
        static void *volatile s_gh = 0;
        void *gh = ctb_rhap_sys_sym(&s_gh, "gethostbyname");
        if (gh == 0) {
            return 8;
        }
        struct ctb_rhap_hostent *he = CTB_DARWIN_CALL1(
            struct ctb_rhap_hostent *, gh, nodename
        );
        if (he == 0 || he->h_addr_list == 0 || he->h_addr_list[0] == 0 || he->h_length < 4) {
            return 8;
        }
        memcpy(&ipv4_be, he->h_addr_list[0], 4);
    }

    struct ctb_rhap_ai_node *node =
        (struct ctb_rhap_ai_node *)calloc(1, sizeof(*node));
    if (node == 0) {
        return 10; /* EAI_MEMORY */
    }
    node->magic = CTB_RHAP_AI_MAGIC;
    node->sa.sin_len = 16;
    node->sa.sin_family = 2; /* AF_INET */
    node->sa.sin_port = port_be;
    node->sa.sin_addr = ipv4_be;
    node->ai.ai_family = 2;
    node->ai.ai_socktype = (hints != 0 && hints->ai_socktype != 0) ? hints->ai_socktype : 1;
    node->ai.ai_protocol = (hints != 0) ? hints->ai_protocol : 0;
    node->ai.ai_addrlen = 16;
    node->ai.ai_addr = &node->sa;
    *res = &node->ai;
    return 0;
}

void freeaddrinfo(struct ctb_darwin_addrinfo *ai);
void freeaddrinfo(struct ctb_darwin_addrinfo *ai) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "freeaddrinfo");
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, ai);
        return;
    }
    while (ai != 0) {
        struct ctb_darwin_addrinfo *next = ai->ai_next;
        free(ai);
        ai = next;
    }
}

const char *gai_strerror(int ecode);
const char *gai_strerror(int ecode) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_sys_sym(&s_fn, "gai_strerror");
    if (native != 0) {
        return CTB_DARWIN_CALL1(const char *, native, ecode);
    }
    return "address resolution error";
}

/* ========================================================================== *
 * 5. Progressive Framework Fallbacks (`CoreFoundation`, `SystemConfig`, etc.)*
 * ========================================================================== */

#define CTB_CF_PATH "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation"
#define CTB_SEC_PATH "/System/Library/Frameworks/Security.framework/Security"
#define CTB_IOKIT_PATH "/System/Library/Frameworks/IOKit.framework/IOKit"
#define CTB_RHAP_CF_MAGIC 0xC7BCF000u

enum {
    CTB_RHAP_CF_STRING = 1,
    CTB_RHAP_CF_DATA   = 2,
    CTB_RHAP_CF_ARRAY  = 3,
    CTB_RHAP_CF_DICT   = 4,
    CTB_RHAP_CF_DATE   = 5,
    CTB_RHAP_CF_NUMBER = 6,
    CTB_RHAP_CF_URL    = 8
};

struct ctb_rhap_cf_obj {
    uint32_t          magic;
    uint32_t          type_id;
    volatile uint32_t refcount;
    size_t            len;
    uint8_t          *bytes;
};

struct ctb_cf_range {
    int32_t location;
    int32_t length;
};

static struct ctb_rhap_cf_obj *ctb_rhap_cf_alloc(
    uint32_t type_id,
    const uint8_t *src,
    size_t len
) {
    struct ctb_rhap_cf_obj *o =
        (struct ctb_rhap_cf_obj *)calloc(1, sizeof(*o) + len + 1u);
    if (o == 0) {
        return 0;
    }
    o->magic = CTB_RHAP_CF_MAGIC;
    o->type_id = type_id;
    o->refcount = 1u;
    o->len = len;
    o->bytes = (uint8_t *)(o + 1);
    if (src != 0 && len > 0u) {
        memcpy(o->bytes, src, len);
    }
    o->bytes[len] = 0;
    return o;
}

static int ctb_is_rhap_cf(const void *cf) {
    return cf != 0
        && ((const struct ctb_rhap_cf_obj *)cf)->magic == CTB_RHAP_CF_MAGIC;
}

void *SCDynamicStoreCopyProxies(const void *store);
void *SCDynamicStoreCopyProxies(const void *store) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sc_handle,
        "/System/Library/Frameworks/SystemConfiguration.framework/SystemConfiguration",
        &s_fn,
        "SCDynamicStoreCopyProxies"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, store);
    }
    return 0;
}

void *CFTimeZoneCopySystem(void);
void *CFTimeZoneCopySystem(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneCopySystem"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(void *, native);
    }
    return 0;
}

void *CFTimeZoneCopyDefault(void);
void *CFTimeZoneCopyDefault(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneCopyDefault"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(void *, native);
    }
    return 0;
}

void CFTimeZoneResetSystem(void);
void CFTimeZoneResetSystem(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneResetSystem"
    );
    if (native != 0) {
        CTB_DARWIN_CALL0_VOID(native);
    }
}

const void *CFTimeZoneGetName(const void *tz);
const void *CFTimeZoneGetName(const void *tz) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneGetName"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(const void *, native, tz);
    }
    return 0;
}

void CFRelease(const void *cf);
void CFRelease(const void *cf) {
    if (cf == 0) {
        return;
    }
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFRelease"
    );
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, cf);
        return;
    }
    if (ctb_is_rhap_cf(cf)) {
        struct ctb_rhap_cf_obj *o = (struct ctb_rhap_cf_obj *)(uintptr_t)cf;
        if (__atomic_sub_fetch(&o->refcount, 1u, __ATOMIC_ACQ_REL) == 0u) {
            o->magic = 0;
            free(o);
        }
    }
}

const void *CFRetain(const void *cf);
const void *CFRetain(const void *cf) {
    if (cf == 0) {
        return 0;
    }
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFRetain"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(const void *, native, cf);
    }
    if (ctb_is_rhap_cf(cf)) {
        struct ctb_rhap_cf_obj *o = (struct ctb_rhap_cf_obj *)(uintptr_t)cf;
        (void)__atomic_add_fetch(&o->refcount, 1u, __ATOMIC_RELAXED);
    }
    return cf;
}

unsigned long CFGetTypeID(const void *cf);
unsigned long CFGetTypeID(const void *cf) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(unsigned long, native, cf);
    }
    if (ctb_is_rhap_cf(cf)) {
        return (unsigned long)((const struct ctb_rhap_cf_obj *)cf)->type_id;
    }
    return 0UL;
}

unsigned long CFStringGetTypeID(void);
unsigned long CFStringGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_STRING;
}

unsigned long CFNumberGetTypeID(void);
unsigned long CFNumberGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFNumberGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_NUMBER;
}

unsigned long CFBooleanGetTypeID(void);
unsigned long CFBooleanGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFBooleanGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return 7UL;
}

uint8_t CFBooleanGetValue(const void *boolean);
uint8_t CFBooleanGetValue(const void *boolean) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFBooleanGetValue"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL1(uint32_t, native, boolean);
    }
    if (ctb_is_rhap_cf(boolean)) {
        return ((const struct ctb_rhap_cf_obj *)boolean)->len != 0u ? 1u : 0u;
    }
    return 0u;
}

uint8_t CFNumberGetValue(const void *number, long theType, void *valuePtr);
uint8_t CFNumberGetValue(const void *number, long theType, void *valuePtr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFNumberGetValue"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL3(uint32_t, native, number, theType, valuePtr);
    }
    return 0;
}

const void *CFStringCreateWithBytes(
    const void *alloc,
    const uint8_t *bytes,
    long numBytes,
    uint32_t encoding,
    uint8_t isExternalRepresentation
);
const void *CFStringCreateWithBytes(
    const void *alloc,
    const uint8_t *bytes,
    long numBytes,
    uint32_t encoding,
    uint8_t isExternalRepresentation
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringCreateWithBytes"
    );
    if (native != 0) {
        return (const void *)ctb_darwin_call5(
            native,
            (uintptr_t)alloc,
            (uintptr_t)bytes,
            (uintptr_t)numBytes,
            (uintptr_t)encoding,
            (uintptr_t)isExternalRepresentation
        );
    }
    if (numBytes < 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_STRING, bytes, (size_t)numBytes);
}

long CFStringGetLength(const void *theString);
long CFStringGetLength(const void *theString) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetLength"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(long, native, theString);
    }
    if (ctb_is_rhap_cf(theString)) {
        return (long)((const struct ctb_rhap_cf_obj *)theString)->len;
    }
    return 0;
}

const char *CFStringGetCStringPtr(const void *theString, uint32_t encoding);
const char *CFStringGetCStringPtr(const void *theString, uint32_t encoding) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetCStringPtr"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const char *, native, theString, encoding);
    }
    if (ctb_is_rhap_cf(theString)) {
        return (const char *)((const struct ctb_rhap_cf_obj *)theString)->bytes;
    }
    return 0;
}

long CFStringGetBytes(
    const void *theString,
    struct ctb_cf_range range,
    uint32_t encoding,
    uint8_t lossByte,
    uint8_t isExternalRepresentation,
    uint8_t *buffer,
    long maxBufLen,
    long *usedBufLen
);
long CFStringGetBytes(
    const void *theString,
    struct ctb_cf_range range,
    uint32_t encoding,
    uint8_t lossByte,
    uint8_t isExternalRepresentation,
    uint8_t *buffer,
    long maxBufLen,
    long *usedBufLen
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetBytes"
    );
    if (native != 0) {
        /*
         * PowerOpen: 9 parameter words -> `r3..r10` = `theString`,
         * `range.location`, `range.length`, `encoding`, `lossByte`,
         * `isExternalRepresentation`, `buffer`, `maxBufLen`; word 8
         * (`usedBufLen`) at `56(r1)`.
         */
        register uintptr_t r3 __asm__("r3") = (uintptr_t)theString;
        register uintptr_t r4 __asm__("r4") = (uintptr_t)range.location;
        register uintptr_t r5 __asm__("r5") = (uintptr_t)range.length;
        register uintptr_t r6 __asm__("r6") = (uintptr_t)encoding;
        register uintptr_t r7 __asm__("r7") = (uintptr_t)lossByte;
        register uintptr_t r8 __asm__("r8") = (uintptr_t)isExternalRepresentation;
        register uintptr_t r9 __asm__("r9") = (uintptr_t)buffer;
        register uintptr_t r10 __asm__("r10") = (uintptr_t)maxBufLen;
        register uintptr_t r11 __asm__("r11") = (uintptr_t)usedBufLen;
        register const void *r12 __asm__("r12") = native;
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
        return (long)r3;
    }
    if (!ctb_is_rhap_cf(theString) || range.location < 0 || range.length < 0) {
        return 0;
    }
    const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theString;
    size_t start = (size_t)range.location;
    if (start > o->len) {
        start = o->len;
    }
    size_t avail = o->len - start;
    size_t want = (size_t)range.length;
    if (want > avail) {
        want = avail;
    }
    if (buffer != 0 && maxBufLen >= 0 && want > (size_t)maxBufLen) {
        want = (size_t)maxBufLen;
    }
    if (buffer != 0 && want > 0u) {
        memcpy(buffer, o->bytes + start, want);
    }
    if (usedBufLen != 0) {
        *usedBufLen = (long)want;
    }
    return (long)want;
}

const void *CFDataCreate(
    const void *allocator,
    const uint8_t *bytes,
    long length
);
const void *CFDataCreate(
    const void *allocator,
    const uint8_t *bytes,
    long length
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataCreate"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL3(const void *, native, allocator, bytes, length);
    }
    if (length < 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_DATA, bytes, (size_t)length);
}

const void *CFDateCreate(const void *allocator, double at);
const void *CFDateCreate(const void *allocator, double at) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDateCreate"
    );
    if (native != 0) {
        union {
            double   d;
            uint64_t u;
        } bits;
        bits.d = at;
        register uintptr_t r3 __asm__("r3") = (uintptr_t)allocator;
        register uintptr_t r4 __asm__("r4") = (uintptr_t)(bits.u >> 32);
        register uintptr_t r5 __asm__("r5") = (uintptr_t)bits.u;
        register double f1 __asm__("f1") = at;
        register const void *r12 __asm__("r12") = native;
        __asm__ volatile(
            "stwu 1, -64(1)\n\t"
            "stw 2, 60(1)\n\t"
            "mtctr 12\n\t"
            "bctrl\n\t"
            "lwz 2, 60(1)\n\t"
            "addi 1, 1, 64"
            : "+r"(r3), "+r"(r4), "+r"(r5), "+d"(f1), "+r"(r12)
            :
            : "r6", "r7", "r8", "r9", "r10",
              CTB_PPC_DARWIN_CLOBBERS_BASE
        );
        return (const void *)r3;
    }
    return ctb_rhap_cf_alloc(
        CTB_RHAP_CF_DATE, (const uint8_t *)&at, sizeof(at)
    );
}

const void *CFArrayCreate(
    const void *allocator,
    const void **values,
    long numValues,
    const void *callBacks
);
const void *CFArrayCreate(
    const void *allocator,
    const void **values,
    long numValues,
    const void *callBacks
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayCreate"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            const void *, native, allocator, values, numValues, callBacks
        );
    }
    if (numValues < 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(
        CTB_RHAP_CF_ARRAY,
        (const uint8_t *)values,
        (size_t)numValues * sizeof(void *)
    );
}

const void *CFDictionaryCreate(
    const void *allocator,
    const void **keys,
    const void **values,
    long numValues,
    const void *keyCallBacks,
    const void *valueCallBacks
);
const void *CFDictionaryCreate(
    const void *allocator,
    const void **keys,
    const void **values,
    long numValues,
    const void *keyCallBacks,
    const void *valueCallBacks
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDictionaryCreate"
    );
    if (native != 0) {
        return (const void *)ctb_darwin_call6(
            native,
            (uintptr_t)allocator,
            (uintptr_t)keys,
            (uintptr_t)values,
            (uintptr_t)numValues,
            (uintptr_t)keyCallBacks,
            (uintptr_t)valueCallBacks
        );
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_DICT, 0, 0);
}

uint8_t CFDictionaryGetValueIfPresent(
    const void *theDict,
    const void *key,
    const void **value
);
uint8_t CFDictionaryGetValueIfPresent(
    const void *theDict,
    const void *key,
    const void **value
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDictionaryGetValueIfPresent"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL3(
            uint32_t, native, theDict, key, value
        );
    }
    if (value != 0) {
        *value = 0;
    }
    return 0;
}

const void *SecCopyErrorMessageString(int32_t status, void *reserved);
const void *SecCopyErrorMessageString(int32_t status, void *reserved) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecCopyErrorMessageString"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, status, reserved);
    }
    return 0;
}

int32_t SecTrustCreateWithCertificates(
    const void *certificates,
    const void *policies,
    void **trust
);
int32_t SecTrustCreateWithCertificates(
    const void *certificates,
    const void *policies,
    void **trust
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecTrustCreateWithCertificates"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL3(int32_t, native, certificates, policies, trust);
    }
    if (trust != 0) {
        *trust = 0;
    }
    return -4; /* errSecUnimplemented */
}

int32_t SecTrustSetAnchorCertificates(
    void *trust,
    const void *anchorCertificates
);
int32_t SecTrustSetAnchorCertificates(
    void *trust,
    const void *anchorCertificates
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecTrustSetAnchorCertificates"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, trust, anchorCertificates);
    }
    return -4;
}

int32_t SecTrustSetVerifyDate(void *trust, const void *verifyDate);
int32_t SecTrustSetVerifyDate(void *trust, const void *verifyDate) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecTrustSetVerifyDate"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, trust, verifyDate);
    }
    return -4;
}

unsigned long CFDataGetTypeID(void);
unsigned long CFDataGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_DATA;
}

long CFDataGetLength(const void *theData);
long CFDataGetLength(const void *theData) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetLength"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(long, native, theData);
    }
    if (ctb_is_rhap_cf(theData)) {
        return (long)((const struct ctb_rhap_cf_obj *)theData)->len;
    }
    return 0;
}

const uint8_t *CFDataGetBytePtr(const void *theData);
const uint8_t *CFDataGetBytePtr(const void *theData) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetBytePtr"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(const uint8_t *, native, theData);
    }
    if (ctb_is_rhap_cf(theData)) {
        return ((const struct ctb_rhap_cf_obj *)theData)->bytes;
    }
    return 0;
}

void CFDataGetBytes(
    const void *theData,
    struct ctb_cf_range range,
    uint8_t *buffer
);
void CFDataGetBytes(
    const void *theData,
    struct ctb_cf_range range,
    uint8_t *buffer
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetBytes"
    );
    if (native != 0) {
        /* PowerOpen: `r3 = theData, r4 = range.location, r5 = range.length, r6 = buffer`. */
        (void)CTB_DARWIN_CALL4(uintptr_t, native, theData, range.location, range.length, buffer);
        return;
    }
    if (!ctb_is_rhap_cf(theData) || buffer == 0 || range.location < 0 || range.length <= 0) {
        return;
    }
    const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theData;
    size_t start = (size_t)range.location;
    size_t want = (size_t)range.length;
    if (start >= o->len) {
        return;
    }
    if (want > o->len - start) {
        want = o->len - start;
    }
    memcpy(buffer, o->bytes + start, want);
}

unsigned long CFArrayGetTypeID(void);
unsigned long CFArrayGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_ARRAY;
}

long CFArrayGetCount(const void *theArray);
long CFArrayGetCount(const void *theArray) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayGetCount"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(long, native, theArray);
    }
    if (ctb_is_rhap_cf(theArray)) {
        const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theArray;
        return (long)(o->len / sizeof(void *));
    }
    return 0;
}

const void *CFArrayGetValueAtIndex(const void *theArray, long idx);
const void *CFArrayGetValueAtIndex(const void *theArray, long idx) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayGetValueAtIndex"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, theArray, idx);
    }
    if (ctb_is_rhap_cf(theArray) && idx >= 0) {
        const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theArray;
        size_t count = o->len / sizeof(void *);
        if ((size_t)idx < count) {
            const void *val = 0;
            memcpy(&val, o->bytes + ((size_t)idx * sizeof(void *)), sizeof(void *));
            return val;
        }
    }
    return 0;
}

uint8_t CFEqual(const void *cf1, const void *cf2);
uint8_t CFEqual(const void *cf1, const void *cf2) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFEqual"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL2(uint32_t, native, cf1, cf2);
    }
    if (cf1 == cf2) {
        return cf1 != 0 ? 1u : 0u;
    }
    if (ctb_is_rhap_cf(cf1) && ctb_is_rhap_cf(cf2)) {
        const struct ctb_rhap_cf_obj *a = (const struct ctb_rhap_cf_obj *)cf1;
        const struct ctb_rhap_cf_obj *b = (const struct ctb_rhap_cf_obj *)cf2;
        if (a->type_id == b->type_id && a->len == b->len) {
            return (a->len == 0u || memcmp(a->bytes, b->bytes, a->len) == 0) ? 1u : 0u;
        }
    }
    return 0u;
}

uint8_t CFStringGetCString(
    const void *theString,
    char *buffer,
    long bufferSize,
    uint32_t encoding
);
uint8_t CFStringGetCString(
    const void *theString,
    char *buffer,
    long bufferSize,
    uint32_t encoding
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetCString"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL4(
            uint32_t, native, theString, buffer, bufferSize, encoding
        );
    }
    if (!ctb_is_rhap_cf(theString) || buffer == 0 || bufferSize <= 0) {
        return 0u;
    }
    const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theString;
    if ((size_t)bufferSize <= o->len) {
        return 0u;
    }
    if (o->len > 0u) {
        memcpy(buffer, o->bytes, o->len);
    }
    buffer[o->len] = '\0';
    return 1u;
}

const void *CFPreferencesCopyAppValue(
    const void *key,
    const void *applicationID
);
const void *CFPreferencesCopyAppValue(
    const void *key,
    const void *applicationID
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFPreferencesCopyAppValue"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, key, applicationID);
    }
    return 0;
}

const void *CFURLCreateFromFileSystemRepresentation(
    const void *allocator,
    const uint8_t *buffer,
    long bufLen,
    uint8_t isDirectory
);
const void *CFURLCreateFromFileSystemRepresentation(
    const void *allocator,
    const uint8_t *buffer,
    long bufLen,
    uint8_t isDirectory
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle,
        CTB_CF_PATH,
        &s_fn,
        "CFURLCreateFromFileSystemRepresentation"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            const void *, native, allocator, buffer, bufLen, isDirectory
        );
    }
    if (buffer == 0 || bufLen <= 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_URL, buffer, (size_t)bufLen);
}

void *IOServiceMatching(const char *name);
void *IOServiceMatching(const char *name) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IOServiceMatching"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, name);
    }
    return 0;
}

int32_t IOServiceGetMatchingServices(
    uint32_t mainPort,
    const void *matching,
    uint32_t *existing
);
int32_t IOServiceGetMatchingServices(
    uint32_t mainPort,
    const void *matching,
    uint32_t *existing
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle,
        CTB_IOKIT_PATH,
        &s_fn,
        "IOServiceGetMatchingServices"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL3(int32_t, native, mainPort, matching, existing);
    }
    if (matching != 0) {
        CFRelease(matching);
    }
    if (existing != 0) {
        *existing = 0u;
    }
    return -536870201; /* kIOReturnUnsupported */
}

uint32_t IOIteratorNext(uint32_t iterator);
uint32_t IOIteratorNext(uint32_t iterator) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IOIteratorNext"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(uint32_t, native, iterator);
    }
    return 0u;
}

int32_t IOObjectRelease(uint32_t object);
int32_t IOObjectRelease(uint32_t object) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IOObjectRelease"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(int32_t, native, object);
    }
    return 0;
}

int32_t IORegistryEntryGetName(uint32_t entry, char *name);
int32_t IORegistryEntryGetName(uint32_t entry, char *name) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IORegistryEntryGetName"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, entry, name);
    }
    if (name != 0) {
        name[0] = '\0';
    }
    return -536870201;
}

const void *IORegistryEntryCreateCFProperty(
    uint32_t entry,
    const void *key,
    const void *allocator,
    uint32_t options
);
const void *IORegistryEntryCreateCFProperty(
    uint32_t entry,
    const void *key,
    const void *allocator,
    uint32_t options
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle,
        CTB_IOKIT_PATH,
        &s_fn,
        "IORegistryEntryCreateCFProperty"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            const void *, native, entry, key, allocator, options
        );
    }
    return 0;
}

#endif /* __powerpc__ */
