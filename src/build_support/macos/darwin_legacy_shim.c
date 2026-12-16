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
 * Legacy Darwin (Mac OS X 10.4 Tiger .. macOS 10.14 Mojave) C runtime polyfill
 * library (`libctb_darwin_legacy_shim.a`) for 32-bit IA-32 builds (`mac-x86`).
 *
 * Every shim probes the running OS's `/usr/lib/libSystem.B.dylib` (or the
 * owning system framework) via `dlsym` first so OS X 10.5–10.14 use native
 * kernel/libc implementations at full speed, and falls back to Darwin 8 (10.4
 * Tiger) implementations when symbols are absent.
 */

#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <math.h>
#include <pthread.h>
#include <signal.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/sysctl.h>
#include <sys/time.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#include "ppc_darwin_abi.h"

extern void vsyslog(int priority, const char *message, va_list args);

/* Minimal declarations for headers omitted from vendor/macos-minimal-sdk */
#define RTLD_LAZY  0x1
#define RTLD_LOCAL 0x4
typedef struct ctb_dl_info {
    const char *dli_fname;
    void       *dli_fbase;
    const char *dli_sname;
    void       *dli_saddr;
} Dl_info;
extern void *dlopen(const char *path, int mode);
extern void *dlsym(void *handle, const char *symbol);
extern int dladdr(const void *addr, Dl_info *info);

struct ctb_attrlist {
    uint16_t bitmapcount;
    uint16_t reserved;
    uint32_t commonattr;
    uint32_t volattr;
    uint32_t dirattr;
    uint32_t fileattr;
    uint32_t forkattr;
};
#define CTB_ATTR_BIT_MAP_COUNT 5u
#define CTB_ATTR_CMN_CRTIME    0x00000200u
#define CTB_ATTR_CMN_MODTIME   0x00000400u
#define CTB_ATTR_CMN_ACCTIME   0x00001000u
#define CTB_FSOPT_NOFOLLOW     0x00000001UL
extern int getattrlist(
    const char *path,
    void *attrList,
    void *attrBuf,
    size_t attrBufSize,
    unsigned long options
);
extern int setattrlist(
    const char *path,
    void *attrList,
    void *attrBuf,
    size_t attrBufSize,
    unsigned long options
);

struct iovec {
    void  *iov_base;
    size_t iov_len;
};

extern ssize_t flistxattr(int fd, char *namebuf, size_t size, int options);
extern ssize_t fgetxattr(
    int fd,
    const char *name,
    void *value,
    size_t size,
    uint32_t position,
    int options
);
extern int fsetxattr(
    int fd,
    const char *name,
    const void *value,
    size_t size,
    uint32_t position,
    int options
);

/* ========================================================================== *
 * 1. Dynamic Library Handle & Cached Lookup Helpers                          *
 * ========================================================================== */

static void *ctb_dlopen_cached(void *volatile *slot, const char *path) {
    void *h = __atomic_load_n(slot, __ATOMIC_RELAXED);
    if (h != 0) {
        return h;
    }
    h = dlopen(path, RTLD_LAZY | RTLD_LOCAL);
    if (h == 0) {
        h = (void *)(uintptr_t)1;
    }
    __atomic_store_n(slot, h, __ATOMIC_RELEASE);
    return h;
}

static void *ctb_libsystem_handle(void) {
    static void *volatile s_handle = 0;
    void *h = ctb_dlopen_cached(&s_handle, "/usr/lib/libSystem.B.dylib");
    if (h == (void *)(uintptr_t)1) {
        static void *volatile s_fw_handle = 0;
        h = ctb_dlopen_cached(
            &s_fw_handle,
            "/System/Library/Frameworks/System.framework/Versions/B/System"
        );
    }
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}

#ifndef __powerpc__
static void *ctb_libgcc_handle(void) {
    static void *volatile s_handle = 0;
    void *h = ctb_dlopen_cached(&s_handle, "/usr/lib/libgcc_s.1.dylib");
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}
#endif

static void *ctb_cf_handle(void) {
    static void *volatile s_handle = 0;
    void *h = ctb_dlopen_cached(
        &s_handle,
        "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation"
    );
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}

static void *ctb_security_handle(void) {
    static void *volatile s_handle = 0;
    void *h = ctb_dlopen_cached(
        &s_handle,
        "/System/Library/Frameworks/Security.framework/Security"
    );
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}

#define CTB_SENTINEL ((void *)(uintptr_t)1)

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
static void *ctb_native_dlsym_global(const char *symbol);
#endif

static void *ctb_lookup_libsystem(void *volatile *cache, const char *sym_name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_RELAXED);
    if (fn == 0) {
        void *h = ctb_libsystem_handle();
        fn = (h != 0) ? dlsym(h, sym_name) : 0;
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
        if (fn == 0) {
            fn = ctb_native_dlsym_global(sym_name);
        }
#endif
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_SENTINEL) ? 0 : fn;
}

/* ========================================================================== *
 * 2. DWARF Unwind (`_Unwind_GetIPInfo` missing from 10.4 `libgcc_s.1.dylib`) *
 * ========================================================================== */

#ifndef __powerpc__
struct _Unwind_Context;
extern uintptr_t _Unwind_GetIP(struct _Unwind_Context *ctx);

uintptr_t _Unwind_GetIPInfo(struct _Unwind_Context *ctx, int *ip_before_insn) {
    typedef uintptr_t (*fn_t)(struct _Unwind_Context *, int *);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *hs = ctb_libsystem_handle();
        if (hs != 0) {
            fn = dlsym(hs, "_Unwind_GetIPInfo");
        }
        if (fn == 0) {
            void *hg = ctb_libgcc_handle();
            if (hg != 0) {
                fn = dlsym(hg, "_Unwind_GetIPInfo");
            }
        }
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL2(uintptr_t, (fn_t)fn, ctx, ip_before_insn);
    }
    if (ip_before_insn != 0) {
        *ip_before_insn = 0;
    }
    return _Unwind_GetIP(ctx);
}
#endif

/* ========================================================================== *
 * 3. Memory Allocation, Pattern Fill, & Math Compiler Intrinsics             *
 * ========================================================================== */

extern void *valloc(size_t size);

int posix_memalign(void **memptr, size_t alignment, size_t size) {
    typedef int (*fn_t)(void **, size_t, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_memalign");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, memptr, alignment, size);
    }
    if (memptr == 0) {
        return EINVAL;
    }
    if (alignment < sizeof(void *) || (alignment & (alignment - 1)) != 0) {
        return EINVAL;
    }
    size_t alloc_size = (size == 0) ? 1 : size;
    void *p = 0;
    if (alignment <= 16) {
        /* Darwin's system malloc guarantees 16-byte alignment since 10.0. */
        p = malloc(alloc_size);
    } else if (alignment <= 4096) {
        /* Darwin's szone valloc returns page-aligned memory freeable via free(). */
        p = valloc(alloc_size);
    } else {
        return ENOMEM;
    }
    if (p == 0) {
        return ENOMEM;
    }
    *memptr = p;
    return 0;
}

void memset_pattern4(void *b, const void *pattern4, size_t len) {
    typedef void (*fn_t)(void *, const void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "memset_pattern4");
    if (native != 0) {
        CTB_DARWIN_CALL3_VOID(native, b, pattern4, len);
        return;
    }
    uint8_t *dst = (uint8_t *)b;
    const uint8_t *pat = (const uint8_t *)pattern4;
    while (len >= 4) {
        memcpy(dst, pat, 4);
        dst += 4;
        len -= 4;
    }
    if (len > 0) {
        memcpy(dst, pat, len);
    }
}

void memset_pattern8(void *b, const void *pattern8, size_t len) {
    typedef void (*fn_t)(void *, const void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "memset_pattern8");
    if (native != 0) {
        CTB_DARWIN_CALL3_VOID(native, b, pattern8, len);
        return;
    }
    uint8_t *dst = (uint8_t *)b;
    const uint8_t *pat = (const uint8_t *)pattern8;
    while (len >= 8) {
        memcpy(dst, pat, 8);
        dst += 8;
        len -= 8;
    }
    if (len > 0) {
        memcpy(dst, pat, len);
    }
}

void memset_pattern16(void *b, const void *pattern16, size_t len) {
    typedef void (*fn_t)(void *, const void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "memset_pattern16");
    if (native != 0) {
        CTB_DARWIN_CALL3_VOID(native, b, pattern16, len);
        return;
    }
    uint8_t *dst = (uint8_t *)b;
    const uint8_t *pat = (const uint8_t *)pattern16;
    while (len >= 16) {
        memcpy(dst, pat, 16);
        dst += 16;
        len -= 16;
    }
    if (len > 0) {
        memcpy(dst, pat, len);
    }
}

void ctb_bzero_shim(void *s, size_t n) CTB_ASM_SYM("__bzero");
void ctb_bzero_shim(void *s, size_t n) {
    typedef void (*fn_t)(void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "bzero");
    if (native != 0) {
        CTB_DARWIN_CALL2_VOID(native, s, n);
        return;
    }
    volatile uint8_t *dst = (volatile uint8_t *)s;
    while (n > 0) {
        *dst++ = 0;
        n--;
    }
}

size_t strnlen(const char *s, size_t maxlen) {
    const void *nul = memchr(s, 0, maxlen);
    return (nul != 0) ? (size_t)((const char *)nul - s) : maxlen;
}

struct ctb_sincos_d {
    double s;
    double c;
};
struct ctb_sincos_f {
    float s;
    float c;
};

struct ctb_sincos_d ctb_sincos_stret(double x) CTB_ASM_SYM("__sincos_stret");
struct ctb_sincos_d ctb_sincos_stret(double x) {
    struct ctb_sincos_d r;
    r.s = sin(x);
    r.c = cos(x);
    return r;
}

struct ctb_sincos_f ctb_sincosf_stret(float x) CTB_ASM_SYM("__sincosf_stret");
struct ctb_sincos_f ctb_sincosf_stret(float x) {
    struct ctb_sincos_f r;
    r.s = sinf(x);
    r.c = cosf(x);
    return r;
}

#ifdef __powerpc__
/* SVR4 PowerPC LLVM lowers adjacent sin/cos calls to glibc-style sincos/sincosf. */
void sincos(double x, double *s, double *c);
void sincos(double x, double *s, double *c) {
    *s = sin(x);
    *c = cos(x);
}

void sincosf(float x, float *s, float *c);
void sincosf(float x, float *s, float *c) {
    *s = sinf(x);
    *c = cosf(x);
}
#endif

double ctb_exp10(double x) CTB_ASM_SYM("__exp10");
double ctb_exp10(double x) {
    typedef double (*fn_t)(double);
    static void *volatile s_exp10 = 0;
    static void *volatile s_pow = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_exp10, "__exp10");
    if (native != 0) {
        return ctb_darwin_call_f64_1((const void *)(uintptr_t)native, x);
    }
    typedef double (*pow_fn)(double, double);
    pow_fn raw_pow = (pow_fn)ctb_lookup_libsystem(&s_pow, "pow");
    if (raw_pow != 0) {
        return ctb_darwin_call_f64_2((const void *)(uintptr_t)raw_pow, 10.0, x);
    }
    return exp(x * 2.30258509299404568402);
}

float ctb_exp10f(float x) CTB_ASM_SYM("__exp10f");
float ctb_exp10f(float x) {
    typedef float (*fn_t)(float);
    static void *volatile s_exp10f = 0;
    static void *volatile s_powf = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_exp10f, "__exp10f");
    if (native != 0) {
        return ctb_darwin_call_f32_1((const void *)(uintptr_t)native, x);
    }
    typedef float (*powf_fn)(float, float);
    powf_fn raw_powf = (powf_fn)ctb_lookup_libsystem(&s_powf, "powf");
    if (raw_powf != 0) {
        return ctb_darwin_call_f32_2((const void *)(uintptr_t)raw_powf, 10.0f, x);
    }
    return expf(x * 2.30258509f);
}

#ifdef __powerpc__
double exp10(double x);
double exp10(double x) {
    return ctb_exp10(x);
}

float exp10f(float x);
float exp10f(float x) {
    return ctb_exp10f(x);
}
#endif

/* ========================================================================== *
 * 4. `$UNIX2003` / `$DARWIN_EXTSN` Shims With Semantic Differences           *
 * ========================================================================== */

#define CTB_O_NOFOLLOW  0x00000100
#define CTB_O_DIRECTORY 0x00100000
#define CTB_O_SYMLINK   0x00200000
#define CTB_O_CLOEXEC   0x01000000
#define CTB_F_DUPFD_CLOEXEC 67
#define CTB_F_GETPATH       50

struct ctb_darwin8_stat {
    int32_t  st_dev;
    uint32_t st_ino;
    uint16_t st_mode;
    uint16_t st_nlink;
    uint32_t st_uid;
    uint32_t st_gid;
    int32_t  st_rdev;
    int32_t  st_atime_sec;
    int32_t  st_atime_nsec;
    int32_t  st_mtime_sec;
    int32_t  st_mtime_nsec;
    int32_t  st_ctime_sec;
    int32_t  st_ctime_nsec;
    int64_t  st_size;
    int64_t  st_blocks;
    int32_t  st_blksize;
    uint32_t st_flags;
    uint32_t st_gen;
    int32_t  st_lspare;
    int64_t  st_qspare[2];
};

static int ctb_raw_fstat32(int fd, struct ctb_darwin8_stat *out) {
    typedef int (*fn_t)(int, struct ctb_darwin8_stat *);
    static void *volatile s_fn = 0;
    fn_t raw_fn = (fn_t)ctb_lookup_libsystem(&s_fn, "fstat");
    if (raw_fn == 0) {
        errno = ENOSYS;
        return -1;
    }
    return CTB_DARWIN_CALL2(int, raw_fn, fd, out);
}

static int ctb_raw_lstat32(const char *path, struct ctb_darwin8_stat *out) {
    typedef int (*fn_t)(const char *, struct ctb_darwin8_stat *);
    static void *volatile s_fn = 0;
    fn_t raw_fn = (fn_t)ctb_lookup_libsystem(&s_fn, "lstat");
    if (raw_fn == 0) {
        errno = ENOSYS;
        return -1;
    }
    return CTB_DARWIN_CALL2(int, raw_fn, path, out);
}

static int ctb_raw_stat32(const char *path, struct ctb_darwin8_stat *out) {
    typedef int (*fn_t)(const char *, struct ctb_darwin8_stat *);
    static void *volatile s_fn = 0;
    fn_t raw_fn = (fn_t)ctb_lookup_libsystem(&s_fn, "stat");
    if (raw_fn == 0) {
        errno = ENOSYS;
        return -1;
    }
    return CTB_DARWIN_CALL2(int, raw_fn, path, out);
}

static int ctb_raw_fcntl(int fd, int cmd, intptr_t arg) {
    typedef int (*fn_t)(int, int, intptr_t);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_u2003, "fcntl$UNIX2003");
    if (fn == 0) {
        fn = (fn_t)ctb_lookup_libsystem(&s_base, "fcntl");
    }
    if (fn == 0) {
        errno = ENOSYS;
        return -1;
    }
    return CTB_DARWIN_CALL3(int, fn, fd, cmd, arg);
}

static int ctb_raw_close(int fd);

#define CTB_FD_PATH_MAX_FDS 4096
static pthread_mutex_t s_fd_path_mutex = PTHREAD_MUTEX_INITIALIZER;
static char *s_fd_paths[CTB_FD_PATH_MAX_FDS];

static const char *ctb_make_abs_path(const char *path, char full[PATH_MAX]) {
    if (path == 0 || path[0] == '\0') {
        return 0;
    }
    const char *src = path;
    if (path[0] != '/') {
        char cwd[PATH_MAX];
        if (getcwd(cwd, sizeof(cwd)) != 0) {
            size_t clen = strlen(cwd);
            size_t plen = strlen(path);
            int slash = (clen > 0 && cwd[clen - 1] != '/');
            if (clen + (size_t)slash + plen < PATH_MAX) {
                memcpy(full, cwd, clen);
                size_t p = clen;
                if (slash) {
                    full[p++] = '/';
                }
                memcpy(full + p, path, plen + 1);
                src = full;
            }
        }
    }
    return src;
}

static void ctb_record_fd_path(int fd, const char *path) {
    if (fd < 0 || fd >= CTB_FD_PATH_MAX_FDS || path == 0 || path[0] == '\0') {
        return;
    }
    char full[PATH_MAX];
    const char *src = ctb_make_abs_path(path, full);
    if (src == 0) {
        return;
    }
    size_t slen = strlen(src);
    char *copy = (char *)malloc(slen + 1);
    if (copy == 0) {
        return;
    }
    memcpy(copy, src, slen + 1);
    pthread_mutex_lock(&s_fd_path_mutex);
    char *old = s_fd_paths[fd];
    s_fd_paths[fd] = copy;
    pthread_mutex_unlock(&s_fd_path_mutex);
    if (old != 0) {
        free(old);
    }
}

static void ctb_rename_fd_paths(const char *old_path, const char *new_path) {
    char old_full[PATH_MAX];
    char new_full[PATH_MAX];
    const char *old_src = ctb_make_abs_path(old_path, old_full);
    const char *new_src = ctb_make_abs_path(new_path, new_full);
    if (old_src == 0 || new_src == 0) {
        return;
    }
    size_t old_len = strlen(old_src);
    size_t new_len = strlen(new_src);
    while (old_len > 1 && old_src[old_len - 1] == '/') {
        old_len--;
    }
    while (new_len > 1 && new_src[new_len - 1] == '/') {
        new_len--;
    }
    pthread_mutex_lock(&s_fd_path_mutex);
    for (int i = 0; i < CTB_FD_PATH_MAX_FDS; i++) {
        char *cur = s_fd_paths[i];
        if (cur == 0) {
            continue;
        }
        size_t cur_len = strlen(cur);
        if (cur_len >= old_len && memcmp(cur, old_src, old_len) == 0
            && (cur[old_len] == '\0' || cur[old_len] == '/')) {
            size_t tail_len = cur_len - old_len;
            if (new_len + tail_len < PATH_MAX) {
                char *updated = (char *)malloc(new_len + tail_len + 1);
                if (updated != 0) {
                    memcpy(updated, new_src, new_len);
                    memcpy(updated + new_len, cur + old_len, tail_len + 1);
                    s_fd_paths[i] = updated;
                    free(cur);
                }
            }
        }
    }
    pthread_mutex_unlock(&s_fd_path_mutex);
}

static void ctb_forget_fd_path(int fd) {
    if (fd < 0 || fd >= CTB_FD_PATH_MAX_FDS) {
        return;
    }
    pthread_mutex_lock(&s_fd_path_mutex);
    char *old = s_fd_paths[fd];
    s_fd_paths[fd] = 0;
    pthread_mutex_unlock(&s_fd_path_mutex);
    if (old != 0) {
        free(old);
    }
}

static int ctb_get_fd_path(int fd, char out_buf[PATH_MAX]) {
    if (fd < 0 || out_buf == 0) {
        errno = EBADF;
        return -1;
    }
    if (ctb_raw_fcntl(fd, CTB_F_GETPATH, (intptr_t)out_buf) == 0) {
        return 0;
    }
    int found = 0;
    pthread_mutex_lock(&s_fd_path_mutex);
    if (fd < CTB_FD_PATH_MAX_FDS && s_fd_paths[fd] != 0) {
        size_t len = strlen(s_fd_paths[fd]);
        if (len < PATH_MAX) {
            memcpy(out_buf, s_fd_paths[fd], len + 1);
            found = 1;
        }
    }
    pthread_mutex_unlock(&s_fd_path_mutex);
    if (found) {
        errno = 0;
        return 0;
    }
    struct ctb_darwin8_stat st;
    if (ctb_raw_fstat32(fd, &st) == 0 && S_ISDIR(st.st_mode)) {
        typedef int (*open_fn)(const char *, int, ...);
        static void *volatile s_op = 0;
        open_fn rop = (open_fn)ctb_lookup_libsystem(&s_op, "open");
        if (rop != 0) {
            pthread_mutex_lock(&s_fd_path_mutex);
            int cwd_fd = CTB_DARWIN_CALL3(int, rop, ".", O_RDONLY, 0);
            if (cwd_fd >= 0) {
                if (fchdir(fd) == 0 && getcwd(out_buf, PATH_MAX) != 0) {
                    found = 1;
                }
                (void)fchdir(cwd_fd);
                (void)ctb_raw_close(cwd_fd);
            }
            pthread_mutex_unlock(&s_fd_path_mutex);
            if (found) {
                errno = 0;
                return 0;
            }
        }
    }
    errno = EINVAL;
    return -1;
}

static int ctb_open_common(const char *path, int oflag, mode_t mode) {
    typedef int (*fn_t)(const char *, int, ...);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;

    /* Progressive enhancement by kernel capability:
     * - 10.7+ (`_tlv_bootstrap` present): native `O_CLOEXEC`, `O_DIRECTORY`,
     *   `O_NOFOLLOW`, and `O_SYMLINK`.
     * - 10.5–10.6 (`stat$INODE64` present): native `O_DIRECTORY`, `O_NOFOLLOW`,
     *   and `O_SYMLINK`; only `O_CLOEXEC` needs `FD_CLOEXEC` post-setup.
     * - 10.4 Tiger: emulate `O_NOFOLLOW`, `O_DIRECTORY`, and `O_CLOEXEC` in
     *   user space, and reject `O_SYMLINK` with `ENOTSUP` rather than silently
     *   opening the symlink target. */
    static int volatile s_open_tier = 0;
    int tier = __atomic_load_n(&s_open_tier, __ATOMIC_ACQUIRE);
    if (tier == 0) {
        void *h = ctb_libsystem_handle();
        if (h != 0 && dlsym(h, "_tlv_bootstrap") != 0) {
            tier = 2; /* 10.7+ */
        } else if (h != 0 && dlsym(h, "stat$INODE64") != 0) {
            tier = 1; /* 10.5–10.6 */
        } else {
            tier = -1; /* 10.4 */
        }
        __atomic_store_n(&s_open_tier, tier, __ATOMIC_RELEASE);
    }

    fn_t raw_open = (fn_t)ctb_lookup_libsystem(&s_u2003, "open$UNIX2003");
    if (raw_open == 0) {
        raw_open = (fn_t)ctb_lookup_libsystem(&s_base, "open");
    }
    if (raw_open == 0) {
        errno = ENOSYS;
        return -1;
    }

    if (tier >= 2) {
        return CTB_DARWIN_CALL3(int, raw_open, path, oflag, (int)mode);
    }

    int want_cloexec = (oflag & CTB_O_CLOEXEC) != 0;
    if (tier == 1) {
        int fd = CTB_DARWIN_CALL3(int, raw_open, path, oflag & ~CTB_O_CLOEXEC, (int)mode);
        if (fd >= 0 && want_cloexec) {
            int cur = ctb_raw_fcntl(fd, F_GETFD, 0);
            if (cur >= 0) {
                (void)ctb_raw_fcntl(fd, F_SETFD, cur | FD_CLOEXEC);
            }
        }
        return fd;
    }

    if ((oflag & CTB_O_SYMLINK) != 0) {
        errno = ENOTSUP;
        return -1;
    }

    int want_nofollow = (oflag & CTB_O_NOFOLLOW) != 0;
    int want_dir = (oflag & CTB_O_DIRECTORY) != 0;
    struct ctb_darwin8_stat pre_st;
    int have_pre_st = 0;
    if (want_nofollow || want_dir) {
        int sr = want_nofollow
            ? ctb_raw_lstat32(path, &pre_st)
            : ctb_raw_stat32(path, &pre_st);
        if (sr == 0) {
            if (want_nofollow && S_ISLNK(pre_st.st_mode)) {
                errno = ELOOP;
                return -1;
            }
            if (want_dir && !S_ISDIR(pre_st.st_mode)) {
                errno = ENOTDIR;
                return -1;
            }
            have_pre_st = 1;
        } else if (errno != ENOENT) {
            return -1;
        }
    }

    int stripped = oflag & ~(CTB_O_CLOEXEC | CTB_O_DIRECTORY | CTB_O_NOFOLLOW);
    int temp_nonblock = (want_dir && (stripped & O_NONBLOCK) == 0);
    int open_flags = temp_nonblock ? (stripped | O_NONBLOCK) : stripped;

    int fd = CTB_DARWIN_CALL3(int, raw_open, path, open_flags, (int)mode);
    if (fd < 0) {
        return -1;
    }
    if (want_nofollow || want_dir) {
        struct ctb_darwin8_stat post_st;
        if (ctb_raw_fstat32(fd, &post_st) != 0) {
            int saved = errno;
            close(fd);
            errno = saved;
            return -1;
        }
        if (want_nofollow && have_pre_st &&
            (post_st.st_dev != pre_st.st_dev || post_st.st_ino != pre_st.st_ino)) {
            close(fd);
            errno = ELOOP;
            return -1;
        }
        if (want_dir && !S_ISDIR(post_st.st_mode)) {
            close(fd);
            errno = ENOTDIR;
            return -1;
        }
    }
    if (temp_nonblock) {
        int fl = ctb_raw_fcntl(fd, F_GETFL, 0);
        if (fl >= 0) {
            (void)ctb_raw_fcntl(fd, F_SETFL, fl & ~O_NONBLOCK);
        }
    }
    if (want_cloexec) {
        int cur = ctb_raw_fcntl(fd, F_GETFD, 0);
        if (cur >= 0) {
            (void)ctb_raw_fcntl(fd, F_SETFD, cur | FD_CLOEXEC);
        }
    }
    /*
     * 1999 Mac OS X Server 1.0 (Rhapsody 5.3) ships pre-`tzcode2000` 4.4BSD
     * `/usr/share/zoneinfo` files whose 20-byte `tzh_reserved` header starts
     * with `\0\0\0\0` rather than `"TZif"`. When opening a read-only zoneinfo
     * file whose header counts match the exact `TZif` v1 layout, synthesize an
     * unlinked `/tmp` descriptor with `"TZif"` in bytes `0..4` so modern TZif
     * parsers (`jiff`, etc.) work out-of-the-box without disk edits or env vars.
     */
    if ((oflag & (O_WRONLY | O_RDWR | O_CREAT | O_TRUNC)) == 0
        && path != 0
        && (strncmp(path, "/usr/share/zoneinfo/", 20) == 0
            || strncmp(path, "/etc/zoneinfo/", 14) == 0
            || strcmp(path, "/etc/localtime") == 0)) {
        struct ctb_darwin8_stat tz_st;
        if (ctb_raw_fstat32(fd, &tz_st) == 0
            && S_ISREG(tz_st.st_mode)
            && tz_st.st_size >= 44
            && tz_st.st_size <= 65536) {
            uint8_t hdr[44];
            ssize_t hn = read(fd, hdr, 44);
            int all_zero_20 = (hn == 44);
            for (int z = 0; all_zero_20 && z < 20; z++) {
                if (hdr[z] != 0) {
                    all_zero_20 = 0;
                }
            }
            if (!all_zero_20) {
                (void)lseek(fd, 0, SEEK_SET);
            } else {
                uint32_t cnt[6];
                for (int c = 0; c < 6; c++) {
                    const uint8_t *p = &hdr[20 + c * 4];
                    cnt[c] = ((uint32_t)p[0] << 24)
                           | ((uint32_t)p[1] << 16)
                           | ((uint32_t)p[2] << 8)
                           | (uint32_t)p[3];
                }
                int ok_cnt = (cnt[4] >= 1u);
                for (int c = 0; c < 6; c++) {
                    if (cnt[c] > 16384u) {
                        ok_cnt = 0;
                    }
                }
                uint32_t expected = 44u
                    + 5u * cnt[3]
                    + 6u * cnt[4]
                    + cnt[5]
                    + 8u * cnt[2]
                    + cnt[1]
                    + cnt[0];
                size_t total_sz = (size_t)tz_st.st_size;
                uint8_t *tz_buf = (ok_cnt && expected == (uint32_t)total_sz)
                    ? (uint8_t *)malloc(total_sz)
                    : 0;
                if (tz_buf == 0) {
                    (void)lseek(fd, 0, SEEK_SET);
                } else {
                    memcpy(tz_buf, hdr, 44);
                    size_t got = 44;
                    while (got < total_sz) {
                        ssize_t rn = read(fd, tz_buf + got, total_sz - got);
                        if (rn <= 0) {
                            break;
                        }
                        got += (size_t)rn;
                    }
                    static uint32_t volatile s_tz_seq = 0;
                    uint32_t seq = __atomic_add_fetch(&s_tz_seq, 1u, __ATOMIC_RELAXED);
                    char tmp_tz[64];
                    (void)snprintf(
                        tmp_tz,
                        sizeof(tmp_tz),
                        "/tmp/.ctb-tz-%u-%u",
                        (unsigned int)getpid(),
                        (unsigned int)seq
                    );
                    int tfd = (got == total_sz)
                        ? CTB_DARWIN_CALL3(
                            int, raw_open, tmp_tz, O_RDWR | O_CREAT | O_EXCL, 0600
                        )
                        : -1;
                    if (tfd >= 0) {
                        (void)unlink(tmp_tz);
                        tz_buf[0] = 'T';
                        tz_buf[1] = 'Z';
                        tz_buf[2] = 'i';
                        tz_buf[3] = 'f';
                        ssize_t wn = write(tfd, tz_buf, total_sz);
                        free(tz_buf);
                        if (wn == (ssize_t)total_sz && lseek(tfd, 0, SEEK_SET) == 0) {
                            if (want_cloexec) {
                                int cur = ctb_raw_fcntl(tfd, F_GETFD, 0);
                                if (cur >= 0) {
                                    (void)ctb_raw_fcntl(tfd, F_SETFD, cur | FD_CLOEXEC);
                                }
                            }
                            (void)ctb_raw_close(fd);
                            return tfd;
                        }
                        (void)ctb_raw_close(tfd);
                        (void)lseek(fd, 0, SEEK_SET);
                    } else {
                        free(tz_buf);
                        (void)lseek(fd, 0, SEEK_SET);
                    }
                }
            }
        }
    }
    ctb_record_fd_path(fd, path);
    return fd;
}

int ctb_open_unix2003(const char *path, int oflag, ...) CTB_ASM_SYM("open$UNIX2003");
int ctb_open_unix2003(const char *path, int oflag, ...) {
    mode_t mode = 0;
    if ((oflag & O_CREAT) != 0) {
        va_list ap;
        va_start(ap, oflag);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
    }
    return ctb_open_common(path, oflag, mode);
}

int ctb_open_nocancel_unix2003(const char *path, int oflag, ...)
    CTB_ASM_SYM("open$NOCANCEL$UNIX2003");
int ctb_open_nocancel_unix2003(const char *path, int oflag, ...) {
    mode_t mode = 0;
    if ((oflag & O_CREAT) != 0) {
        va_list ap;
        va_start(ap, oflag);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
    }
    return ctb_open_common(path, oflag, mode);
}

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
static int ctb_register_kq_alias(int real_kq);
static int ctb_resolve_kq_alias(int fd);
static int ctb_is_sim_kqueue_fd(int fd);

static int ctb_is_kqueue_fd(int fd) {
    if (ctb_is_sim_kqueue_fd(fd)) {
        return 1;
    }
    typedef int (*kevent_t)(int, const void *, int, void *, int, const struct timespec *);
    static void *volatile s_kevent_probe = 0;
    kevent_t kfn = (kevent_t)ctb_lookup_libsystem(&s_kevent_probe, "kevent");
    if (kfn == 0) {
        return 0;
    }
    int saved = errno;
    struct timespec zts = { 0, 0 };
    int ok = (CTB_DARWIN_CALL6(int, kfn, fd, 0, 0, 0, 0, &zts) >= 0);
    errno = saved;
    return ok;
}
#endif

int ctb_fcntl_unix2003(int fd, int cmd, ...) CTB_ASM_SYM("fcntl$UNIX2003");
int ctb_fcntl_unix2003(int fd, int cmd, ...) {
    va_list ap;
    va_start(ap, cmd);
    intptr_t arg = va_arg(ap, intptr_t);
    va_end(ap);

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    if (cmd == F_DUPFD) {
        int real_kq = ctb_resolve_kq_alias(fd);
        if (ctb_is_sim_kqueue_fd(real_kq)) {
            return ctb_register_kq_alias(real_kq);
        }
    }
#endif

    int rc = ctb_raw_fcntl(fd, cmd, arg);
    /* Pre-10.3 Darwin/Rhapsody and non-HFS+ volumes reject `F_FULLFSYNC` (51). */
    if (rc < 0 && cmd == 51 && (errno == EINVAL || errno == ENOTSUP || errno == ENOTTY)) {
        return fsync(fd);
    }
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    if (rc < 0 && (cmd == F_SETFD || cmd == F_GETFD) && errno == EBADF) {
        /* Darwin 7 (Mac OS X 10.3 Panther) rejects fcntl(F_GETFD/F_SETFD) on
         * kqueue descriptors with EBADF even though kqueue fds are inherently
         * close-on-exec. */
        if (ctb_is_kqueue_fd(ctb_resolve_kq_alias(fd))) {
            errno = 0;
            return (cmd == F_GETFD) ? FD_CLOEXEC : 0;
        }
    }
#endif
    if (rc < 0 && cmd == CTB_F_DUPFD_CLOEXEC && (errno == EINVAL || errno == EBADF)) {
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
        {
            int real_kq = ctb_resolve_kq_alias(fd);
            if (ctb_is_kqueue_fd(real_kq)) {
                return ctb_register_kq_alias(real_kq);
            }
        }
#endif
        int nfd = ctb_raw_fcntl(fd, F_DUPFD, arg);
        if (nfd >= 0) {
            int flags = ctb_raw_fcntl(nfd, F_GETFD, 0);
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
            if (flags < 0 && errno == EBADF && ctb_is_kqueue_fd(nfd)) {
                errno = 0;
                return nfd;
            }
#endif
            if (flags < 0 || ctb_raw_fcntl(nfd, F_SETFD, flags | FD_CLOEXEC) < 0) {
                int saved = errno;
                close(nfd);
                errno = saved;
                return -1;
            }
        }
        return nfd;
    }
    return rc;
}

int ctb_unsetenv_unix2003(const char *name) CTB_ASM_SYM("unsetenv$UNIX2003");
int ctb_unsetenv_unix2003(const char *name) {
    typedef int (*fn_u2003_t)(const char *);
    typedef void (*fn_legacy_t)(const char *);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;
    fn_u2003_t native = (fn_u2003_t)ctb_lookup_libsystem(&s_u2003, "unsetenv$UNIX2003");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, name);
    }
    if (name == 0 || name[0] == '\0' || strchr(name, '=') != 0) {
        errno = EINVAL;
        return -1;
    }
    fn_legacy_t legacy = (fn_legacy_t)ctb_lookup_libsystem(&s_base, "unsetenv");
    if (legacy != 0) {
        CTB_DARWIN_CALL1_VOID(legacy, name);
    }
    return 0;
}

char *ctb_realpath_extsn(const char *path, char *resolved)
    CTB_ASM_SYM("realpath$DARWIN_EXTSN");
char *ctb_realpath_extsn(const char *path, char *resolved) {
    typedef char *(*fn_t)(const char *, char *);
    static void *volatile s_ext = 0;
    static void *volatile s_base = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_ext, "realpath$DARWIN_EXTSN");
    if (native != 0) {
        return CTB_DARWIN_CALL2(char *, native, path, resolved);
    }
    if (path == 0) {
        errno = EINVAL;
        return 0;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_base, "realpath");
    if (legacy == 0) {
        errno = ENOSYS;
        return 0;
    }
    if (resolved != 0) {
        return CTB_DARWIN_CALL2(char *, legacy, path, resolved);
    }
    char *alloc_buf = (char *)malloc(PATH_MAX);
    if (alloc_buf == 0) {
        errno = ENOMEM;
        return 0;
    }
    char *res = CTB_DARWIN_CALL2(char *, legacy, path, alloc_buf);
    if (res == 0) {
        int saved = errno;
        free(alloc_buf);
        errno = saved;
        return 0;
    }
    return res;
}

void ctb_syslog_extsn(int priority, const char *message, ...)
    CTB_ASM_SYM("syslog$DARWIN_EXTSN");
void ctb_syslog_extsn(int priority, const char *message, ...) {
    va_list ap;
    va_start(ap, message);
    vsyslog(priority, message, ap);
    va_end(ap);
}

#include "darwin_legacy_shim_inode64.c"
#include "darwin_legacy_shim_fs_clocks_pthread.c"
#include "darwin_legacy_shim_spawn_cf_bsd.c"
#include "darwin_legacy_shim_kevent_darwin7.c"
#include "darwin_legacy_shim_darwin1.c"
#include "darwin_legacy_shim_c99_math.c"
