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

/* ========================================================================== *
 * 5. `$INODE64` Stat, Statfs, Getmntinfo, & Dirent Translations (10.5+)      *
 * ========================================================================== */

struct ctb_stat_inode64 {
    int32_t  st_dev;
    uint16_t st_mode;
    uint16_t st_nlink;
    uint64_t st_ino;
    uint32_t st_uid;
    uint32_t st_gid;
    int32_t  st_rdev;
    int32_t  st_atime_sec;
    int32_t  st_atime_nsec;
    int32_t  st_mtime_sec;
    int32_t  st_mtime_nsec;
    int32_t  st_ctime_sec;
    int32_t  st_ctime_nsec;
    int32_t  st_birthtime_sec;
    int32_t  st_birthtime_nsec;
    int64_t  st_size;
    int64_t  st_blocks;
    int32_t  st_blksize;
    uint32_t st_flags;
    uint32_t st_gen;
    int32_t  st_lspare;
    int64_t  st_qspare[2];
};

static void ctb_convert_stat32_to_64(
    const struct ctb_darwin8_stat *src,
    struct ctb_stat_inode64 *dst
) {
    memset(dst, 0, sizeof(*dst));
    dst->st_dev = src->st_dev;
    dst->st_mode = src->st_mode;
    dst->st_nlink = src->st_nlink;
    dst->st_ino = (uint64_t)src->st_ino;
    dst->st_uid = src->st_uid;
    dst->st_gid = src->st_gid;
    dst->st_rdev = src->st_rdev;
    dst->st_atime_sec = src->st_atime_sec;
    dst->st_atime_nsec = src->st_atime_nsec;
    dst->st_mtime_sec = src->st_mtime_sec;
    dst->st_mtime_nsec = src->st_mtime_nsec;
    dst->st_ctime_sec = src->st_ctime_sec;
    dst->st_ctime_nsec = src->st_ctime_nsec;
    dst->st_birthtime_sec = src->st_ctime_sec;
    dst->st_birthtime_nsec = src->st_ctime_nsec;
    dst->st_size = src->st_size;
    dst->st_blocks = src->st_blocks;
    dst->st_blksize = src->st_blksize;
    dst->st_flags = src->st_flags;
    dst->st_gen = src->st_gen;
}

static void ctb_try_fill_birthtime(
    const char *path,
    int nofollow,
    struct ctb_stat_inode64 *dst
) {
    struct ctb_attrlist al;
    struct {
        uint32_t length;
        struct timespec crtime;
    } attrbuf;
    memset(&al, 0, sizeof(al));
    al.bitmapcount = CTB_ATTR_BIT_MAP_COUNT;
    al.commonattr = CTB_ATTR_CMN_CRTIME;
    unsigned long opts = nofollow ? CTB_FSOPT_NOFOLLOW : 0;
    if (getattrlist(path, &al, &attrbuf, sizeof(attrbuf), opts) == 0) {
        dst->st_birthtime_sec = (int32_t)attrbuf.crtime.tv_sec;
        dst->st_birthtime_nsec = (int32_t)attrbuf.crtime.tv_nsec;
    }
}

static int ctb_pre_darwin8_dev_is_hfs(int32_t dev) {
    static int volatile s_has_xattr = 0;
    int hx = __atomic_load_n(&s_has_xattr, __ATOMIC_ACQUIRE);
    if (hx == 0) {
        static void *volatile s_gx = 0;
        hx = (ctb_lookup_libsystem(&s_gx, "getxattr") != 0) ? 1 : -1;
        __atomic_store_n(&s_has_xattr, hx, __ATOMIC_RELEASE);
    }
    if (hx > 0) {
        return 0;
    }
    struct ctb_hfs_dev_slot {
        int32_t dev;
        int8_t  state; /* 0 = empty, 1 = hfs, -1 = other */
    };
    static struct ctb_hfs_dev_slot s_cache[16];
    static volatile uint8_t s_cache_lk = 0;

    while (__atomic_test_and_set(&s_cache_lk, __ATOMIC_ACQUIRE)) {}
    int empty_slot = 0;
    for (int i = 0; i < 16; i++) {
        if (s_cache[i].state != 0 && s_cache[i].dev == dev) {
            int hit = (s_cache[i].state > 0);
            __atomic_clear(&s_cache_lk, __ATOMIC_RELEASE);
            return hit;
        }
        if (s_cache[i].state == 0) {
            empty_slot = i;
        }
    }
    __atomic_clear(&s_cache_lk, __ATOMIC_RELEASE);

    /*
     * Query mounted filesystems via `getfsstat(..., MNT_NOWAIT=2)` so we never
     * follow dangling symlinks or touch vnode access times.
     */
    struct ctb_mount_probe {
        int16_t  f_otype;
        int16_t  f_oflags;
        int32_t  f_bsize;
        int32_t  f_iosize;
        int32_t  f_blocks;
        int32_t  f_bfree;
        int32_t  f_bavail;
        int32_t  f_files;
        int32_t  f_ffree;
        int32_t  f_fsid[2];
        uint32_t f_owner;
        int16_t  f_reserved1;
        int16_t  f_type;
        int32_t  f_flags;
        int32_t  f_reserved2[2];
        char     f_fstypename[15];
        char     f_mntonname[90];
        char     f_mntfromname[90];
        char     f_reserved3;
        int32_t  f_reserved4[4];
    };
    typedef int (*gfs_fn)(struct ctb_mount_probe *, int, int);
    static void *volatile s_gfs = 0;
    int saved_err = errno;
    int is_hfs = 0;
    int matched = 0;
    gfs_fn gfs = (gfs_fn)ctb_lookup_libsystem(&s_gfs, "getfsstat");
    if (gfs != 0) {
        struct ctb_mount_probe mounts[32];
        memset(mounts, 0, sizeof(mounts));
        int n = CTB_DARWIN_CALL3(int, gfs, mounts, (int)sizeof(mounts), 2);
        if (n > 32) {
            n = 32;
        }
        for (int i = 0; i < n; i++) {
            if (mounts[i].f_fsid[0] == dev) {
                matched = 1;
                is_hfs = (strncmp(mounts[i].f_fstypename, "hfs", 4) == 0);
                break;
            }
        }
    }
    errno = saved_err;
    if (matched) {
        while (__atomic_test_and_set(&s_cache_lk, __ATOMIC_ACQUIRE)) {}
        s_cache[empty_slot].dev = dev;
        s_cache[empty_slot].state = is_hfs ? 1 : -1;
        __atomic_clear(&s_cache_lk, __ATOMIC_RELEASE);
    }
    return is_hfs;
}

static int ctb_is_pre_darwin8_non_hfs(int32_t dev) {
    static int volatile s_has_xattr = 0;
    int hx = __atomic_load_n(&s_has_xattr, __ATOMIC_RELAXED);
    if (hx == 0) {
        static void *volatile s_gx = 0;
        hx = (ctb_lookup_libsystem(&s_gx, "getxattr") != 0) ? 1 : -1;
        __atomic_store_n(&s_has_xattr, hx, __ATOMIC_RELEASE);
    }
    if (hx > 0) {
        /* Darwin 8+ (10.4+) supports `FSOPT_NOFOLLOW` in `setattrlist` and
         * rejects non-HFS volumes cleanly in the kernel. */
        return 0;
    }
    return !ctb_pre_darwin8_dev_is_hfs(dev);
}

static void ctb_normalize_pre_darwin8_hfs_stat(struct ctb_stat_inode64 *dst) {
    /*
     * Pre-Darwin-8 (Mac OS X 10.0–10.3.9) HFS+ stores 1-second catalog
     * timestamps (`tv_nsec == 0` after `utimes`/`futimes`/`setattrlist` or
     * vnode eviction), but `hfs_write` transiently populates `c_mtime` in
     * memory via `microtime()`. Zero subsecond fields on pre-Darwin-8 HFS+
     * volumes so `stat` matches Darwin 8+ HFS+ 1-second semantics consistently.
     */
    if (ctb_pre_darwin8_dev_is_hfs(dst->st_dev)) {
        dst->st_atime_nsec = 0;
        dst->st_mtime_nsec = 0;
        dst->st_ctime_nsec = 0;
        dst->st_birthtime_nsec = 0;
    }
}

/* Pre-Darwin-8 XNU HFS+ `hfs_vnop_lookup` returns `ENOENT` instead of POSIX
 * `ENAMETOOLONG` during `stat`/`lstat` when a path component exceeds HFS+'s
 * 255-UTF-16-unit (`HFSUniStr255` / `NAME_MAX`) limit. Following POSIX
 * left-to-right `namei` path resolution, normalize `ENOENT` -> `ENAMETOOLONG`
 * only when the parent directory prefix immediately preceding the first
 * overlong component actually exists and is a directory (`S_ISDIR`). */
static int ctb_path_has_overlong_component(
    const char *path,
    int (*stat_fn)(const char *, struct ctb_darwin8_stat *)
) {
    if (path == 0 || stat_fn == 0) {
        return 0;
    }
    const unsigned char *base = (const unsigned char *)path;
    const unsigned char *p = base;
    while (*p != '\0') {
        while (*p == '/') {
            p++;
        }
        const unsigned char *comp_start = p;
        size_t utf16_units = 0;
        size_t raw_bytes = 0;
        int overlong = 0;
        while (*p != '\0' && *p != '/') {
            unsigned char b = *p;
            raw_bytes++;
            if ((b & 0x80u) == 0) {
                utf16_units += 1;
                p += 1;
            } else if ((b & 0xE0u) == 0xC0u && (p[1] & 0xC0u) == 0x80u) {
                utf16_units += 1;
                p += 2;
            } else if ((b & 0xF0u) == 0xE0u && (p[1] & 0xC0u) == 0x80u
                       && (p[2] & 0xC0u) == 0x80u) {
                utf16_units += 1;
                p += 3;
            } else if ((b & 0xF8u) == 0xF0u && (p[1] & 0xC0u) == 0x80u
                       && (p[2] & 0xC0u) == 0x80u && (p[3] & 0xC0u) == 0x80u) {
                utf16_units += 2;
                p += 4;
            } else {
                utf16_units += 1;
                p += 1;
            }
            if (utf16_units > 255u || raw_bytes > 1023u) {
                overlong = 1;
            }
        }
        if (overlong) {
            int saved_err = errno;
            size_t prefix_len = (size_t)(comp_start - base);
            while (prefix_len > 1u && base[prefix_len - 1u] == '/') {
                prefix_len--;
            }
            char parent_stack[1024];
            char *parent_heap = 0;
            const char *parent_path = ".";
            if (prefix_len > 0u) {
                char *buf = parent_stack;
                if (prefix_len + 1u > sizeof(parent_stack)) {
                    parent_heap = (char *)malloc(prefix_len + 1u);
                    if (parent_heap == 0) {
                        errno = saved_err;
                        return 0;
                    }
                    buf = parent_heap;
                }
                memcpy(buf, base, prefix_len);
                buf[prefix_len] = '\0';
                parent_path = buf;
            }
            struct ctb_darwin8_stat parent_st;
            int parent_ok = (CTB_DARWIN_CALL2(int, stat_fn, parent_path, &parent_st) == 0)
                && ((parent_st.st_mode & 0170000u) == 0040000u);
            if (parent_heap != 0) {
                free(parent_heap);
            }
            errno = saved_err;
            return parent_ok ? 1 : 0;
        }
    }
    return 0;
}

int ctb_stat_inode64(const char *path, struct ctb_stat_inode64 *buf)
    CTB_ASM_SYM("stat$INODE64");
int ctb_stat_inode64(const char *path, struct ctb_stat_inode64 *buf) {
    typedef int (*fn64_t)(const char *, struct ctb_stat_inode64 *);
    typedef int (*fn32_t)(const char *, struct ctb_darwin8_stat *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "stat$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "stat");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_stat st32;
    if (CTB_DARWIN_CALL2(int, legacy, path, &st32) != 0) {
        if (errno == ENOENT && ctb_path_has_overlong_component(path, legacy)) {
            errno = ENAMETOOLONG;
        }
        return -1;
    }
    ctb_convert_stat32_to_64(&st32, buf);
    if (path != 0) {
        int saved_err = errno;
        ctb_try_fill_birthtime(path, 0, buf);
        errno = saved_err;
    }
    ctb_normalize_pre_darwin8_hfs_stat(buf);
    return 0;
}

int ctb_lstat_inode64(const char *path, struct ctb_stat_inode64 *buf)
    CTB_ASM_SYM("lstat$INODE64");
int ctb_lstat_inode64(const char *path, struct ctb_stat_inode64 *buf) {
    typedef int (*fn64_t)(const char *, struct ctb_stat_inode64 *);
    typedef int (*fn32_t)(const char *, struct ctb_darwin8_stat *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "lstat$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "lstat");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_stat st32;
    if (CTB_DARWIN_CALL2(int, legacy, path, &st32) != 0) {
        static void *volatile s_stat32 = 0;
        fn32_t stat_legacy = (fn32_t)ctb_lookup_libsystem(&s_stat32, "stat");
        if (stat_legacy == 0) {
            stat_legacy = legacy;
        }
        if (errno == ENOENT && ctb_path_has_overlong_component(path, stat_legacy)) {
            errno = ENAMETOOLONG;
        }
        return -1;
    }
    ctb_convert_stat32_to_64(&st32, buf);
    if (path != 0) {
        int saved_err = errno;
        ctb_try_fill_birthtime(path, 1, buf);
        errno = saved_err;
    }
    ctb_normalize_pre_darwin8_hfs_stat(buf);
    return 0;
}

int ctb_fstat_inode64(int fd, struct ctb_stat_inode64 *buf)
    CTB_ASM_SYM("fstat$INODE64");
int ctb_fstat_inode64(int fd, struct ctb_stat_inode64 *buf) {
    typedef int (*fn64_t)(int, struct ctb_stat_inode64 *);
    static void *volatile s_fn64 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "fstat$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, fd, buf);
    }
    if (buf == 0) {
        errno = EFAULT;
        return -1;
    }
    struct ctb_darwin8_stat st32;
    if (ctb_raw_fstat32(fd, &st32) != 0) {
        return -1;
    }
    ctb_convert_stat32_to_64(&st32, buf);
    int saved_err = errno;
    char pathbuf[PATH_MAX];
    if (ctb_get_fd_path(fd, pathbuf) == 0) {
        if (ctb_raw_lstat32(pathbuf, &st32) == 0
            && st32.st_dev == buf->st_dev
            && (uint64_t)st32.st_ino == buf->st_ino) {
            ctb_try_fill_birthtime(pathbuf, 1, buf);
        }
    }
    errno = saved_err;
    ctb_normalize_pre_darwin8_hfs_stat(buf);
    return 0;
}

/* Darwin 8 `struct statfs` (empirically verified 256/272-byte layout) */
struct ctb_darwin8_statfs {
    int16_t  f_otype;
    int16_t  f_oflags;
    int32_t  f_bsize;
    int32_t  f_iosize;
    int32_t  f_blocks;
    int32_t  f_bfree;
    int32_t  f_bavail;
    int32_t  f_files;
    int32_t  f_ffree;
    int32_t  f_fsid[2];
    uint32_t f_owner;
    int16_t  f_reserved1;
    int16_t  f_type;
    int32_t  f_flags;
    int32_t  f_reserved2[2];
    char     f_fstypename[15];
    char     f_mntonname[90];
    char     f_mntfromname[90];
    char     f_reserved3;
    int32_t  f_reserved4[4];
};

struct ctb_statfs_inode64 {
    uint32_t f_bsize;
    int32_t  f_iosize;
    uint64_t f_blocks;
    uint64_t f_bfree;
    uint64_t f_bavail;
    uint64_t f_files;
    uint64_t f_ffree;
    int32_t  f_fsid[2];
    uint32_t f_owner;
    uint32_t f_type;
    uint32_t f_flags;
    uint32_t f_fssubtype;
    char     f_fstypename[16];
    char     f_mntonname[1024];
    char     f_mntfromname[1024];
    uint32_t f_flags_ext;
    uint32_t f_reserved[7];
};

static void ctb_convert_statfs32_to_64(
    const struct ctb_darwin8_statfs *src,
    struct ctb_statfs_inode64 *dst
) {
    memset(dst, 0, sizeof(*dst));
    dst->f_bsize = (uint32_t)src->f_bsize;
    dst->f_iosize = src->f_iosize;
    dst->f_blocks = (uint64_t)(uint32_t)src->f_blocks;
    dst->f_bfree = (uint64_t)(uint32_t)src->f_bfree;
    dst->f_bavail = (src->f_bavail < 0) ? 0 : (uint64_t)(uint32_t)src->f_bavail;
    dst->f_files = (uint64_t)(uint32_t)src->f_files;
    dst->f_ffree = (uint64_t)(uint32_t)src->f_ffree;
    dst->f_fsid[0] = src->f_fsid[0];
    dst->f_fsid[1] = src->f_fsid[1];
    dst->f_owner = src->f_owner;
    dst->f_type = (uint32_t)(uint16_t)src->f_type;
    dst->f_flags = (uint32_t)src->f_flags;
    dst->f_fssubtype = (uint32_t)(uint16_t)src->f_reserved1;
    memcpy(dst->f_fstypename, src->f_fstypename, 15);
    dst->f_fstypename[15] = '\0';
    memcpy(dst->f_mntonname, src->f_mntonname, 90);
    dst->f_mntonname[90] = '\0';
    memcpy(dst->f_mntfromname, src->f_mntfromname, 90);
    dst->f_mntfromname[90] = '\0';
}

int ctb_statfs_inode64(const char *path, struct ctb_statfs_inode64 *buf)
    CTB_ASM_SYM("statfs$INODE64");
int ctb_statfs_inode64(const char *path, struct ctb_statfs_inode64 *buf) {
    typedef int (*fn64_t)(const char *, struct ctb_statfs_inode64 *);
    typedef int (*fn32_t)(const char *, struct ctb_darwin8_statfs *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "statfs$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "statfs");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_statfs raw;
    memset(&raw, 0, sizeof(raw));
    if (CTB_DARWIN_CALL2(int, legacy, path, &raw) != 0) {
        return -1;
    }
    ctb_convert_statfs32_to_64(&raw, buf);
    return 0;
}

int ctb_fstatfs_inode64(int fd, struct ctb_statfs_inode64 *buf)
    CTB_ASM_SYM("fstatfs$INODE64");
int ctb_fstatfs_inode64(int fd, struct ctb_statfs_inode64 *buf) {
    typedef int (*fn64_t)(int, struct ctb_statfs_inode64 *);
    typedef int (*fn32_t)(int, struct ctb_darwin8_statfs *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "fstatfs$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, fd, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "fstatfs");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_statfs raw;
    memset(&raw, 0, sizeof(raw));
    if (CTB_DARWIN_CALL2(int, legacy, fd, &raw) != 0) {
        return -1;
    }
    ctb_convert_statfs32_to_64(&raw, buf);
    return 0;
}

int ctb_getfsstat_inode64(struct ctb_statfs_inode64 *buf, int bufsize, int flags)
    CTB_ASM_SYM("getfsstat$INODE64");
int ctb_getfsstat_inode64(struct ctb_statfs_inode64 *buf, int bufsize, int flags) {
    typedef int (*fn64_t)(struct ctb_statfs_inode64 *, int, int);
    typedef int (*fn32_t)(struct ctb_darwin8_statfs *, int, int);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "getfsstat$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, buf, bufsize, flags);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "getfsstat");
    if (legacy == 0) {
        errno = ENOSYS;
        return -1;
    }
    if (buf == 0 || bufsize <= 0) {
        return CTB_DARWIN_CALL3(int, legacy, 0, 0, flags);
    }
    int cap = bufsize / (int)sizeof(struct ctb_statfs_inode64);
    if (cap <= 0) {
        return 0;
    }
    int raw_bytes = cap * (int)sizeof(struct ctb_darwin8_statfs);
    struct ctb_darwin8_statfs *raw_arr =
        (struct ctb_darwin8_statfs *)calloc((size_t)cap, sizeof(struct ctb_darwin8_statfs));
    if (raw_arr == 0) {
        errno = ENOMEM;
        return -1;
    }
    int count = CTB_DARWIN_CALL3(int, legacy, raw_arr, raw_bytes, flags);
    if (count > 0) {
        int limit = (count < cap) ? count : cap;
        for (int i = 0; i < limit; i++) {
            ctb_convert_statfs32_to_64(&raw_arr[i], &buf[i]);
        }
    }
    int saved = errno;
    free(raw_arr);
    errno = saved;
    return count;
}

int ctb_getmntinfo_inode64(struct ctb_statfs_inode64 **mntbufp, int flags)
    CTB_ASM_SYM("getmntinfo$INODE64");
int ctb_getmntinfo_inode64(struct ctb_statfs_inode64 **mntbufp, int flags) {
    typedef int (*fn64_t)(struct ctb_statfs_inode64 **, int);
    static void *volatile s_fn64 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "getmntinfo$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, mntbufp, flags);
    }
    if (mntbufp == 0) {
        errno = EFAULT;
        return 0;
    }
    static struct ctb_statfs_inode64 *s_mntbuf = 0;
    static int s_mntcap = 0;
    int needed = ctb_getfsstat_inode64(0, 0, flags);
    if (needed <= 0) {
        *mntbufp = 0;
        return (needed < 0) ? 0 : needed;
    }
    int alloc_cap = needed + 4;
    if (alloc_cap > s_mntcap) {
        struct ctb_statfs_inode64 *nb = (struct ctb_statfs_inode64 *)realloc(
            s_mntbuf,
            (size_t)alloc_cap * sizeof(struct ctb_statfs_inode64)
        );
        if (nb == 0) {
            *mntbufp = 0;
            return 0;
        }
        s_mntbuf = nb;
        s_mntcap = alloc_cap;
    }
    int got = ctb_getfsstat_inode64(
        s_mntbuf,
        s_mntcap * (int)sizeof(struct ctb_statfs_inode64),
        flags
    );
    if (got < 0) {
        *mntbufp = 0;
        return 0;
    }
    *mntbufp = s_mntbuf;
    return got;
}

/* Directory stream wrapper (`DIR*`) for 32-bit -> 64-bit `dirent` and `fdopendir` */
#pragma pack(4)
struct ctb_darwin8_dirent {
    uint32_t d_ino;
    uint16_t d_reclen;
    uint8_t  d_type;
    uint8_t  d_namlen;
    char     d_name[256];
};
#pragma pack()

struct ctb_dirent_inode64 {
    uint64_t d_ino;
    uint64_t d_seekoff;
    uint16_t d_reclen;
    uint16_t d_namlen;
    uint8_t  d_type;
    char     d_name[1024];
};

#define CTB_DIR_WRAP_MAGIC 0x43544244u /* 'CTBD' */

struct ctb_dir_wrap {
    uint32_t magic;
    void    *raw_dir;
    int      owned_fd;
    int      raw_is_inode64;
    struct ctb_dirent_inode64 entry_buf;
};

static int ctb_is_dir_wrap(const void *dirp) {
    return dirp != 0 && *(const uint32_t *)dirp == CTB_DIR_WRAP_MAGIC;
}

static void ctb_convert_dirent32_to_64(
    const struct ctb_darwin8_dirent *src,
    struct ctb_dirent_inode64 *dst
) {
    dst->d_ino = (uint64_t)src->d_ino;
    dst->d_seekoff = 0;
    uint16_t nlen = (uint16_t)src->d_namlen;
    if (nlen > 255) {
        nlen = 255;
    }
    dst->d_namlen = nlen;
    dst->d_type = src->d_type;
    if (dst->d_type == 8u) {
        /*
         * Pre-Darwin-7 (Mac OS X 10.0–10.2 / Rhapsody) HFS+ stores symbolic
         * links as catalog file records (`'slnk'`/`'rhap'`), causing `readdir`
         * in `xnu-103` to report `d_type = DT_REG (8)` for symlinks. Report
         * `DT_UNKNOWN (0)` on pre-Darwin-7 so callers (`DirEntry::file_type`,
         * `walkdir`, `remove_dir_all`) confirm via `lstat`.
         */
        static int volatile s_pre_d7 = 0;
        int pd7 = __atomic_load_n(&s_pre_d7, __ATOMIC_RELAXED);
        if (pd7 == 0) {
            static void *volatile s_dl = 0;
            pd7 = (ctb_lookup_libsystem(&s_dl, "dlopen") == 0) ? 1 : -1;
            __atomic_store_n(&s_pre_d7, pd7, __ATOMIC_RELEASE);
        }
        if (pd7 > 0) {
            dst->d_type = 0u;
        }
    }
    memcpy(dst->d_name, src->d_name, nlen);
    dst->d_name[nlen] = '\0';
    dst->d_reclen = (uint16_t)(offsetof(struct ctb_dirent_inode64, d_name) + nlen + 1);
}

static void *ctb_opendir_impl(const char *path) {
    typedef void *(*fn_t)(const char *);
    static void *volatile s_in64_u2003 = 0;
    static void *volatile s_in64 = 0;
    static void *volatile s_base = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_in64_u2003, "opendir$INODE64$UNIX2003");
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_in64, "opendir$INODE64");
    }
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, path);
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_base, "opendir");
    if (legacy == 0) {
        errno = ENOSYS;
        return 0;
    }
    void *raw = CTB_DARWIN_CALL1(void *, legacy, path);
    if (raw == 0) {
        return 0;
    }
    struct ctb_dir_wrap *wrap =
        (struct ctb_dir_wrap *)calloc(1, sizeof(struct ctb_dir_wrap));
    if (wrap == 0) {
        typedef int (*close_fn)(void *);
        static void *volatile s_close = 0;
        close_fn cfn = (close_fn)ctb_lookup_libsystem(&s_close, "closedir");
        if (cfn != 0) {
            (void)CTB_DARWIN_CALL1(int, cfn, raw);
        }
        errno = ENOMEM;
        return 0;
    }
    wrap->magic = CTB_DIR_WRAP_MAGIC;
    wrap->raw_dir = raw;
    wrap->owned_fd = -1;
    wrap->raw_is_inode64 = 0;
    return wrap;
}

void *ctb_opendir_inode64(const char *path) CTB_ASM_SYM("opendir$INODE64");
void *ctb_opendir_inode64(const char *path) {
    return ctb_opendir_impl(path);
}

void *ctb_opendir_inode64_u2003(const char *path)
    CTB_ASM_SYM("opendir$INODE64$UNIX2003");
void *ctb_opendir_inode64_u2003(const char *path) {
    return ctb_opendir_impl(path);
}

static void *ctb_fdopendir_impl(int fd) {
    typedef void *(*fdopen_fn)(int);
    static void *volatile s_fd64_u2003 = 0;
    static void *volatile s_fd64 = 0;
    fdopen_fn native =
        (fdopen_fn)ctb_lookup_libsystem(&s_fd64_u2003, "fdopendir$INODE64$UNIX2003");
    if (native == 0) {
        native = (fdopen_fn)ctb_lookup_libsystem(&s_fd64, "fdopendir$INODE64");
    }
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, fd);
    }

    /* Pre-10.10 fallback: resolve path via F_GETPATH / fd-path table, open a
     * directory stream, and retain ownership of `fd` inside `ctb_dir_wrap`
     * until `closedir`! */
    char pathbuf[PATH_MAX];
    if (ctb_get_fd_path(fd, pathbuf) != 0) {
        return 0;
    }

    typedef void *(*open_fn)(const char *);
    static void *volatile s_op64_u2003 = 0;
    static void *volatile s_op64 = 0;
    static void *volatile s_op32 = 0;
    open_fn op64 =
        (open_fn)ctb_lookup_libsystem(&s_op64_u2003, "opendir$INODE64$UNIX2003");
    if (op64 == 0) {
        op64 = (open_fn)ctb_lookup_libsystem(&s_op64, "opendir$INODE64");
    }
    int is_in64 = 0;
    void *raw = 0;
    if (op64 != 0) {
        raw = CTB_DARWIN_CALL1(void *, op64, pathbuf);
        is_in64 = 1;
    } else {
        open_fn op32 = (open_fn)ctb_lookup_libsystem(&s_op32, "opendir");
        if (op32 == 0) {
            errno = ENOSYS;
            return 0;
        }
        raw = CTB_DARWIN_CALL1(void *, op32, pathbuf);
    }
    if (raw == 0) {
        return 0;
    }
    struct ctb_dir_wrap *wrap =
        (struct ctb_dir_wrap *)calloc(1, sizeof(struct ctb_dir_wrap));
    if (wrap == 0) {
        typedef int (*close_fn)(void *);
        static void *volatile s_close = 0;
        close_fn cfn = (close_fn)ctb_lookup_libsystem(&s_close, "closedir");
        if (cfn != 0) {
            (void)CTB_DARWIN_CALL1(int, cfn, raw);
        }
        errno = ENOMEM;
        return 0;
    }
    wrap->magic = CTB_DIR_WRAP_MAGIC;
    wrap->raw_dir = raw;
    wrap->owned_fd = fd;
    wrap->raw_is_inode64 = is_in64;
    return wrap;
}

void *ctb_fdopendir_inode64(int fd) CTB_ASM_SYM("fdopendir$INODE64");
void *ctb_fdopendir_inode64(int fd) {
    return ctb_fdopendir_impl(fd);
}

void *ctb_fdopendir_inode64_u2003(int fd)
    CTB_ASM_SYM("fdopendir$INODE64$UNIX2003");
void *ctb_fdopendir_inode64_u2003(int fd) {
    return ctb_fdopendir_impl(fd);
}

void *fdopendir(int fd) {
    return ctb_fdopendir_impl(fd);
}

struct ctb_dirent_inode64 *ctb_readdir_inode64(void *dirp)
    CTB_ASM_SYM("readdir$INODE64");
struct ctb_dirent_inode64 *ctb_readdir_inode64(void *dirp) {
    typedef struct ctb_dirent_inode64 *(*fn64_t)(void *);
    typedef struct ctb_darwin8_dirent *(*fn32_t)(void *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;

    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        if (wrap->raw_is_inode64) {
            fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "readdir$INODE64");
            return (native != 0) ? CTB_DARWIN_CALL1(struct ctb_dirent_inode64 *, native, wrap->raw_dir) : 0;
        }
        fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "readdir");
        if (legacy == 0) {
            errno = ENOSYS;
            return 0;
        }
        struct ctb_darwin8_dirent *d32 = CTB_DARWIN_CALL1(struct ctb_darwin8_dirent *, legacy, wrap->raw_dir);
        if (d32 == 0) {
            return 0;
        }
        ctb_convert_dirent32_to_64(d32, &wrap->entry_buf);
        return &wrap->entry_buf;
    }

    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "readdir$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL1(struct ctb_dirent_inode64 *, native, dirp);
    }
    errno = EBADF;
    return 0;
}

int ctb_readdir_r_inode64(
    void *dirp,
    struct ctb_dirent_inode64 *entry,
    struct ctb_dirent_inode64 **result
) CTB_ASM_SYM("readdir_r$INODE64");
int ctb_readdir_r_inode64(
    void *dirp,
    struct ctb_dirent_inode64 *entry,
    struct ctb_dirent_inode64 **result
) {
    typedef int (*fn64_t)(
        void *,
        struct ctb_dirent_inode64 *,
        struct ctb_dirent_inode64 **
    );
    typedef int (*fn32_t)(
        void *,
        struct ctb_darwin8_dirent *,
        struct ctb_darwin8_dirent **
    );
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;

    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        if (wrap->raw_is_inode64) {
            fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "readdir_r$INODE64");
            return (native != 0) ? CTB_DARWIN_CALL3(int, native, wrap->raw_dir, entry, result) : ENOSYS;
        }
        fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "readdir_r");
        if (legacy == 0) {
            typedef struct ctb_darwin8_dirent *(*rd32_t)(void *);
            static void *volatile s_rd32 = 0;
            static pthread_mutex_t s_readdir_r_mutex = PTHREAD_MUTEX_INITIALIZER;
            rd32_t rd32 = (rd32_t)ctb_lookup_libsystem(&s_rd32, "readdir");
            if (rd32 == 0) {
                return ENOSYS;
            }
            pthread_mutex_lock(&s_readdir_r_mutex);
            errno = 0;
            struct ctb_darwin8_dirent *d32 =
                CTB_DARWIN_CALL1(struct ctb_darwin8_dirent *, rd32, wrap->raw_dir);
            int rd_err = errno;
            if (d32 == 0) {
                pthread_mutex_unlock(&s_readdir_r_mutex);
                if (result != 0) {
                    *result = 0;
                }
                return rd_err;
            }
            ctb_convert_dirent32_to_64(d32, entry);
            pthread_mutex_unlock(&s_readdir_r_mutex);
            if (result != 0) {
                *result = entry;
            }
            return 0;
        }
        struct ctb_darwin8_dirent tmp32;
        struct ctb_darwin8_dirent *res32 = 0;
        int rc = CTB_DARWIN_CALL3(int, legacy, wrap->raw_dir, &tmp32, &res32);
        if (rc != 0) {
            if (result != 0) {
                *result = 0;
            }
            return rc;
        }
        if (res32 == 0) {
            if (result != 0) {
                *result = 0;
            }
            return 0;
        }
        ctb_convert_dirent32_to_64(res32, entry);
        if (result != 0) {
            *result = entry;
        }
        return 0;
    }

    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "readdir_r$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, dirp, entry, result);
    }
    return EBADF;
}

int ctb_closedir_u2003(void *dirp) CTB_ASM_SYM("closedir$UNIX2003");
int ctb_closedir_u2003(void *dirp) {
    typedef int (*fn_t)(void *);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;
    fn_t raw_close = (fn_t)ctb_lookup_libsystem(&s_u2003, "closedir$UNIX2003");
    if (raw_close == 0) {
        raw_close = (fn_t)ctb_lookup_libsystem(&s_base, "closedir");
    }
    if (raw_close == 0) {
        errno = ENOSYS;
        return -1;
    }
    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        void *raw = wrap->raw_dir;
        int fd = wrap->owned_fd;
        wrap->magic = 0;
        free(wrap);
        int rc = CTB_DARWIN_CALL1(int, raw_close, raw);
        if (fd >= 0) {
            int close_rc = close(fd);
            if (rc == 0 && close_rc != 0) {
                rc = close_rc;
            }
        }
        return rc;
    }
    return CTB_DARWIN_CALL1(int, raw_close, dirp);
}

static void ctb_rewinddir_impl(void *dirp) {
    typedef void (*fn_t)(void *);
    static void *volatile s_in64_u2003 = 0;
    static void *volatile s_in64 = 0;
    static void *volatile s_base = 0;
    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        if (!wrap->raw_is_inode64) {
            fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_base, "rewinddir");
            if (legacy != 0) {
                CTB_DARWIN_CALL1_VOID(legacy, wrap->raw_dir);
            }
            return;
        }
        dirp = wrap->raw_dir;
    }
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_in64_u2003, "rewinddir$INODE64$UNIX2003");
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_in64, "rewinddir$INODE64");
    }
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_base, "rewinddir");
    }
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, dirp);
    }
}

void ctb_rewinddir_inode64(void *dirp) CTB_ASM_SYM("rewinddir$INODE64");
void ctb_rewinddir_inode64(void *dirp) {
    ctb_rewinddir_impl(dirp);
}

void ctb_rewinddir_inode64_u2003(void *dirp)
    CTB_ASM_SYM("rewinddir$INODE64$UNIX2003");
void ctb_rewinddir_inode64_u2003(void *dirp) {
    ctb_rewinddir_impl(dirp);
}

static void ctb_seekdir_impl(void *dirp, long loc) {
    typedef void (*fn_t)(void *, long);
    static void *volatile s_in64_u2003 = 0;
    static void *volatile s_in64 = 0;
    static void *volatile s_base = 0;
    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        if (!wrap->raw_is_inode64) {
            fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_base, "seekdir");
            if (legacy != 0) {
                CTB_DARWIN_CALL2_VOID(legacy, wrap->raw_dir, loc);
            }
            return;
        }
        dirp = wrap->raw_dir;
    }
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_in64_u2003, "seekdir$INODE64$UNIX2003");
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_in64, "seekdir$INODE64");
    }
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_base, "seekdir");
    }
    if (native != 0) {
        CTB_DARWIN_CALL2_VOID(native, dirp, loc);
    }
}

void ctb_seekdir_inode64(void *dirp, long loc) CTB_ASM_SYM("seekdir$INODE64");
void ctb_seekdir_inode64(void *dirp, long loc) {
    ctb_seekdir_impl(dirp, loc);
}

void ctb_seekdir_inode64_u2003(void *dirp, long loc)
    CTB_ASM_SYM("seekdir$INODE64$UNIX2003");
void ctb_seekdir_inode64_u2003(void *dirp, long loc) {
    ctb_seekdir_impl(dirp, loc);
}

static long ctb_telldir_impl(void *dirp) {
    typedef long (*fn_t)(void *);
    static void *volatile s_in64_u2003 = 0;
    static void *volatile s_in64 = 0;
    static void *volatile s_base = 0;
    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        if (!wrap->raw_is_inode64) {
            fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_base, "telldir");
            return (legacy != 0) ? CTB_DARWIN_CALL1(long, legacy, wrap->raw_dir) : -1;
        }
        dirp = wrap->raw_dir;
    }
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_in64_u2003, "telldir$INODE64$UNIX2003");
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_in64, "telldir$INODE64");
    }
    if (native == 0) {
        native = (fn_t)ctb_lookup_libsystem(&s_base, "telldir");
    }
    return (native != 0) ? CTB_DARWIN_CALL1(long, native, dirp) : -1;
}

long ctb_telldir_inode64(void *dirp) CTB_ASM_SYM("telldir$INODE64");
long ctb_telldir_inode64(void *dirp) {
    return ctb_telldir_impl(dirp);
}

long ctb_telldir_inode64_u2003(void *dirp)
    CTB_ASM_SYM("telldir$INODE64$UNIX2003");
long ctb_telldir_inode64_u2003(void *dirp) {
    return ctb_telldir_impl(dirp);
}

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
/*
 * Rust's `libc` omits `$INODE64` on `opendir` / `rewinddir` / `seekdir` /
 * `telldir` and `$UNIX2003` on `closedir` for `target_arch = "powerpc"`, while
 * still routing `readdir` / `readdir_r` to `*$INODE64`. Forward the un-suffixed
 * entry points to our `ctb_dir_wrap`-aware implementations so `DIR*` handles
 * stay consistent on both Mac OS X 10.4 Tiger and 10.5 Leopard.
 */
void *opendir(const char *path) {
    return ctb_opendir_impl(path);
}

int closedir(void *dirp) {
    return ctb_closedir_u2003(dirp);
}

void rewinddir(void *dirp) {
    ctb_rewinddir_impl(dirp);
}

void seekdir(void *dirp, long loc) {
    ctb_seekdir_impl(dirp, loc);
}

long telldir(void *dirp) {
    return ctb_telldir_impl(dirp);
}
#endif

int dirfd(void *dirp) {
    if (dirp == 0) {
        errno = EINVAL;
        return -1;
    }
    if (ctb_is_dir_wrap(dirp)) {
        const struct ctb_dir_wrap *wrap = (const struct ctb_dir_wrap *)dirp;
        if (wrap->owned_fd >= 0) {
            return wrap->owned_fd;
        }
        dirp = wrap->raw_dir;
    }
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dirfd");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, dirp);
    }
    /* Classic BSD/Darwin `struct _telldir` / `DIR` stores `__dd_fd` at offset 0. */
    return *(const int *)dirp;
}

/* ========================================================================== *
 * 6. POSIX.1-2008 `*at` Filesystem Functions (10.10+)                        *
 * ========================================================================== */

#define CTB_AT_FDCWD            (-2)
#define CTB_AT_EACCESS          0x0010
#define CTB_AT_SYMLINK_NOFOLLOW 0x0020
#define CTB_AT_SYMLINK_FOLLOW   0x0040
#define CTB_AT_REMOVEDIR        0x0080

static int ctb_resolve_at_path(int fd, const char *path, char out_buf[PATH_MAX]) {
    if (path == 0) {
        errno = EFAULT;
        return -1;
    }
    if (path[0] == '/' || fd == CTB_AT_FDCWD) {
        size_t len = strlen(path);
        if (len >= PATH_MAX) {
            errno = ENAMETOOLONG;
            return -1;
        }
        memcpy(out_buf, path, len + 1);
        return 0;
    }
    char base[PATH_MAX];
    if (ctb_get_fd_path(fd, base) != 0) {
        return -1;
    }
    size_t blen = strlen(base);
    size_t plen = strlen(path);
    if (plen == 0) {
        memcpy(out_buf, base, blen + 1);
        return 0;
    }
    int need_slash = (blen > 0 && base[blen - 1] != '/');
    size_t total = blen + (size_t)need_slash + plen;
    if (total >= PATH_MAX) {
        errno = ENAMETOOLONG;
        return -1;
    }
    memcpy(out_buf, base, blen);
    size_t pos = blen;
    if (need_slash) {
        out_buf[pos++] = '/';
    }
    memcpy(out_buf + pos, path, plen + 1);
    return 0;
}

int openat(int dirfd, const char *path, int oflag, ...) {
    mode_t mode = 0;
    if ((oflag & O_CREAT) != 0) {
        va_list ap;
        va_start(ap, oflag);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
    }
    typedef int (*fn_t)(int, const char *, int, ...);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "openat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, dirfd, path, oflag, (int)mode);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return ctb_open_common(resolved, oflag, mode);
}

int ctb_fstatat_inode64(
    int dirfd,
    const char *path,
    struct ctb_stat_inode64 *buf,
    int flag
) CTB_ASM_SYM("fstatat$INODE64");
int ctb_fstatat_inode64(
    int dirfd,
    const char *path,
    struct ctb_stat_inode64 *buf,
    int flag
) {
    typedef int (*fn_t)(int, const char *, struct ctb_stat_inode64 *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fstatat$INODE64");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, dirfd, path, buf, flag);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    if ((flag & CTB_AT_SYMLINK_NOFOLLOW) != 0) {
        return ctb_lstat_inode64(resolved, buf);
    }
    return ctb_stat_inode64(resolved, buf);
}

int unlinkat(int dirfd, const char *path, int flag) {
    typedef int (*fn_t)(int, const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "unlinkat");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, dirfd, path, flag);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    if ((flag & CTB_AT_REMOVEDIR) != 0) {
        return rmdir(resolved);
    }
    return unlink(resolved);
}

int mkdirat(int dirfd, const char *path, mode_t mode) {
    typedef int (*fn_t)(int, const char *, mode_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mkdirat");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, dirfd, path, mode);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return mkdir(resolved, mode);
}

int symlinkat(const char *target, int newdirfd, const char *linkpath) {
    typedef int (*fn_t)(const char *, int, const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "symlinkat");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, target, newdirfd, linkpath);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(newdirfd, linkpath, resolved) != 0) {
        return -1;
    }
    return symlink(target, resolved);
}

int link(const char *path1, const char *path2) {
    typedef int (*fn_t)(const char *, const char *);
    typedef int (*open_fn)(const char *, int, ...);
    static void *volatile s_fn = 0;
    static void *volatile s_op = 0;
    static int volatile s_has_futimes = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "link");
    if (native == 0) {
        errno = ENOSYS;
        return -1;
    }
    int rc = CTB_DARWIN_CALL2(int, native, path1, path2);
    if (rc != 0 || path2 == 0) {
        return rc;
    }
    int hf = __atomic_load_n(&s_has_futimes, __ATOMIC_RELAXED);
    if (hf == 0) {
        static void *volatile s_ft = 0;
        hf = (ctb_lookup_libsystem(&s_ft, "futimes") != 0) ? 1 : -1;
        __atomic_store_n(&s_has_futimes, hf, __ATOMIC_RELEASE);
    }
    if (hf < 0) {
        /*
         * Pre-Darwin-6 (`xnu-103` / Mac OS X 10.0–10.1) HFS+ `hfs_vnop_link`
         * when adding a 3rd+ link to an existing indirect node sets lazy
         * `C_UPDATE | C_CHANGE` flags on the target parent directory cnode
         * without materializing `c_mtime`/`c_ctime` for `stat`/`lstat` until
         * `hfs_fsync`/`hfs_update` runs. Flush the parent directory vnode now
         * so post-`link()` `stat()` immediately observes the updated directory
         * timestamps as required by POSIX.
         */
        int saved_err = errno;
        char parent[PATH_MAX];
        const char *slash = strrchr(path2, '/');
        const char *dir_path = ".";
        if (slash != 0) {
            size_t dir_len = (slash == path2) ? 1u : (size_t)(slash - path2);
            if (dir_len < sizeof(parent)) {
                memcpy(parent, path2, dir_len);
                parent[dir_len] = '\0';
                dir_path = parent;
            }
        }
        open_fn rop = (open_fn)ctb_lookup_libsystem(&s_op, "open");
        if (rop != 0) {
            int dfd = CTB_DARWIN_CALL3(int, rop, dir_path, O_RDONLY, 0);
            if (dfd >= 0) {
                if (fsync(dfd) != 0) {
                    sync();
                }
                (void)ctb_raw_close(dfd);
            }
        }
        errno = saved_err;
    }
    return 0;
}

int linkat(
    int olddirfd,
    const char *oldpath,
    int newdirfd,
    const char *newpath,
    int flags
) {
    typedef int (*fn_t)(int, const char *, int, const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "linkat");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, olddirfd, oldpath, newdirfd, newpath, flags);
    }
    char old_res[PATH_MAX];
    char new_res[PATH_MAX];
    if (ctb_resolve_at_path(olddirfd, oldpath, old_res) != 0) {
        return -1;
    }
    if (ctb_resolve_at_path(newdirfd, newpath, new_res) != 0) {
        return -1;
    }
    if ((flags & CTB_AT_SYMLINK_FOLLOW) != 0) {
        char target[PATH_MAX];
        char *rp = ctb_realpath_extsn(old_res, target);
        if (rp != 0) {
            return link(target, new_res);
        }
    }
    return link(old_res, new_res);
}

int fchownat(int dirfd, const char *path, uid_t owner, gid_t group, int flag) {
    typedef int (*fn_t)(int, const char *, uid_t, gid_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fchownat");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, dirfd, path, owner, group, flag);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    if ((flag & CTB_AT_SYMLINK_NOFOLLOW) != 0) {
        return lchown(resolved, owner, group);
    }
    return chown(resolved, owner, group);
}

int fchmodat(int dirfd, const char *path, mode_t mode, int flag) {
    typedef int (*fn_t)(int, const char *, mode_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fchmodat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, dirfd, path, mode, flag);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    if ((flag & CTB_AT_SYMLINK_NOFOLLOW) != 0) {
        extern int lchmod(const char *, mode_t);
        return lchmod(resolved, mode);
    }
    return chmod(resolved, mode);
}

ssize_t readlinkat(int dirfd, const char *path, char *buf, size_t bufsiz) {
    typedef ssize_t (*fn_t)(int, const char *, char *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "readlinkat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(ssize_t, native, dirfd, path, buf, bufsiz);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return readlink(resolved, buf, bufsiz);
}

int rename(const char *old_path, const char *new_path) {
    typedef int (*fn_t)(const char *, const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "rename");
    if (native == 0) {
        errno = ENOSYS;
        return -1;
    }
    int rc = CTB_DARWIN_CALL2(int, native, old_path, new_path);
    if (rc == 0) {
        ctb_rename_fd_paths(old_path, new_path);
    }
    return rc;
}

int renameat(int olddirfd, const char *oldpath, int newdirfd, const char *newpath) {
    typedef int (*fn_t)(int, const char *, int, const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "renameat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, olddirfd, oldpath, newdirfd, newpath);
    }
    char old_res[PATH_MAX];
    char new_res[PATH_MAX];
    if (ctb_resolve_at_path(olddirfd, oldpath, old_res) != 0) {
        return -1;
    }
    if (ctb_resolve_at_path(newdirfd, newpath, new_res) != 0) {
        return -1;
    }
    return rename(old_res, new_res);
}

#define CTB_RENAME_SWAP 0x00000002u
#define CTB_RENAME_EXCL 0x00000004u

extern int exchangedata(const char *path1, const char *path2, unsigned long options);

int renameatx_np(
    int fromfd,
    const char *from,
    int tofd,
    const char *to,
    unsigned int flags
) {
    typedef int (*fn_t)(int, const char *, int, const char *, unsigned int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "renameatx_np");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, fromfd, from, tofd, to, flags);
    }
    char old_res[PATH_MAX];
    char new_res[PATH_MAX];
    if (ctb_resolve_at_path(fromfd, from, old_res) != 0) {
        return -1;
    }
    if (ctb_resolve_at_path(tofd, to, new_res) != 0) {
        return -1;
    }
    if (flags == 0) {
        return rename(old_res, new_res);
    }
    if (flags == CTB_RENAME_SWAP) {
        return exchangedata(old_res, new_res, 0);
    }
    if (flags == CTB_RENAME_EXCL) {
        struct ctb_stat_inode64 st;
        if (ctb_lstat_inode64(new_res, &st) == 0) {
            errno = EEXIST;
            return -1;
        }
        if (errno != ENOENT) {
            return -1;
        }
        /* Try atomic hardlink + unlink for regular files; fall back to rename for dirs. */
        if (link(old_res, new_res) == 0) {
            if (unlink(old_res) == 0) {
                return 0;
            }
            int saved = errno;
            (void)unlink(new_res);
            errno = saved;
            return -1;
        }
        return rename(old_res, new_res);
    }
    errno = ENOTSUP;
    return -1;
}

int faccessat(int dirfd, const char *path, int mode, int flags) {
    typedef int (*fn_t)(int, const char *, int, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "faccessat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, dirfd, path, mode, flags);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return access(resolved, mode);
}

int mkfifoat(int dirfd, const char *path, mode_t mode) {
    typedef int (*fn_t)(int, const char *, mode_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mkfifoat");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, dirfd, path, mode);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return mkfifo(resolved, mode);
}

int mknodat(int dirfd, const char *path, mode_t mode, dev_t dev) {
    typedef int (*fn_t)(int, const char *, mode_t, dev_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mknodat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, dirfd, path, mode, dev);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return mknod(resolved, mode, dev);
}

#define CTB_UTIME_NOW  (-1L)
#define CTB_UTIME_OMIT (-2L)

int futimens(int fd, const struct timespec times[2]) {
    typedef int (*fn_t)(int, const struct timespec[2]);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "futimens");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, fd, times);
    }
    if (times == 0) {
        return futimes(fd, 0);
    }
    if (times[0].tv_nsec == CTB_UTIME_OMIT && times[1].tv_nsec == CTB_UTIME_OMIT) {
        return 0;
    }
    struct timeval now;
    gettimeofday(&now, 0);
    struct ctb_stat_inode64 cur;
    int have_cur = 0;
    struct timeval tv[2];
    for (int i = 0; i < 2; i++) {
        if (times[i].tv_nsec == CTB_UTIME_NOW) {
            tv[i] = now;
        } else if (times[i].tv_nsec == CTB_UTIME_OMIT) {
            if (!have_cur) {
                if (ctb_fstat_inode64(fd, &cur) != 0) {
                    return -1;
                }
                have_cur = 1;
            }
            if (i == 0) {
                tv[i].tv_sec = cur.st_atime_sec;
                tv[i].tv_usec = cur.st_atime_nsec / 1000;
            } else {
                tv[i].tv_sec = cur.st_mtime_sec;
                tv[i].tv_usec = cur.st_mtime_nsec / 1000;
            }
        } else {
            tv[i].tv_sec = times[i].tv_sec;
            tv[i].tv_usec = (int32_t)(times[i].tv_nsec / 1000);
        }
    }
    return futimes(fd, tv);
}

int utimensat(
    int dirfd,
    const char *path,
    const struct timespec times[2],
    int flag
) {
    typedef int (*fn_t)(int, const char *, const struct timespec[2], int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "utimensat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, dirfd, path, times, flag);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    int nofollow = (flag & CTB_AT_SYMLINK_NOFOLLOW) != 0;
    typedef int (*lutimes_fn)(const char *, const struct timeval[2]);
    static void *volatile s_lutimes = 0;
    lutimes_fn lut = (lutimes_fn)ctb_lookup_libsystem(&s_lutimes, "lutimes");

    if (times == 0) {
        if (nofollow) {
            if (lut != 0) {
                return CTB_DARWIN_CALL2(int, lut, resolved, 0);
            }
            struct ctb_stat_inode64 lst;
            if (ctb_lstat_inode64(resolved, &lst) != 0) {
                return -1;
            }
            if (S_ISLNK(lst.st_mode)) {
                struct timeval now0;
                gettimeofday(&now0, 0);
                struct timespec now_ts[2];
                now_ts[0].tv_sec = now0.tv_sec;
                now_ts[0].tv_nsec = (long)now0.tv_usec * 1000L;
                now_ts[1] = now_ts[0];
                return utimensat(CTB_AT_FDCWD, resolved, now_ts, CTB_AT_SYMLINK_NOFOLLOW);
            }
        }
        return utimes(resolved, 0);
    }
    if (times[0].tv_nsec == CTB_UTIME_OMIT && times[1].tv_nsec == CTB_UTIME_OMIT) {
        return 0;
    }
    struct timeval now;
    gettimeofday(&now, 0);
    struct ctb_stat_inode64 cur;
    int have_cur = 0;
    struct timeval tv[2];
    for (int i = 0; i < 2; i++) {
        if (times[i].tv_nsec == CTB_UTIME_NOW) {
            tv[i] = now;
        } else if (times[i].tv_nsec == CTB_UTIME_OMIT) {
            if (!have_cur) {
                int sr = nofollow
                    ? ctb_lstat_inode64(resolved, &cur)
                    : ctb_stat_inode64(resolved, &cur);
                if (sr != 0) {
                    return -1;
                }
                have_cur = 1;
            }
            if (i == 0) {
                tv[i].tv_sec = cur.st_atime_sec;
                tv[i].tv_usec = cur.st_atime_nsec / 1000;
            } else {
                tv[i].tv_sec = cur.st_mtime_sec;
                tv[i].tv_usec = cur.st_mtime_nsec / 1000;
            }
        } else {
            tv[i].tv_sec = times[i].tv_sec;
            tv[i].tv_usec = (int32_t)(times[i].tv_nsec / 1000);
        }
    }
    if (nofollow) {
        if (lut != 0) {
            return CTB_DARWIN_CALL2(int, lut, resolved, tv);
        }
        if (!have_cur) {
            if (ctb_lstat_inode64(resolved, &cur) != 0) {
                return -1;
            }
        }
        if (!S_ISLNK(cur.st_mode)) {
            return utimes(resolved, tv);
        }
        if (ctb_is_pre_darwin8_non_hfs(cur.st_dev)) {
            /* Pre-Darwin-8 non-HFS volumes (e.g. Rhapsody 5.3 UFS) lack
             * `lutimes` and `FSOPT_NOFOLLOW` `setattrlist` support. */
            errno = ENOTSUP;
            return -1;
        }
        struct ctb_attrlist al;
        struct {
            struct timespec mod_ts;
            struct timespec acc_ts;
        } tbuf;
        memset(&al, 0, sizeof(al));
        al.bitmapcount = CTB_ATTR_BIT_MAP_COUNT;
        al.commonattr = CTB_ATTR_CMN_MODTIME | CTB_ATTR_CMN_ACCTIME;
        tbuf.mod_ts.tv_sec = tv[1].tv_sec;
        tbuf.mod_ts.tv_nsec = tv[1].tv_usec * 1000;
        tbuf.acc_ts.tv_sec = tv[0].tv_sec;
        tbuf.acc_ts.tv_nsec = tv[0].tv_usec * 1000;
        if (setattrlist(resolved, &al, &tbuf, sizeof(tbuf), CTB_FSOPT_NOFOLLOW) != 0) {
            int saved_err = errno;
            struct ctb_stat_inode64 still_lnk;
            if ((saved_err == ENOENT || saved_err == EINVAL ||
                 saved_err == ENOSYS || saved_err == ENOTSUP ||
                 saved_err == EOPNOTSUPP) &&
                ctb_lstat_inode64(resolved, &still_lnk) == 0 &&
                S_ISLNK(still_lnk.st_mode)) {
                /* Pre-Darwin-8 / Rhapsody UFS lacks `lutimes` and `setattrlist`
                 * either rejects non-HFS volumes or follows dangling symlinks. */
                errno = ENOTSUP;
            } else {
                errno = saved_err;
            }
            return -1;
        }
        /* Darwin 8 HFS+ `setattrlist(..., FSOPT_NOFOLLOW)` returns 0 on `VLNK`
         * while ignoring `MODTIME`/`ACCTIME`; verify postcondition and report
         * `ENOTSUP` rather than silently claiming symlink timestamps changed. */
        struct ctb_stat_inode64 after;
        if (ctb_lstat_inode64(resolved, &after) != 0) {
            return -1;
        }
        if (after.st_mtime_sec != (int32_t)tv[1].tv_sec ||
            after.st_atime_sec != (int32_t)tv[0].tv_sec) {
            errno = ENOTSUP;
            return -1;
        }
        return 0;
    }
    return utimes(resolved, tv);
}

int fclonefileat(int srcfd, int dst_dirfd, const char *dst, uint32_t flags) {
    typedef int (*fn_t)(int, int, const char *, uint32_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fclonefileat");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, srcfd, dst_dirfd, dst, flags);
    }
    errno = ENOTSUP;
    return -1;
}

int clonefile(const char *src, const char *dst, uint32_t flags) {
    typedef int (*fn_t)(const char *, const char *, uint32_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "clonefile");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, src, dst, flags);
    }
    errno = ENOTSUP;
    return -1;
}

/* ========================================================================== *
 * 7. `fcopyfile` / `copyfile_state_*` (`std::fs::copy` on Darwin 8)          *
 * ========================================================================== */

#define CTB_COPYFILE_ACL             (1u << 0)
#define CTB_COPYFILE_STAT            (1u << 1)
#define CTB_COPYFILE_XATTR           (1u << 2)
#define CTB_COPYFILE_DATA            (1u << 3)
#define CTB_COPYFILE_STATE_COPIED    8u
#define CTB_COPYFILE_STATE_MAGIC     0x43504653u /* 'CPFS' */

struct ctb_copyfile_state {
    uint32_t magic;
    int64_t  bytes_copied;
};

static int ctb_has_native_fcopyfile(void) {
    static int volatile s_has = 0;
    int v = __atomic_load_n(&s_has, __ATOMIC_ACQUIRE);
    if (v == 0) {
        void *h = ctb_libsystem_handle();
        int ok = (h != 0 && dlsym(h, "fcopyfile") != 0 && dlsym(h, "copyfile_state_get") != 0);
        v = ok ? 1 : -1;
        __atomic_store_n(&s_has, v, __ATOMIC_RELEASE);
    }
    return v > 0;
}

void *copyfile_state_alloc(void) {
    if (ctb_has_native_fcopyfile()) {
        typedef void *(*fn_t)(void);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "copyfile_state_alloc");
        if (native != 0) {
            return CTB_DARWIN_CALL0(void *, native);
        }
    }
    struct ctb_copyfile_state *st =
        (struct ctb_copyfile_state *)calloc(1, sizeof(struct ctb_copyfile_state));
    if (st == 0) {
        errno = ENOMEM;
        return 0;
    }
    st->magic = CTB_COPYFILE_STATE_MAGIC;
    return st;
}

int copyfile_state_free(void *s) {
    if (s == 0) {
        return 0;
    }
    if (ctb_has_native_fcopyfile()
        && *(const uint32_t *)s != CTB_COPYFILE_STATE_MAGIC) {
        typedef int (*fn_t)(void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "copyfile_state_free");
        if (native != 0) {
            return CTB_DARWIN_CALL1(int, native, s);
        }
    }
    struct ctb_copyfile_state *st = (struct ctb_copyfile_state *)s;
    st->magic = 0;
    free(st);
    return 0;
}

int copyfile_state_get(void *s, uint32_t flag, void *dst) {
    if (s != 0 && *(const uint32_t *)s == CTB_COPYFILE_STATE_MAGIC) {
        const struct ctb_copyfile_state *st = (const struct ctb_copyfile_state *)s;
        if (dst == 0) {
            errno = EINVAL;
            return -1;
        }
        if (flag == CTB_COPYFILE_STATE_COPIED) {
            *(int64_t *)dst = st->bytes_copied;
            return 0;
        }
        errno = EINVAL;
        return -1;
    }
    if (ctb_has_native_fcopyfile()) {
        typedef int (*fn_t)(void *, uint32_t, void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "copyfile_state_get");
        if (native != 0) {
            return CTB_DARWIN_CALL3(int, native, s, flag, dst);
        }
    }
    errno = EINVAL;
    return -1;
}

int copyfile_state_set(void *s, uint32_t flag, const void *src) {
    if (s != 0 && *(const uint32_t *)s == CTB_COPYFILE_STATE_MAGIC) {
        return 0;
    }
    if (ctb_has_native_fcopyfile()) {
        typedef int (*fn_t)(void *, uint32_t, const void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "copyfile_state_set");
        if (native != 0) {
            return CTB_DARWIN_CALL3(int, native, s, flag, src);
        }
    }
    return 0;
}

int fcopyfile(int from_fd, int to_fd, void *state, uint32_t flags) {
    if (ctb_has_native_fcopyfile()
        && (state == 0 || *(const uint32_t *)state != CTB_COPYFILE_STATE_MAGIC)) {
        typedef int (*fn_t)(int, int, void *, uint32_t);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fcopyfile");
        if (native != 0) {
            return CTB_DARWIN_CALL4(int, native, from_fd, to_fd, state, flags);
        }
    }

    struct ctb_copyfile_state *st =
        (state != 0 && *(const uint32_t *)state == CTB_COPYFILE_STATE_MAGIC)
            ? (struct ctb_copyfile_state *)state
            : 0;
    if (st != 0) {
        st->bytes_copied = 0;
    }

    if ((flags & CTB_COPYFILE_DATA) != 0) {
        if (ftruncate(to_fd, 0) != 0 && errno != EINVAL) {
            /* Ignore EINVAL on non-regular files (pipes/char devs). */
        }
        uint8_t *buf = (uint8_t *)malloc(65536);
        if (buf == 0) {
            errno = ENOMEM;
            return -1;
        }
        int64_t total = 0;
        for (;;) {
            ssize_t nr = read(from_fd, buf, 65536);
            if (nr < 0) {
                if (errno == EINTR) {
                    continue;
                }
                int saved = errno;
                free(buf);
                errno = saved;
                return -1;
            }
            if (nr == 0) {
                break;
            }
            size_t off = 0;
            while (off < (size_t)nr) {
                ssize_t nw = write(to_fd, buf + off, (size_t)nr - off);
                if (nw < 0) {
                    if (errno == EINTR) {
                        continue;
                    }
                    int saved = errno;
                    free(buf);
                    errno = saved;
                    return -1;
                }
                off += (size_t)nw;
            }
            total += (int64_t)nr;
        }
        free(buf);
        if (st != 0) {
            st->bytes_copied = total;
        }
    }

    if ((flags & CTB_COPYFILE_XATTR) != 0) {
        ssize_t list_len = flistxattr(from_fd, 0, 0, 0);
        if (list_len > 0) {
            char *names = (char *)malloc((size_t)list_len);
            if (names != 0) {
                ssize_t got = flistxattr(from_fd, names, (size_t)list_len, 0);
                ssize_t pos = 0;
                while (pos < got) {
                    const char *xname = names + pos;
                    size_t nlen = strlen(xname);
                    ssize_t vlen = fgetxattr(from_fd, xname, 0, 0, 0, 0);
                    if (vlen >= 0) {
                        void *vbuf = (vlen > 0) ? malloc((size_t)vlen) : 0;
                        if (vlen == 0 || vbuf != 0) {
                            ssize_t vg = fgetxattr(from_fd, xname, vbuf, (size_t)vlen, 0, 0);
                            if (vg >= 0) {
                                (void)fsetxattr(to_fd, xname, vbuf, (size_t)vg, 0, 0);
                            }
                            free(vbuf);
                        }
                    }
                    pos += (ssize_t)nlen + 1;
                }
                free(names);
            }
        }
    }

    if ((flags & CTB_COPYFILE_STAT) != 0) {
        struct ctb_stat_inode64 src_st;
        if (ctb_fstat_inode64(from_fd, &src_st) == 0) {
            (void)fchmod(to_fd, src_st.st_mode & 07777);
            struct timeval tv[2];
            tv[0].tv_sec = src_st.st_atime_sec;
            tv[0].tv_usec = src_st.st_atime_nsec / 1000;
            tv[1].tv_sec = src_st.st_mtime_sec;
            tv[1].tv_usec = src_st.st_mtime_nsec / 1000;
            (void)futimes(to_fd, tv);
        }
    }

    return 0;
}

/* ========================================================================== *
 * 8. Clocks (`clock_gettime`, `clock_getres`, `clock_settime` — 10.12+)      *
 * ========================================================================== */

struct ctb_mach_timebase_info {
    uint32_t numer;
    uint32_t denom;
};
extern uint64_t mach_absolute_time(void);
extern int mach_timebase_info(struct ctb_mach_timebase_info *info);

static uint64_t ctb_monotonic_ns(void) {
    static uint32_t volatile s_numer = 0;
    static uint32_t volatile s_denom = 0;
    uint32_t numer = __atomic_load_n(&s_numer, __ATOMIC_ACQUIRE);
    uint32_t denom = __atomic_load_n(&s_denom, __ATOMIC_ACQUIRE);
    if (denom == 0) {
        struct ctb_mach_timebase_info tb;
        tb.numer = 1;
        tb.denom = 1;
        (void)mach_timebase_info(&tb);
        if (tb.denom == 0) {
            tb.numer = 1;
            tb.denom = 1;
        }
        numer = tb.numer;
        denom = tb.denom;
        __atomic_store_n(&s_numer, numer, __ATOMIC_RELEASE);
        __atomic_store_n(&s_denom, denom, __ATOMIC_RELEASE);
    }
    uint64_t ticks = mach_absolute_time();
    if (numer == denom) {
        return ticks;
    }
    uint64_t q = ticks / denom;
    uint64_t r = ticks % denom;
    return q * numer + (r * numer) / denom;
}

int clock_gettime(clockid_t clk_id, struct timespec *tp) {
    typedef int (*fn_t)(clockid_t, struct timespec *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "clock_gettime");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, clk_id, tp);
    }
    if (tp == 0) {
        errno = EFAULT;
        return -1;
    }
    switch ((int)clk_id) {
        case 0: { /* CLOCK_REALTIME */
            struct timeval tv;
            if (gettimeofday(&tv, 0) != 0) {
                return -1;
            }
            tp->tv_sec = tv.tv_sec;
            tp->tv_nsec = (long)tv.tv_usec * 1000L;
            return 0;
        }
        case 4: /* CLOCK_MONOTONIC_RAW */
        case 5: /* CLOCK_MONOTONIC_RAW_APPROX */
        case 6: /* CLOCK_MONOTONIC */
        case 8: /* CLOCK_UPTIME_RAW */
        case 9: /* CLOCK_UPTIME_RAW_APPROX */ {
            uint64_t ns = ctb_monotonic_ns();
            tp->tv_sec = (time_t)(ns / 1000000000ULL);
            tp->tv_nsec = (long)(ns % 1000000000ULL);
            return 0;
        }
        case 12:   /* CLOCK_PROCESS_CPUTIME_ID */
        case 16: { /* CLOCK_THREAD_CPUTIME_ID */
            struct rusage ru;
            if (getrusage(RUSAGE_SELF, &ru) != 0) {
                return -1;
            }
            uint64_t us = (uint64_t)ru.ru_utime.tv_sec * 1000000ULL
                + (uint64_t)ru.ru_utime.tv_usec
                + (uint64_t)ru.ru_stime.tv_sec * 1000000ULL
                + (uint64_t)ru.ru_stime.tv_usec;
            tp->tv_sec = (time_t)(us / 1000000ULL);
            tp->tv_nsec = (long)((us % 1000000ULL) * 1000ULL);
            return 0;
        }
        default:
            errno = EINVAL;
            return -1;
    }
}

int clock_getres(clockid_t clk_id, struct timespec *tp) {
    typedef int (*fn_t)(clockid_t, struct timespec *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "clock_getres");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, clk_id, tp);
    }
    if (tp != 0) {
        tp->tv_sec = 0;
        tp->tv_nsec = ((int)clk_id == 0) ? 1000L : 1L;
    }
    return 0;
}

int clock_settime(clockid_t clk_id, const struct timespec *tp) {
    typedef int (*fn_t)(clockid_t, const struct timespec *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "clock_settime");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, clk_id, tp);
    }
    if ((int)clk_id != 0 || tp == 0) {
        errno = (tp == 0) ? EFAULT : EINVAL;
        return -1;
    }
    struct timeval tv;
    tv.tv_sec = tp->tv_sec;
    tv.tv_usec = (int32_t)(tp->tv_nsec / 1000L);
    return settimeofday(&tv, 0);
}

uint64_t clock_gettime_nsec_np(clockid_t clk_id) {
    typedef uint64_t (*fn_t)(clockid_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "clock_gettime_nsec_np");
    if (native != 0) {
        return ctb_darwin_call1_ret_u64((const void *)(uintptr_t)native, (uintptr_t)clk_id);
    }
    struct timespec ts;
    if (clock_gettime(clk_id, &ts) != 0) {
        return 0;
    }
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

/* ========================================================================== *
 * 9. Cryptographic Randomness (`CCRandomGenerateBytes`, `getentropy`, etc.)  *
 * ========================================================================== */

static int ctb_read_urandom(void *bytes, size_t count) {
    if (count == 0) {
        return 0;
    }
    if (bytes == 0) {
        errno = EFAULT;
        return -1;
    }
    int fd = ctb_open_common("/dev/urandom", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (fd < 0) {
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
        /*
         * Mac OS X 10.0 Public Beta (Darwin 1.2) and Mac OS X Server 1.0
         * (Rhapsody 5.3) predated `/dev/urandom`. When `/dev/urandom` is
         * absent (`ENOENT`), fall back to a process-local SplitMix64 stream
         * seeded from `gettimeofday`, the PowerPC timebase (`mftbu`/`mftb`),
         * `getpid`, and address entropy so non-cryptographic runtime/test
         * entropy (`HashMap`, `ThreadRng`) still initializes.
         */
        if (errno == ENOENT) {
            static uint64_t s_prng_state = 0;
            struct timeval tv;
            tv.tv_sec = 0;
            tv.tv_usec = 0;
            (void)gettimeofday(&tv, 0);
            uint32_t tb_lo = 0, tb_hi = 0;
            __asm__ volatile("mftbu %0; mftb %1" : "=r"(tb_hi), "=r"(tb_lo));
            uint64_t seed = s_prng_state;
            seed ^= ((uint64_t)(uint32_t)tv.tv_sec << 32) ^ (uint64_t)(uint32_t)tv.tv_usec;
            seed ^= ((uint64_t)tb_hi << 32) | (uint64_t)tb_lo;
            seed ^= ((uint64_t)(uint32_t)getpid() << 17) ^ (uint64_t)(uintptr_t)&tv;
            if (seed == 0) {
                seed = 0x9e3779b97f4a7c15ULL;
            }
            uint8_t *dst = (uint8_t *)bytes;
            size_t off = 0;
            while (off < count) {
                seed += 0x9e3779b97f4a7c15ULL;
                uint64_t z = seed;
                z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
                z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
                z ^= (z >> 31);
                size_t chunk = (count - off < 8) ? (count - off) : 8;
                memcpy(dst + off, &z, chunk);
                off += chunk;
            }
            s_prng_state = seed;
            return 0;
        }
#endif
        return -1;
    }
    uint8_t *dst = (uint8_t *)bytes;
    size_t off = 0;
    while (off < count) {
        ssize_t n = read(fd, dst + off, count - off);
        if (n < 0) {
            if (errno == EINTR) {
                continue;
            }
            int saved = errno;
            close(fd);
            errno = saved;
            return -1;
        }
        if (n == 0) {
            close(fd);
            errno = EIO;
            return -1;
        }
        off += (size_t)n;
    }
    close(fd);
    return 0;
}

int CCRandomGenerateBytes(void *bytes, size_t count) {
    typedef int (*fn_t)(void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "CCRandomGenerateBytes");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, bytes, count);
    }
    return (ctb_read_urandom(bytes, count) == 0) ? 0 : -1;
}

int getentropy(void *buf, size_t buflen) {
    typedef int (*fn_t)(void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getentropy");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, buf, buflen);
    }
    if (buflen > 256) {
        errno = EIO;
        return -1;
    }
    return ctb_read_urandom(buf, buflen);
}

extern uint32_t arc4random(void);

void arc4random_buf(void *buf, size_t nbytes) {
    typedef void (*fn_t)(void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "arc4random_buf");
    if (native != 0) {
        CTB_DARWIN_CALL2_VOID(native, buf, nbytes);
        return;
    }
    if (ctb_read_urandom(buf, nbytes) == 0) {
        return;
    }
    uint8_t *dst = (uint8_t *)buf;
    while (nbytes >= 4) {
        uint32_t r = arc4random();
        memcpy(dst, &r, 4);
        dst += 4;
        nbytes -= 4;
    }
    if (nbytes > 0) {
        uint32_t r = arc4random();
        memcpy(dst, &r, nbytes);
    }
}

/* ========================================================================== *
 * 10. Grand Central Dispatch Semaphores Over XNU Mach `semaphore_t` (10.6+)  *
 * ========================================================================== */

struct ctb_mach_timespec {
    unsigned int tv_sec;
    int          tv_nsec;
};

#define CTB_DISPATCH_TIME_NOW     0ULL
#define CTB_DISPATCH_TIME_FOREVER (~0ULL)
#define CTB_KERN_SUCCESS          0
#define CTB_KERN_ABORTED          14

struct ctb_dispatch_sema {
    volatile int32_t refcnt;
    int              use_cond;
    unsigned int     port;
    pthread_mutex_t  mtx;
    pthread_cond_t   cnd;
    long             count;
};

static unsigned int ctb_dyn_mach_task_self(void) {
    typedef unsigned int (*fn_t)(void);
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "mach_task_self");
    if (fn != 0) {
        return CTB_DARWIN_CALL0(unsigned int, fn);
    }
    static void *volatile s_ts = 0;
    fn_t ts = (fn_t)ctb_lookup_libsystem(&s_ts, "task_self");
    return (ts != 0) ? CTB_DARWIN_CALL0(unsigned int, ts) : 0u;
}

static int ctb_dyn_sema_create(unsigned int *out_port, int value) {
    typedef int (*fn_t)(unsigned int, unsigned int *, int, int);
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "semaphore_create");
    if (fn == 0) {
        return -1;
    }
    unsigned int task = ctb_dyn_mach_task_self();
    return CTB_DARWIN_CALL4(int, fn, task, out_port, 0 /* SYNC_POLICY_FIFO */, value);
}

static int ctb_dyn_sema_destroy(unsigned int port) {
    typedef int (*fn_t)(unsigned int, unsigned int);
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "semaphore_destroy");
    if (fn == 0) {
        return -1;
    }
    unsigned int task = ctb_dyn_mach_task_self();
    return CTB_DARWIN_CALL2(int, fn, task, port);
}

static int ctb_dyn_sema_signal(unsigned int port) {
    typedef int (*fn_t)(unsigned int);
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "semaphore_signal");
    return (fn != 0) ? CTB_DARWIN_CALL1(int, fn, port) : -1;
}

static int ctb_dyn_sema_wait(unsigned int port) {
    typedef int (*fn_t)(unsigned int);
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "semaphore_wait");
    return (fn != 0) ? CTB_DARWIN_CALL1(int, fn, port) : -1;
}

static int ctb_dyn_sema_timedwait(unsigned int port, struct ctb_mach_timespec mts) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "semaphore_timedwait");
    if (fn == 0) {
        return -1;
    }
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    return (int)ctb_darwin_call3(
        fn, (uintptr_t)port, (uintptr_t)mts.tv_sec, (uintptr_t)(uint32_t)mts.tv_nsec
    );
#else
    typedef int (*fn_t)(unsigned int, struct ctb_mach_timespec);
    return ((fn_t)fn)(port, mts);
#endif
}

static int ctb_has_native_gcd(void) {
    static int volatile s_has = 0;
    int v = __atomic_load_n(&s_has, __ATOMIC_ACQUIRE);
    if (v == 0) {
        void *h = ctb_libsystem_handle();
        v = (h != 0 && dlsym(h, "dispatch_semaphore_create") != 0) ? 1 : -1;
        __atomic_store_n(&s_has, v, __ATOMIC_RELEASE);
    }
    return v > 0;
}

void *dispatch_semaphore_create(long value) {
    if (ctb_has_native_gcd()) {
        typedef void *(*fn_t)(long);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_semaphore_create");
        return CTB_DARWIN_CALL1(void *, native, value);
    }
    if (value < 0) {
        return 0;
    }
    struct ctb_dispatch_sema *ds =
        (struct ctb_dispatch_sema *)calloc(1, sizeof(struct ctb_dispatch_sema));
    if (ds == 0) {
        return 0;
    }
    ds->refcnt = 1;
    unsigned int port = 0;
    if (ctb_dyn_sema_create(&port, (int)value) == CTB_KERN_SUCCESS) {
        ds->use_cond = 0;
        ds->port = port;
        return ds;
    }
    ds->use_cond = 1;
    ds->count = value;
    (void)pthread_mutex_init(&ds->mtx, 0);
    (void)pthread_cond_init(&ds->cnd, 0);
    return ds;
}

uint64_t dispatch_time(uint64_t when, int64_t delta) {
    if (ctb_has_native_gcd()) {
        typedef uint64_t (*fn_t)(uint64_t, int64_t);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_time");
        return ctb_darwin_call_u64_i64_ret_u64((const void *)(uintptr_t)native, when, delta);
    }
    if (when == CTB_DISPATCH_TIME_FOREVER) {
        return CTB_DISPATCH_TIME_FOREVER;
    }
    uint64_t base = (when == CTB_DISPATCH_TIME_NOW) ? ctb_monotonic_ns() : when;
    if (delta >= 0) {
        uint64_t udelta = (uint64_t)delta;
        if (CTB_DISPATCH_TIME_FOREVER - 1 - base <= udelta) {
            return CTB_DISPATCH_TIME_FOREVER - 1;
        }
        return base + udelta;
    }
    uint64_t neg = (uint64_t)(-(delta + 1)) + 1;
    return (base > neg) ? (base - neg) : 1;
}

long dispatch_semaphore_wait(void *dsema, uint64_t timeout) {
    if (ctb_has_native_gcd()) {
        typedef long (*fn_t)(void *, uint64_t);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_semaphore_wait");
        return ctb_darwin_call_ptr_u64((const void *)(uintptr_t)native, dsema, timeout);
    }
    struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)dsema;
    if (ds->use_cond) {
        pthread_mutex_lock(&ds->mtx);
        while (ds->count <= 0) {
            if (timeout == CTB_DISPATCH_TIME_NOW) {
                pthread_mutex_unlock(&ds->mtx);
                return -1;
            }
            if (timeout == CTB_DISPATCH_TIME_FOREVER) {
                (void)pthread_cond_wait(&ds->cnd, &ds->mtx);
            } else {
                uint64_t now = ctb_monotonic_ns();
                if (now >= timeout) {
                    pthread_mutex_unlock(&ds->mtx);
                    return -1;
                }
                uint64_t rem = timeout - now;
                struct timeval tv;
                (void)gettimeofday(&tv, 0);
                uint64_t abs_ns = ((uint64_t)(uint32_t)tv.tv_sec * 1000000000ULL)
                    + ((uint64_t)(uint32_t)tv.tv_usec * 1000ULL) + rem;
                struct timespec absts;
                absts.tv_sec = (time_t)(abs_ns / 1000000000ULL);
                absts.tv_nsec = (long)(abs_ns % 1000000000ULL);
                if (pthread_cond_timedwait(&ds->cnd, &ds->mtx, &absts) != 0
                    && ds->count <= 0) {
                    pthread_mutex_unlock(&ds->mtx);
                    return -1;
                }
            }
        }
        ds->count--;
        pthread_mutex_unlock(&ds->mtx);
        return 0;
    }
    if (timeout == CTB_DISPATCH_TIME_FOREVER) {
        int kr;
        do {
            kr = ctb_dyn_sema_wait(ds->port);
        } while (kr == CTB_KERN_ABORTED);
        return (kr == CTB_KERN_SUCCESS) ? 0 : -1;
    }
    if (timeout == CTB_DISPATCH_TIME_NOW) {
        struct ctb_mach_timespec zero_ts = { 0, 0 };
        int kr = ctb_dyn_sema_timedwait(ds->port, zero_ts);
        return (kr == CTB_KERN_SUCCESS) ? 0 : -1;
    }
    for (;;) {
        uint64_t now = ctb_monotonic_ns();
        struct ctb_mach_timespec mts;
        if (now >= timeout) {
            mts.tv_sec = 0;
            mts.tv_nsec = 0;
        } else {
            uint64_t rem = timeout - now;
            mts.tv_sec = (unsigned int)(rem / 1000000000ULL);
            mts.tv_nsec = (int)(rem % 1000000000ULL);
        }
        int kr = ctb_dyn_sema_timedwait(ds->port, mts);
        if (kr == CTB_KERN_SUCCESS) {
            return 0;
        }
        if (kr != CTB_KERN_ABORTED) {
            return -1;
        }
    }
}

long dispatch_semaphore_signal(void *dsema) {
    if (ctb_has_native_gcd()) {
        typedef long (*fn_t)(void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_semaphore_signal");
        return CTB_DARWIN_CALL1(long, native, dsema);
    }
    struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)dsema;
    if (ds->use_cond) {
        pthread_mutex_lock(&ds->mtx);
        ds->count++;
        pthread_cond_signal(&ds->cnd);
        pthread_mutex_unlock(&ds->mtx);
        return 0;
    }
    (void)ctb_dyn_sema_signal(ds->port);
    return 0;
}

void dispatch_retain(void *object) {
    if (ctb_has_native_gcd()) {
        typedef void (*fn_t)(void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_retain");
        CTB_DARWIN_CALL1_VOID(native, object);
        return;
    }
    if (object != 0) {
        struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)object;
        (void)__atomic_add_fetch(&ds->refcnt, 1, __ATOMIC_RELAXED);
    }
}

void dispatch_release(void *object) {
    if (ctb_has_native_gcd()) {
        typedef void (*fn_t)(void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_release");
        CTB_DARWIN_CALL1_VOID(native, object);
        return;
    }
    if (object != 0) {
        struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)object;
        if (__atomic_sub_fetch(&ds->refcnt, 1, __ATOMIC_ACQ_REL) == 0) {
            if (ds->use_cond) {
                (void)pthread_cond_destroy(&ds->cnd);
                (void)pthread_mutex_destroy(&ds->mtx);
            } else {
                (void)ctb_dyn_sema_destroy(ds->port);
            }
            free(ds);
        }
    }
}

/* ========================================================================== *
 * 11. Pthreads & Backtrace (`pthread_threadid_np`, `backtrace`, etc.)        *
 * ========================================================================== */

extern unsigned int pthread_mach_thread_np(pthread_t thread);

int pthread_threadid_np(pthread_t thread, uint64_t *thread_id) {
    typedef int (*fn_t)(pthread_t, uint64_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_threadid_np");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, thread, thread_id);
    }
    if (thread_id == 0) {
        return EINVAL;
    }
    pthread_t target = (thread != 0) ? thread : pthread_self();
    *thread_id = (uint64_t)pthread_mach_thread_np(target);
    return 0;
}

int pthread_setname_np(const char *name) {
    typedef int (*fn_t)(const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_setname_np");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, name);
    }
    (void)name;
    return 0;
}

int pthread_getname_np(pthread_t thread, char *name, size_t len) {
    typedef int (*fn_t)(pthread_t, char *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_getname_np");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, thread, name, len);
    }
    (void)thread;
    if (name != 0 && len > 0) {
        name[0] = '\0';
    }
    return 0;
}

int pthread_chdir_np(const char *path) {
    typedef int (*fn_t)(const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_chdir_np");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, path);
    }
    errno = ENOSYS;
    return -1;
}

int pthread_fchdir_np(int fd) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_fchdir_np");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, fd);
    }
    errno = ENOSYS;
    return -1;
}

#if !defined(__powerpc__) && !defined(__ppc__) && !defined(__POWERPC__)
typedef int (*ctb_unwind_trace_fn)(struct _Unwind_Context *, void *);
extern int _Unwind_Backtrace(ctb_unwind_trace_fn fn, void *arg);

struct ctb_bt_state {
    void **array;
    int    count;
    int    cap;
};

static int ctb_bt_step(struct _Unwind_Context *ctx, void *arg) {
    struct ctb_bt_state *st = (struct ctb_bt_state *)arg;
    uintptr_t ip = _Unwind_GetIP(ctx);
    if (ip != 0) {
        if (st->count >= st->cap) {
            return 5 /* _URC_END_OF_STACK */;
        }
        st->array[st->count++] = (void *)ip;
    }
    return 0 /* _URC_NO_REASON */;
}
#endif

int backtrace(void **array, int size) {
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    if (array == 0 || size <= 0) {
        return 0;
    }
    uintptr_t *fp = (uintptr_t *)__builtin_frame_address(0);
    int count = 0;
    while (fp != 0 && ((uintptr_t)fp & 3u) == 0 && count < size) {
        uintptr_t *next_fp = (uintptr_t *)fp[0];
        if (next_fp == 0 || next_fp <= fp) {
            break;
        }
        uintptr_t lr = next_fp[1];
        if (lr != 0) {
            array[count++] = (void *)lr;
        }
        fp = next_fp;
    }
    return count;
#else
    typedef int (*fn_t)(void **, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "backtrace");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, array, size);
    }
    if (array == 0 || size <= 0) {
        return 0;
    }
    struct ctb_bt_state st;
    st.array = array;
    st.count = 0;
    st.cap = size;
    (void)_Unwind_Backtrace(ctb_bt_step, &st);
    return st.count;
#endif
}

char **backtrace_symbols(void *const *array, int size) {
    typedef char **(*fn_t)(void *const *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "backtrace_symbols");
    if (native != 0) {
        return CTB_DARWIN_CALL2(char **, native, array, size);
    }
    if (array == 0 || size <= 0) {
        return 0;
    }
    size_t ptr_bytes = (size_t)size * sizeof(char *);
    size_t str_bytes = (size_t)size * 128;
    char **out = (char **)malloc(ptr_bytes + str_bytes);
    if (out == 0) {
        return 0;
    }
    char *cursor = (char *)out + ptr_bytes;
    for (int i = 0; i < size; i++) {
        out[i] = cursor;
        Dl_info info;
        if (dladdr(array[i], &info) != 0 && info.dli_sname != 0) {
            snprintf(cursor, 128, "%-3d %p %s", i, array[i], info.dli_sname);
        } else {
            snprintf(cursor, 128, "%-3d %p", i, array[i]);
        }
        cursor += 128;
    }
    return out;
}

void backtrace_symbols_fd(void *const *array, int size, int fd) {
    typedef void (*fn_t)(void *const *, int, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "backtrace_symbols_fd");
    if (native != 0) {
        CTB_DARWIN_CALL3_VOID(native, array, size, fd);
        return;
    }
    char **syms = backtrace_symbols(array, size);
    if (syms != 0) {
        for (int i = 0; i < size; i++) {
            size_t len = strlen(syms[i]);
            (void)write(fd, syms[i], len);
            (void)write(fd, "\n", 1);
        }
        free(syms);
    }
}

/* ========================================================================== *
 * 12. `posix_spawn*` Process Creation Family (10.5+)                         *
 * ========================================================================== */

#define CTB_POSIX_SPAWN_RESETIDS      0x0001
#define CTB_POSIX_SPAWN_SETPGROUP     0x0002
#define CTB_POSIX_SPAWN_SETSIGDEF     0x0004
#define CTB_POSIX_SPAWN_SETSIGMASK    0x0008

enum ctb_spawn_act_kind {
    CTB_SPAWN_ACT_CLOSE = 1,
    CTB_SPAWN_ACT_DUP2  = 2,
    CTB_SPAWN_ACT_OPEN  = 3,
};

struct ctb_spawn_act {
    enum ctb_spawn_act_kind kind;
    int    fd;
    int    newfd;
    int    oflag;
    mode_t mode;
    char  *path;
};

struct ctb_spawn_file_actions {
    struct ctb_spawn_act *items;
    size_t count;
    size_t cap;
};

struct ctb_spawnattr {
    short    flags;
    pid_t    pgroup;
    sigset_t sigdefault;
    sigset_t sigmask;
};

static int ctb_has_native_posix_spawn(void) {
    static int volatile s_has = 0;
    int v = __atomic_load_n(&s_has, __ATOMIC_ACQUIRE);
    if (v == 0) {
        void *h = ctb_libsystem_handle();
        v = (h != 0 && dlsym(h, "posix_spawnp") != 0) ? 1 : -1;
        __atomic_store_n(&s_has, v, __ATOMIC_RELEASE);
    }
    return v > 0;
}

int posix_spawnattr_init(void **attr) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_init");
        return CTB_DARWIN_CALL1(int, native, attr);
    }
    if (attr == 0) {
        return EINVAL;
    }
    struct ctb_spawnattr *a =
        (struct ctb_spawnattr *)calloc(1, sizeof(struct ctb_spawnattr));
    if (a == 0) {
        return ENOMEM;
    }
    *attr = a;
    return 0;
}

int posix_spawnattr_destroy(void **attr) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_destroy");
        return CTB_DARWIN_CALL1(int, native, attr);
    }
    if (attr == 0) {
        return EINVAL;
    }
    free(*attr);
    *attr = 0;
    return 0;
}

int posix_spawnattr_setflags(void **attr, short flags) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, short);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_setflags");
        return CTB_DARWIN_CALL2(int, native, attr, flags);
    }
    if (attr == 0 || *attr == 0) {
        return EINVAL;
    }
    ((struct ctb_spawnattr *)(*attr))->flags = flags;
    return 0;
}

int posix_spawnattr_getflags(const void *const *attr, short *flags) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(const void *const *, short *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_getflags");
        return CTB_DARWIN_CALL2(int, native, attr, flags);
    }
    if (attr == 0 || *attr == 0 || flags == 0) {
        return EINVAL;
    }
    *flags = ((const struct ctb_spawnattr *)(*attr))->flags;
    return 0;
}

int posix_spawnattr_setpgroup(void **attr, pid_t pgroup) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, pid_t);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_setpgroup");
        return CTB_DARWIN_CALL2(int, native, attr, pgroup);
    }
    if (attr == 0 || *attr == 0) {
        return EINVAL;
    }
    ((struct ctb_spawnattr *)(*attr))->pgroup = pgroup;
    return 0;
}

int posix_spawnattr_getpgroup(const void *const *attr, pid_t *pgroup) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(const void *const *, pid_t *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_getpgroup");
        return CTB_DARWIN_CALL2(int, native, attr, pgroup);
    }
    if (attr == 0 || *attr == 0 || pgroup == 0) {
        return EINVAL;
    }
    *pgroup = ((const struct ctb_spawnattr *)(*attr))->pgroup;
    return 0;
}

int posix_spawnattr_setsigdefault(void **attr, const sigset_t *sigdefault) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, const sigset_t *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_setsigdefault");
        return CTB_DARWIN_CALL2(int, native, attr, sigdefault);
    }
    if (attr == 0 || *attr == 0 || sigdefault == 0) {
        return EINVAL;
    }
    ((struct ctb_spawnattr *)(*attr))->sigdefault = *sigdefault;
    return 0;
}

int posix_spawnattr_setsigmask(void **attr, const sigset_t *sigmask) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, const sigset_t *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnattr_setsigmask");
        return CTB_DARWIN_CALL2(int, native, attr, sigmask);
    }
    if (attr == 0 || *attr == 0 || sigmask == 0) {
        return EINVAL;
    }
    ((struct ctb_spawnattr *)(*attr))->sigmask = *sigmask;
    return 0;
}

int posix_spawn_file_actions_init(void **file_actions) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **);
        static void *volatile s_fn = 0;
        fn_t native =
            (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawn_file_actions_init");
        return CTB_DARWIN_CALL1(int, native, file_actions);
    }
    if (file_actions == 0) {
        return EINVAL;
    }
    struct ctb_spawn_file_actions *fa = (struct ctb_spawn_file_actions *)calloc(
        1, sizeof(struct ctb_spawn_file_actions)
    );
    if (fa == 0) {
        return ENOMEM;
    }
    *file_actions = fa;
    return 0;
}

int posix_spawn_file_actions_destroy(void **file_actions) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **);
        static void *volatile s_fn = 0;
        fn_t native =
            (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawn_file_actions_destroy");
        return CTB_DARWIN_CALL1(int, native, file_actions);
    }
    if (file_actions == 0) {
        return EINVAL;
    }
    struct ctb_spawn_file_actions *fa =
        (struct ctb_spawn_file_actions *)(*file_actions);
    if (fa != 0) {
        for (size_t i = 0; i < fa->count; i++) {
            free(fa->items[i].path);
        }
        free(fa->items);
        free(fa);
    }
    *file_actions = 0;
    return 0;
}

static int ctb_push_spawn_act(
    void **file_actions,
    struct ctb_spawn_act act
) {
    if (file_actions == 0 || *file_actions == 0) {
        return EINVAL;
    }
    struct ctb_spawn_file_actions *fa =
        (struct ctb_spawn_file_actions *)(*file_actions);
    if (fa->count == fa->cap) {
        size_t ncap = (fa->cap == 0) ? 4 : fa->cap * 2;
        struct ctb_spawn_act *nitems = (struct ctb_spawn_act *)realloc(
            fa->items, ncap * sizeof(struct ctb_spawn_act)
        );
        if (nitems == 0) {
            return ENOMEM;
        }
        fa->items = nitems;
        fa->cap = ncap;
    }
    fa->items[fa->count++] = act;
    return 0;
}

int posix_spawn_file_actions_addclose(void **file_actions, int fd) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, int);
        static void *volatile s_fn = 0;
        fn_t native =
            (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawn_file_actions_addclose");
        return CTB_DARWIN_CALL2(int, native, file_actions, fd);
    }
    if (fd < 0) {
        return EBADF;
    }
    struct ctb_spawn_act act;
    memset(&act, 0, sizeof(act));
    act.kind = CTB_SPAWN_ACT_CLOSE;
    act.fd = fd;
    return ctb_push_spawn_act(file_actions, act);
}

int posix_spawn_file_actions_adddup2(void **file_actions, int fd, int newfd) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, int, int);
        static void *volatile s_fn = 0;
        fn_t native =
            (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawn_file_actions_adddup2");
        return CTB_DARWIN_CALL3(int, native, file_actions, fd, newfd);
    }
    if (fd < 0 || newfd < 0) {
        return EBADF;
    }
    struct ctb_spawn_act act;
    memset(&act, 0, sizeof(act));
    act.kind = CTB_SPAWN_ACT_DUP2;
    act.fd = fd;
    act.newfd = newfd;
    return ctb_push_spawn_act(file_actions, act);
}

int posix_spawn_file_actions_addopen(
    void **file_actions,
    int fd,
    const char *path,
    int oflag,
    mode_t mode
) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(void **, int, const char *, int, mode_t);
        static void *volatile s_fn = 0;
        fn_t native =
            (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawn_file_actions_addopen");
        return CTB_DARWIN_CALL5(int, native, file_actions, fd, path, oflag, mode);
    }
    if (fd < 0 || path == 0) {
        return (fd < 0) ? EBADF : EINVAL;
    }
    char *dup_path = strdup(path);
    if (dup_path == 0) {
        return ENOMEM;
    }
    struct ctb_spawn_act act;
    memset(&act, 0, sizeof(act));
    act.kind = CTB_SPAWN_ACT_OPEN;
    act.fd = fd;
    act.oflag = oflag;
    act.mode = mode;
    act.path = dup_path;
    int rc = ctb_push_spawn_act(file_actions, act);
    if (rc != 0) {
        free(dup_path);
    }
    return rc;
}

extern char ***_NSGetEnviron(void);

static void ctb_exec_with_path(
    const char *file,
    int use_path,
    char *const argv[],
    char *const envp[]
) {
    char *const *eff_env = envp;
    if (eff_env == 0) {
        char ***ns_env = _NSGetEnviron();
        if (ns_env != 0) {
            eff_env = *ns_env;
        }
    }
    if (!use_path || strchr(file, '/') != 0) {
        execve(file, argv, eff_env);
        return;
    }
    const char *path_env = getenv("PATH");
    if (path_env == 0 || path_env[0] == '\0') {
        path_env = "/usr/bin:/bin:/usr/sbin:/sbin";
    }
    size_t flen = strlen(file);
    int saw_eacces = 0;
    const char *p = path_env;
    while (*p != '\0') {
        const char *colon = strchr(p, ':');
        size_t dlen = (colon != 0) ? (size_t)(colon - p) : strlen(p);
        char candidate[PATH_MAX];
        if (dlen == 0) {
            if (flen + 2 < PATH_MAX) {
                candidate[0] = '.';
                candidate[1] = '/';
                memcpy(candidate + 2, file, flen + 1);
                execve(candidate, argv, eff_env);
                if (errno == EACCES) {
                    saw_eacces = 1;
                }
            }
        } else if (dlen + 1 + flen < PATH_MAX) {
            memcpy(candidate, p, dlen);
            candidate[dlen] = '/';
            memcpy(candidate + dlen + 1, file, flen + 1);
            execve(candidate, argv, eff_env);
            if (errno == EACCES) {
                saw_eacces = 1;
            }
        }
        if (colon == 0) {
            break;
        }
        p = colon + 1;
    }
    if (saw_eacces) {
        errno = EACCES;
    } else {
        errno = ENOENT;
    }
}

static int ctb_spawn_impl(
    pid_t *pid,
    const char *path_or_file,
    int use_path,
    const void *const *file_actions,
    const void *const *attrp,
    char *const argv[],
    char *const envp[]
) {
    if (path_or_file == 0 || argv == 0) {
        return EINVAL;
    }
    int err_pipe[2];
    if (pipe(err_pipe) != 0) {
        return errno;
    }
    (void)ctb_raw_fcntl(err_pipe[0], F_SETFD, FD_CLOEXEC);
    (void)ctb_raw_fcntl(err_pipe[1], F_SETFD, FD_CLOEXEC);

    pid_t child = fork();
    if (child < 0) {
        int saved = errno;
        close(err_pipe[0]);
        close(err_pipe[1]);
        return saved;
    }

    if (child == 0) {
        close(err_pipe[0]);
        int pipe_wr = err_pipe[1];

        if (attrp != 0 && *attrp != 0) {
            const struct ctb_spawnattr *a =
                (const struct ctb_spawnattr *)(*attrp);
            if ((a->flags & CTB_POSIX_SPAWN_RESETIDS) != 0) {
                if (setegid(getgid()) != 0 || seteuid(getuid()) != 0) {
                    int err = errno;
                    (void)write(pipe_wr, &err, sizeof(err));
                    _exit(127);
                }
            }
            if ((a->flags & CTB_POSIX_SPAWN_SETPGROUP) != 0) {
                if (setpgid(0, a->pgroup) != 0) {
                    int err = errno;
                    (void)write(pipe_wr, &err, sizeof(err));
                    _exit(127);
                }
            }
            if ((a->flags & CTB_POSIX_SPAWN_SETSIGDEF) != 0) {
                struct sigaction sa;
                memset(&sa, 0, sizeof(sa));
                sa.sa_handler = SIG_DFL;
                for (int sig = 1; sig < NSIG; sig++) {
                    if (sigismember(&a->sigdefault, sig) == 1
                        && sig != SIGKILL && sig != SIGSTOP) {
                        (void)sigaction(sig, &sa, 0);
                    }
                }
            }
            if ((a->flags & CTB_POSIX_SPAWN_SETSIGMASK) != 0) {
                (void)sigprocmask(SIG_SETMASK, &a->sigmask, 0);
            }
        }

        if (file_actions != 0 && *file_actions != 0) {
            const struct ctb_spawn_file_actions *fa =
                (const struct ctb_spawn_file_actions *)(*file_actions);
            for (size_t i = 0; i < fa->count; i++) {
                const struct ctb_spawn_act *act = &fa->items[i];
                if (act->kind == CTB_SPAWN_ACT_CLOSE) {
                    if (act->fd == pipe_wr) {
                        int moved = ctb_raw_fcntl(pipe_wr, F_DUPFD, 16);
                        if (moved >= 0) {
                            (void)ctb_raw_fcntl(moved, F_SETFD, FD_CLOEXEC);
                            close(pipe_wr);
                            pipe_wr = moved;
                        }
                    } else if (close(act->fd) != 0) {
                        int err = errno;
                        (void)write(pipe_wr, &err, sizeof(err));
                        _exit(127);
                    }
                } else if (act->kind == CTB_SPAWN_ACT_DUP2) {
                    if (act->newfd == pipe_wr) {
                        int moved = ctb_raw_fcntl(pipe_wr, F_DUPFD, 16);
                        if (moved >= 0) {
                            (void)ctb_raw_fcntl(moved, F_SETFD, FD_CLOEXEC);
                            close(pipe_wr);
                            pipe_wr = moved;
                        }
                    }
                    if (act->fd == act->newfd) {
                        /* POSIX: dup2(fd, fd) in posix_spawn clears FD_CLOEXEC! */
                        int fl = ctb_raw_fcntl(act->fd, F_GETFD, 0);
                        if (fl < 0
                            || ctb_raw_fcntl(act->fd, F_SETFD, fl & ~FD_CLOEXEC) < 0) {
                            int err = errno;
                            (void)write(pipe_wr, &err, sizeof(err));
                            _exit(127);
                        }
                    } else if (dup2(act->fd, act->newfd) < 0) {
                        int err = errno;
                        (void)write(pipe_wr, &err, sizeof(err));
                        _exit(127);
                    }
                } else if (act->kind == CTB_SPAWN_ACT_OPEN) {
                    if (act->fd == pipe_wr) {
                        int moved = ctb_raw_fcntl(pipe_wr, F_DUPFD, 16);
                        if (moved >= 0) {
                            (void)ctb_raw_fcntl(moved, F_SETFD, FD_CLOEXEC);
                            close(pipe_wr);
                            pipe_wr = moved;
                        }
                    }
                    int ofd = ctb_open_common(act->path, act->oflag, act->mode);
                    if (ofd < 0) {
                        int err = errno;
                        (void)write(pipe_wr, &err, sizeof(err));
                        _exit(127);
                    }
                    if (ofd != act->fd) {
                        if (dup2(ofd, act->fd) < 0) {
                            int err = errno;
                            close(ofd);
                            (void)write(pipe_wr, &err, sizeof(err));
                            _exit(127);
                        }
                        close(ofd);
                    }
                }
            }
        }

        ctb_exec_with_path(path_or_file, use_path, argv, envp);
        int exec_err = errno;
        (void)write(pipe_wr, &exec_err, sizeof(exec_err));
        _exit(127);
    }

    close(err_pipe[1]);
    int child_err = 0;
    ssize_t nr;
    do {
        nr = read(err_pipe[0], &child_err, sizeof(child_err));
    } while (nr < 0 && errno == EINTR);
    close(err_pipe[0]);

    if (nr > 0 && child_err != 0) {
        int status = 0;
        while (waitpid(child, &status, 0) < 0 && errno == EINTR) {}
        return child_err;
    }
    if (pid != 0) {
        *pid = child;
    }
    return 0;
}

int posix_spawn(
    pid_t *pid,
    const char *path,
    const void *const *file_actions,
    const void *const *attrp,
    char *const argv[],
    char *const envp[]
) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(
            pid_t *,
            const char *,
            const void *const *,
            const void *const *,
            char *const[],
            char *const[]
        );
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawn");
        return CTB_DARWIN_CALL6(int, native, pid, path, file_actions, attrp, argv, envp);
    }
    return ctb_spawn_impl(pid, path, 0, file_actions, attrp, argv, envp);
}

int posix_spawnp(
    pid_t *pid,
    const char *file,
    const void *const *file_actions,
    const void *const *attrp,
    char *const argv[],
    char *const envp[]
) {
    if (ctb_has_native_posix_spawn()) {
        typedef int (*fn_t)(
            pid_t *,
            const char *,
            const void *const *,
            const void *const *,
            char *const[],
            char *const[]
        );
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_spawnp");
        return CTB_DARWIN_CALL6(int, native, pid, file, file_actions, attrp, argv, envp);
    }
    return ctb_spawn_impl(pid, file, 1, file_actions, attrp, argv, envp);
}

/* ========================================================================== *
 * 13. Positional Vectored I/O, ACL Link NP, Host Stats, & `libproc`          *
 * ========================================================================== */

ssize_t preadv(int fd, const struct iovec *iov, int iovcnt, off_t offset) {
    typedef ssize_t (*fn_t)(int, const struct iovec *, int, off_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "preadv");
    if (native != 0) {
        return (ssize_t)ctb_darwin_call_iov_off((const void *)(uintptr_t)native, fd, iov, iovcnt, (int64_t)offset);
    }
    if (iovcnt < 0) {
        errno = EINVAL;
        return -1;
    }
    ssize_t total = 0;
    off_t cur_off = offset;
    for (int i = 0; i < iovcnt; i++) {
        if (iov[i].iov_len == 0) {
            continue;
        }
        ssize_t n = pread(fd, iov[i].iov_base, iov[i].iov_len, cur_off);
        if (n < 0) {
            return (total > 0) ? total : -1;
        }
        total += n;
        cur_off += (off_t)n;
        if ((size_t)n < iov[i].iov_len) {
            break;
        }
    }
    return total;
}

ssize_t pwritev(int fd, const struct iovec *iov, int iovcnt, off_t offset) {
    typedef ssize_t (*fn_t)(int, const struct iovec *, int, off_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pwritev");
    if (native != 0) {
        return (ssize_t)ctb_darwin_call_iov_off((const void *)(uintptr_t)native, fd, iov, iovcnt, (int64_t)offset);
    }
    if (iovcnt < 0) {
        errno = EINVAL;
        return -1;
    }
    ssize_t total = 0;
    off_t cur_off = offset;
    for (int i = 0; i < iovcnt; i++) {
        if (iov[i].iov_len == 0) {
            continue;
        }
        ssize_t n = pwrite(fd, iov[i].iov_base, iov[i].iov_len, cur_off);
        if (n < 0) {
            return (total > 0) ? total : -1;
        }
        total += n;
        cur_off += (off_t)n;
        if ((size_t)n < iov[i].iov_len) {
            break;
        }
    }
    return total;
}

void *acl_get_link_np(const char *path, int type) {
    typedef void *(*fn_t)(const char *, int);
    static void *volatile s_link = 0;
    static void *volatile s_file = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_link, "acl_get_link_np");
    if (native != 0) {
        return CTB_DARWIN_CALL2(void *, native, path, type);
    }
    struct ctb_stat_inode64 st;
    if (ctb_lstat_inode64(path, &st) != 0) {
        return 0;
    }
    if (S_ISLNK(st.st_mode)) {
        errno = ENOENT;
        return 0;
    }
    fn_t file_fn = (fn_t)ctb_lookup_libsystem(&s_file, "acl_get_file");
    if (file_fn != 0) {
        return CTB_DARWIN_CALL2(void *, file_fn, path, type);
    }
    errno = ENOTSUP;
    return 0;
}

int acl_set_link_np(const char *path, int type, void *acl) {
    typedef int (*fn_t)(const char *, int, void *);
    static void *volatile s_link = 0;
    static void *volatile s_file = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_link, "acl_set_link_np");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, path, type, acl);
    }
    struct ctb_stat_inode64 st;
    if (ctb_lstat_inode64(path, &st) != 0) {
        return -1;
    }
    if (S_ISLNK(st.st_mode)) {
        errno = ENOTSUP;
        return -1;
    }
    fn_t file_fn = (fn_t)ctb_lookup_libsystem(&s_file, "acl_set_file");
    if (file_fn != 0) {
        return CTB_DARWIN_CALL3(int, file_fn, path, type, acl);
    }
    errno = ENOTSUP;
    return -1;
}

int acl_delete_link_np(const char *path, int type) {
    typedef int (*fn_t)(const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_delete_link_np");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, type);
    }
    errno = ENOTSUP;
    return -1;
}

extern int host_statistics(
    unsigned int host_priv,
    int flavor,
    int *host_info_out,
    unsigned int *host_info_outCnt
);

int host_statistics64(
    unsigned int host_priv,
    int flavor,
    int *host_info64_out,
    unsigned int *host_info64_outCnt
) {
    typedef int (*fn_t)(unsigned int, int, int *, unsigned int *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "host_statistics64");
    if (native != 0) {
        return CTB_DARWIN_CALL4(int, native, host_priv, flavor, host_info64_out, host_info64_outCnt);
    }
    /* Flavor 4 == HOST_VM_INFO64 -> translate from Darwin 8 HOST_VM_INFO (flavor 2). */
    if (flavor == 4 && host_info64_out != 0 && host_info64_outCnt != 0) {
        uint32_t vm32[16];
        unsigned int cnt32 = 15;
        memset(vm32, 0, sizeof(vm32));
        int kr = host_statistics(host_priv, 2 /* HOST_VM_INFO */, (int *)vm32, &cnt32);
        if (kr != 0) {
            return kr;
        }
        struct {
            uint32_t free_count;
            uint32_t active_count;
            uint32_t inactive_count;
            uint32_t wire_count;
            uint64_t zero_fill_count;
            uint64_t reactivations;
            uint64_t pageins;
            uint64_t pageouts;
            uint64_t faults;
            uint64_t cow_faults;
            uint64_t lookups;
            uint64_t hits;
            uint64_t purges;
            uint32_t purgeable_count;
            uint32_t speculative_count;
            uint64_t decompressions;
            uint64_t compressions;
            uint64_t swapins;
            uint64_t swapouts;
            uint32_t compressor_page_count;
            uint32_t throttled_count;
            uint32_t external_page_count;
            uint32_t internal_page_count;
            uint64_t total_uncompressed_pages_in_compressor;
        } vm64;
        memset(&vm64, 0, sizeof(vm64));
        vm64.free_count = vm32[0];
        vm64.active_count = vm32[1];
        vm64.inactive_count = vm32[2];
        vm64.wire_count = vm32[3];
        vm64.zero_fill_count = vm32[4];
        vm64.reactivations = vm32[5];
        vm64.pageins = vm32[6];
        vm64.pageouts = vm32[7];
        vm64.faults = vm32[8];
        vm64.cow_faults = vm32[9];
        vm64.lookups = vm32[10];
        vm64.hits = vm32[11];
        unsigned int max_words = *host_info64_outCnt;
        unsigned int full_words = (unsigned int)(sizeof(vm64) / sizeof(int));
        unsigned int copy_words = (max_words < full_words) ? max_words : full_words;
        memcpy(host_info64_out, &vm64, copy_words * sizeof(int));
        *host_info64_outCnt = copy_words;
        return 0;
    }
    return 4 /* KERN_INVALID_ARGUMENT */;
}

int proc_listallpids(void *buffer, int buffersize) {
    typedef int (*fn_t)(void *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "proc_listallpids");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, buffer, buffersize);
    }
    int mib[3] = { CTL_KERN, KERN_PROC, KERN_PROC_ALL };
    size_t len = 0;
    if (sysctl(mib, 3, 0, &len, 0, 0) != 0) {
        return -1;
    }
    if (buffer == 0 || buffersize <= 0) {
        /* Darwin 8 `kinfo_proc` is 492 bytes on i386. */
        return (int)(len / 492) + 8;
    }
    uint8_t *kbuf = (uint8_t *)malloc(len);
    if (kbuf == 0) {
        errno = ENOMEM;
        return -1;
    }
    if (sysctl(mib, 3, kbuf, &len, 0, 0) != 0) {
        int saved = errno;
        free(kbuf);
        errno = saved;
        return -1;
    }
    /* On Darwin 8 i386, `kp_proc.p_pid` is at offset 24 inside 492-byte `kinfo_proc`. */
    size_t nprocs = len / 492;
    size_t cap = (size_t)buffersize / sizeof(pid_t);
    size_t out_n = (nprocs < cap) ? nprocs : cap;
    pid_t *pids = (pid_t *)buffer;
    for (size_t i = 0; i < out_n; i++) {
        memcpy(&pids[i], kbuf + i * 492 + 24, sizeof(pid_t));
    }
    free(kbuf);
    return (int)(out_n * sizeof(pid_t));
}

int proc_pidinfo(
    int pid,
    int flavor,
    uint64_t arg,
    void *buffer,
    int buffersize
) {
    typedef int (*fn_t)(int, int, uint64_t, void *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "proc_pidinfo");
    if (native != 0) {
        return ctb_darwin_call_pidinfo((const void *)(uintptr_t)native, pid, flavor, arg, buffer, buffersize);
    }
    errno = ENOSYS;
    return 0;
}

extern int _NSGetExecutablePath(char *buf, uint32_t *bufsize);

int proc_pidpath(int pid, void *buffer, uint32_t buffersize) {
    typedef int (*fn_t)(int, void *, uint32_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "proc_pidpath");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, pid, buffer, buffersize);
    }
    if (buffer == 0 || buffersize == 0) {
        errno = EINVAL;
        return 0;
    }
    if ((pid_t)pid == getpid()) {
        uint32_t sz = buffersize;
        if (_NSGetExecutablePath((char *)buffer, &sz) == 0) {
            return (int)strlen((const char *)buffer);
        }
    }
    int mib[3] = { CTL_KERN, KERN_PROCARGS2, pid };
    size_t argmax = 65536;
    char *abuf = (char *)malloc(argmax);
    if (abuf == 0) {
        errno = ENOMEM;
        return 0;
    }
    if (sysctl(mib, 3, abuf, &argmax, 0, 0) == 0 && argmax > sizeof(int)) {
        const char *exec_path = abuf + sizeof(int);
        size_t plen = strnlen(exec_path, argmax - sizeof(int));
        if (plen > 0 && plen < buffersize) {
            memcpy(buffer, exec_path, plen);
            ((char *)buffer)[plen] = '\0';
            free(abuf);
            return (int)plen;
        }
    }
    free(abuf);
    errno = ESRCH;
    return 0;
}

int proc_pid_rusage(int pid, int flavor, void *buffer) {
    typedef int (*fn_t)(int, int, void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "proc_pid_rusage");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, pid, flavor, buffer);
    }
    errno = ENOSYS;
    return -1;
}

/* ========================================================================== *
 * 14. CoreFoundation & Security Post-10.4 Dynamic Wrappers                   *
 * ========================================================================== */

const void *kCFURLIsPackageKey = 0;

unsigned char CFURLCopyResourcePropertyForKey(
    const void *url,
    const void *key,
    void *propertyValueTypeRefPtr,
    void **error
) {
    typedef unsigned char (*fn_t)(const void *, const void *, void *, void **);
    static void *volatile s_fn = 0;
    static void *volatile s_pkg_key = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_cf_handle();
        if (h != 0) {
            fn = dlsym(h, "CFURLCopyResourcePropertyForKey");
            const void **pk = (const void **)dlsym(h, "kCFURLIsPackageKey");
            if (pk != 0) {
                __atomic_store_n(&s_pkg_key, (void *)*pk, __ATOMIC_RELEASE);
            }
        }
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        const void *eff_key = (key != 0)
            ? key
            : __atomic_load_n(&s_pkg_key, __ATOMIC_ACQUIRE);
        return CTB_DARWIN_CALL4(unsigned char, (fn_t)fn, url, eff_key, propertyValueTypeRefPtr, error);
    }
    if (propertyValueTypeRefPtr != 0) {
        *(void **)propertyValueTypeRefPtr = 0;
    }
    if (error != 0) {
        *error = 0;
    }
    return 0;
}

const void *CFLocaleCopyPreferredLanguages(void) {
    typedef const void *(*fn_t)(void);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_cf_handle();
        fn = (h != 0) ? dlsym(h, "CFLocaleCopyPreferredLanguages") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL0(const void *, (fn_t)fn);
    }
    return 0;
}

long CFErrorGetCode(const void *err) {
    typedef long (*fn_t)(const void *);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_cf_handle();
        fn = (h != 0) ? dlsym(h, "CFErrorGetCode") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    return (fn != CTB_SENTINEL && err != 0) ? CTB_DARWIN_CALL1(long, (fn_t)fn, err) : -1;
}

const void *CFErrorCopyDescription(const void *err) {
    typedef const void *(*fn_t)(const void *);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_cf_handle();
        fn = (h != 0) ? dlsym(h, "CFErrorCopyDescription") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    return (fn != CTB_SENTINEL && err != 0) ? CTB_DARWIN_CALL1(const void *, (fn_t)fn, err) : 0;
}

int32_t SecTrustCopyAnchorCertificates(const void **anchors) {
    typedef int32_t (*fn_t)(const void **);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_security_handle();
        fn = (h != 0) ? dlsym(h, "SecTrustCopyAnchorCertificates") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL1(int32_t, (fn_t)fn, anchors);
    }
    if (anchors != 0) {
        *anchors = 0;
    }
    return -4 /* errSecUnimplemented */;
}

const void *SecTrustCopyExceptions(const void *trust) {
    typedef const void *(*fn_t)(const void *);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_security_handle();
        fn = (h != 0) ? dlsym(h, "SecTrustCopyExceptions") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    return (fn != CTB_SENTINEL) ? CTB_DARWIN_CALL1(const void *, (fn_t)fn, trust) : 0;
}

unsigned char SecTrustSetExceptions(const void *trust, const void *exceptions) {
    typedef unsigned char (*fn_t)(const void *, const void *);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_security_handle();
        fn = (h != 0) ? dlsym(h, "SecTrustSetExceptions") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    return (fn != CTB_SENTINEL) ? CTB_DARWIN_CALL2(unsigned char, (fn_t)fn, trust, exceptions) : 0;
}

unsigned char SecTrustEvaluateWithError(const void *trust, void **error) {
    typedef unsigned char (*fn_t)(const void *, void **);
    static void *volatile s_fn = 0;
    void *fn = __atomic_load_n(&s_fn, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_security_handle();
        fn = (h != 0) ? dlsym(h, "SecTrustEvaluateWithError") : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_fn, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL2(unsigned char, (fn_t)fn, trust, error);
    }
    /* Fallback to Mac OS X 10.3+ `SecTrustEvaluate(trust, &result)`. */
    typedef int32_t (*legacy_eval_fn)(const void *, uint32_t *);
    static void *volatile s_legacy = 0;
    void *lfn = __atomic_load_n(&s_legacy, __ATOMIC_ACQUIRE);
    if (lfn == 0) {
        void *h = ctb_security_handle();
        lfn = (h != 0) ? dlsym(h, "SecTrustEvaluate") : 0;
        if (lfn == 0) {
            lfn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_legacy, lfn, __ATOMIC_RELEASE);
    }
    if (error != 0) {
        *error = 0;
    }
    if (lfn != CTB_SENTINEL) {
        uint32_t res = 0;
        int32_t status = CTB_DARWIN_CALL2(int32_t, (legacy_eval_fn)lfn, trust, &res);
        /* kSecTrustResultProceed == 1, kSecTrustResultUnspecified == 4 */
        if (status == 0 && (res == 1 || res == 4)) {
            return 1;
        }
    }
    return 0;
}

static void *ctb_lookup_security(void *volatile *cache, const char *sym_name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_security_handle();
        fn = (h != 0) ? dlsym(h, sym_name) : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_SENTINEL) ? 0 : fn;
}

static void *ctb_lookup_cf(void *volatile *cache, const char *sym_name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_cf_handle();
        fn = (h != 0) ? dlsym(h, sym_name) : 0;
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(cache, fn, __ATOMIC_RELEASE);
    }
    return (fn == CTB_SENTINEL) ? 0 : fn;
}

struct ctb_cssm_data {
    size_t   length;
    uint8_t *data;
};

const void *SecCertificateCreateWithData(const void *allocator, const void *cf_data) {
    typedef const void *(*fn_t)(const void *, const void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_security(&s_fn, "SecCertificateCreateWithData");
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, allocator, cf_data);
    }
    if (cf_data == 0) {
        return 0;
    }
    typedef const uint8_t *(*cfdata_ptr_fn)(const void *);
    typedef long (*cfdata_len_fn)(const void *);
    typedef int32_t (*create_from_fn)(
        const struct ctb_cssm_data *,
        uint32_t,
        uint32_t,
        const void **
    );
    static void *volatile s_ptr = 0;
    static void *volatile s_len = 0;
    static void *volatile s_from = 0;
    cfdata_ptr_fn get_ptr = (cfdata_ptr_fn)ctb_lookup_cf(&s_ptr, "CFDataGetBytePtr");
    cfdata_len_fn get_len = (cfdata_len_fn)ctb_lookup_cf(&s_len, "CFDataGetLength");
    create_from_fn create_from =
        (create_from_fn)ctb_lookup_security(&s_from, "SecCertificateCreateFromData");
    if (get_ptr == 0 || get_len == 0 || create_from == 0) {
        return 0;
    }
    long len = CTB_DARWIN_CALL1(long, get_len, cf_data);
    const uint8_t *bytes = CTB_DARWIN_CALL1(const uint8_t *, get_ptr, cf_data);
    if (len <= 0 || bytes == 0) {
        return 0;
    }
    struct ctb_cssm_data cd;
    cd.length = (size_t)len;
    cd.data = (uint8_t *)(uintptr_t)bytes;
    const void *cert_out = 0;
    /* CSSM_CERT_X_509v3 == 1, CSSM_CERT_ENCODING_DER == 3 */
    if (CTB_DARWIN_CALL4(int32_t, create_from, &cd, 1, 3, &cert_out) == 0) {
        return cert_out;
    }
    return 0;
}

const void *SecCertificateCopyData(const void *certificate) {
    typedef const void *(*fn_t)(const void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_security(&s_fn, "SecCertificateCopyData");
    if (native != 0) {
        return CTB_DARWIN_CALL1(const void *, native, certificate);
    }
    if (certificate == 0) {
        return 0;
    }
    typedef int32_t (*get_data_fn)(const void *, struct ctb_cssm_data *);
    typedef const void *(*cfdata_create_fn)(const void *, const uint8_t *, long);
    static void *volatile s_get = 0;
    static void *volatile s_create = 0;
    get_data_fn get_data =
        (get_data_fn)ctb_lookup_security(&s_get, "SecCertificateGetData");
    cfdata_create_fn cf_create =
        (cfdata_create_fn)ctb_lookup_cf(&s_create, "CFDataCreate");
    if (get_data == 0 || cf_create == 0) {
        return 0;
    }
    struct ctb_cssm_data cd;
    cd.length = 0;
    cd.data = 0;
    if (CTB_DARWIN_CALL2(int32_t, get_data, certificate, &cd) == 0 && cd.data != 0) {
        return CTB_DARWIN_CALL3(const void *, cf_create, 0, cd.data, (long)cd.length);
    }
    return 0;
}

const void *SecCertificateCopySubjectSummary(const void *certificate) {
    typedef const void *(*fn_t)(const void *);
    static void *volatile s_fn = 0;
    fn_t native =
        (fn_t)ctb_lookup_security(&s_fn, "SecCertificateCopySubjectSummary");
    if (native != 0) {
        return CTB_DARWIN_CALL1(const void *, native, certificate);
    }
    typedef const void *(*cfstr_c_fn)(const void *, const char *, uint32_t);
    static void *volatile s_cfstr = 0;
    cfstr_c_fn create_str =
        (cfstr_c_fn)ctb_lookup_cf(&s_cfstr, "CFStringCreateWithCString");
    if (create_str != 0) {
        /* kCFStringEncodingUTF8 == 0x08000100 */
        return CTB_DARWIN_CALL3(const void *, create_str, 0, "certificate", 0x08000100u);
    }
    return 0;
}

const void *SecPolicyCreateSSL(unsigned char server, const void *hostname) {
    typedef const void *(*fn_t)(unsigned char, const void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_security(&s_fn, "SecPolicyCreateSSL");
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, server, hostname);
    }
    /* Fallback to Mac OS X 10.3+ SecPolicySearchCreate(CSSM_CERT_X_509v3, &CSSMOID_APPLE_TP_SSL, 0, &search) */
    typedef int32_t (*search_create_fn)(
        uint32_t,
        const struct ctb_cssm_data *,
        const void *,
        void **
    );
    typedef int32_t (*search_next_fn)(void *, const void **);
    typedef void (*cfrelease_fn)(const void *);
    static void *volatile s_sc = 0;
    static void *volatile s_sn = 0;
    static void *volatile s_oid = 0;
    static void *volatile s_rel = 0;
    search_create_fn sc =
        (search_create_fn)ctb_lookup_security(&s_sc, "SecPolicySearchCreate");
    search_next_fn sn =
        (search_next_fn)ctb_lookup_security(&s_sn, "SecPolicySearchCopyNext");
    const struct ctb_cssm_data *ssl_oid =
        (const struct ctb_cssm_data *)ctb_lookup_security(&s_oid, "CSSMOID_APPLE_TP_SSL");
    cfrelease_fn cf_rel = (cfrelease_fn)ctb_lookup_cf(&s_rel, "CFRelease");
    if (sc != 0 && sn != 0 && ssl_oid != 0) {
        void *search_ref = 0;
        if (CTB_DARWIN_CALL4(int32_t, sc, 1 /* CSSM_CERT_X_509v3 */, ssl_oid, 0, &search_ref) == 0 && search_ref != 0) {
            const void *policy_ref = 0;
            (void)CTB_DARWIN_CALL2(int32_t, sn, search_ref, &policy_ref);
            if (cf_rel != 0) {
                CTB_DARWIN_CALL1_VOID(cf_rel, search_ref);
            }
            return policy_ref;
        }
    }
    return 0;
}

int32_t SecTrustSetAnchorCertificatesOnly(
    const void *trust,
    unsigned char anchorCertificatesOnly
) {
    typedef int32_t (*fn_t)(const void *, unsigned char);
    static void *volatile s_fn = 0;
    fn_t native =
        (fn_t)ctb_lookup_security(&s_fn, "SecTrustSetAnchorCertificatesOnly");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, trust, anchorCertificatesOnly);
    }
    return 0;
}

int32_t SecTrustSetOCSPResponse(const void *trust, const void *responseData) {
    typedef int32_t (*fn_t)(const void *, const void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_security(&s_fn, "SecTrustSetOCSPResponse");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, trust, responseData);
    }
    return 0;
}

int32_t SecTrustSettingsCopyCertificates(int domain, const void **certsOut) {
    typedef int32_t (*fn_t)(int, const void **);
    static void *volatile s_fn = 0;
    fn_t native =
        (fn_t)ctb_lookup_security(&s_fn, "SecTrustSettingsCopyCertificates");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, domain, certsOut);
    }
    if (domain == 2 /* kSecTrustSettingsDomainSystem */) {
        return SecTrustCopyAnchorCertificates(certsOut);
    }
    if (certsOut != 0) {
        *certsOut = 0;
    }
    return -25300 /* errSecItemNotFound */;
}

int32_t SecTrustSettingsCopyTrustSettings(
    const void *certRef,
    int domain,
    const void **trustSettings
) {
    typedef int32_t (*fn_t)(const void *, int, const void **);
    static void *volatile s_fn = 0;
    fn_t native =
        (fn_t)ctb_lookup_security(&s_fn, "SecTrustSettingsCopyTrustSettings");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int32_t, native, certRef, domain, trustSettings);
    }
    if (trustSettings != 0) {
        *trustSettings = 0;
    }
    return -25300 /* errSecItemNotFound */;
}

/* ========================================================================== *
 * 15. Remaining 10.5+ BSD Syscall & Fortify/SSP Helpers                      *
 * ========================================================================== */

static int ctb_resolve_verified_fd_path(
    int fd,
    char out_path[PATH_MAX],
    struct ctb_stat_inode64 *out_st
);

int fsetattrlist(
    int fd,
    void *attrList,
    void *attrBuf,
    size_t attrBufSize,
    unsigned long options
) {
    typedef int (*fn_t)(int, void *, void *, size_t, unsigned long);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fsetattrlist");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, fd, attrList, attrBuf, attrBufSize, options);
    }
    const struct ctb_attrlist *al = (const struct ctb_attrlist *)attrList;
    if (al != 0 &&
        al->volattr == 0 && al->dirattr == 0 &&
        al->fileattr == 0 && al->forkattr == 0 &&
        (al->commonattr & ~(CTB_ATTR_CMN_MODTIME | CTB_ATTR_CMN_ACCTIME)) == 0) {
        if (al->commonattr == 0) {
            return 0;
        }
        if (attrBuf == 0) {
            errno = EFAULT;
            return -1;
        }
        int has_mod = (al->commonattr & CTB_ATTR_CMN_MODTIME) != 0;
        int has_acc = (al->commonattr & CTB_ATTR_CMN_ACCTIME) != 0;
        size_t needed =
            ((size_t)has_mod + (size_t)has_acc) * sizeof(struct timespec);
        if (attrBufSize < needed) {
            errno = EINVAL;
            return -1;
        }
        struct ctb_stat_inode64 cur;
        if (!has_mod || !has_acc) {
            if (ctb_fstat_inode64(fd, &cur) != 0) {
                return -1;
            }
        }
        const struct timespec *ts = (const struct timespec *)attrBuf;
        size_t idx = 0;
        struct timeval tv[2];
        if (has_mod) {
            tv[1].tv_sec = ts[idx].tv_sec;
            tv[1].tv_usec = (int32_t)(ts[idx].tv_nsec / 1000);
            idx++;
        } else {
            tv[1].tv_sec = cur.st_mtime_sec;
            tv[1].tv_usec = cur.st_mtime_nsec / 1000;
        }
        if (has_acc) {
            tv[0].tv_sec = ts[idx].tv_sec;
            tv[0].tv_usec = (int32_t)(ts[idx].tv_nsec / 1000);
        } else {
            tv[0].tv_sec = cur.st_atime_sec;
            tv[0].tv_usec = cur.st_atime_nsec / 1000;
        }
        return futimes(fd, tv);
    }
    char pathbuf[PATH_MAX];
    struct ctb_stat_inode64 fd_st;
    if (ctb_resolve_verified_fd_path(fd, pathbuf, &fd_st) != 0) {
        return -1;
    }
    if (ctb_is_pre_darwin8_non_hfs(fd_st.st_dev)) {
        /* Pre-Darwin-8 non-HFS volumes lack `fsetattrlist` and
         * `FSOPT_NOFOLLOW` `setattrlist` support. */
        errno = ENOTSUP;
        return -1;
    }
    return setattrlist(pathbuf, attrList, attrBuf, attrBufSize, options | CTB_FSOPT_NOFOLLOW);
}

int lchmod(const char *path, mode_t mode) {
    typedef int (*fn_t)(const char *, mode_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "lchmod");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, mode);
    }
    #define CTB_ATTR_CMN_ACCESSMASK 0x00020000u
    struct ctb_attrlist al;
    uint32_t mask = (uint32_t)mode;
    memset(&al, 0, sizeof(al));
    al.bitmapcount = CTB_ATTR_BIT_MAP_COUNT;
    al.commonattr = CTB_ATTR_CMN_ACCESSMASK;
    return setattrlist(path, &al, &mask, sizeof(mask), CTB_FSOPT_NOFOLLOW);
}

static int ctb_resolve_verified_fd_path(
    int fd,
    char out_path[PATH_MAX],
    struct ctb_stat_inode64 *out_st
) {
    struct ctb_stat_inode64 fd_st;
    if (ctb_fstat_inode64(fd, &fd_st) != 0) {
        return -1;
    }
    if (out_st != 0) {
        *out_st = fd_st;
    }
    if (ctb_get_fd_path(fd, out_path) != 0) {
        errno = EBADF;
        return -1;
    }
    struct ctb_stat_inode64 path_st;
    if (ctb_lstat_inode64(out_path, &path_st) == 0
        && path_st.st_dev == fd_st.st_dev
        && path_st.st_ino == fd_st.st_ino) {
        return 0;
    }
    /* If renamed within the same parent directory, scan parent for matching inode. */
    char *slash = strrchr(out_path, '/');
    if (slash != 0) {
        char parent[PATH_MAX];
        size_t dir_len = (slash == out_path) ? 1u : (size_t)(slash - out_path);
        if (dir_len < sizeof(parent)) {
            memcpy(parent, out_path, dir_len);
            parent[dir_len] = '\0';
            void *dp = ctb_opendir_impl(parent);
            if (dp != 0) {
                int found = 0;
                for (;;) {
                    struct ctb_dirent_inode64 *de = ctb_readdir_inode64(dp);
                    if (de == 0) {
                        break;
                    }
                    if (de->d_ino == fd_st.st_ino
                        && strcmp(de->d_name, ".") != 0
                        && strcmp(de->d_name, "..") != 0) {
                        size_t nlen = strlen(de->d_name);
                        int need_slash = (parent[dir_len - 1] != '/');
                        if (dir_len + (size_t)need_slash + nlen < PATH_MAX) {
                            memcpy(out_path, parent, dir_len);
                            size_t p = dir_len;
                            if (need_slash) {
                                out_path[p++] = '/';
                            }
                            memcpy(out_path + p, de->d_name, nlen + 1);
                            ctb_record_fd_path(fd, out_path);
                            found = 1;
                        }
                        break;
                    }
                }
                (void)ctb_closedir_u2003(dp);
                if (found) {
                    return 0;
                }
            }
        }
    }
    errno = ENOENT;
    return -1;
}

int futimes(int fd, const struct timeval tv[2]) {
    typedef int (*fn_t)(int, const struct timeval[2]);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "futimes");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, fd, tv);
    }
    char pathbuf[PATH_MAX];
    struct ctb_stat_inode64 fd_st;
    if (ctb_resolve_verified_fd_path(fd, pathbuf, &fd_st) != 0) {
        if (errno == ENOENT) {
            /* Open unlinked descriptor on pre-futimes kernel: never touch a
             * replacement file at the old path. */
            return 0;
        }
        return -1;
    }
    return utimes(pathbuf, tv);
}

int lutimes(const char *path, const struct timeval tv[2]) {
    typedef int (*fn_t)(const char *, const struct timeval[2]);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "lutimes");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, tv);
    }
    if (tv == 0) {
        return utimensat(CTB_AT_FDCWD, path, 0, CTB_AT_SYMLINK_NOFOLLOW);
    }
    struct timespec ts[2];
    ts[0].tv_sec = tv[0].tv_sec;
    ts[0].tv_nsec = (long)tv[0].tv_usec * 1000L;
    ts[1].tv_sec = tv[1].tv_sec;
    ts[1].tv_nsec = (long)tv[1].tv_usec * 1000L;
    return utimensat(CTB_AT_FDCWD, path, ts, CTB_AT_SYMLINK_NOFOLLOW);
}

int setsockopt(
    int socket_fd,
    int level,
    int option_name,
    const void *option_value,
    uint32_t option_len
) {
    typedef int (*fn_t)(int, int, int, const void *, uint32_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "setsockopt");
    if (native == 0) {
        errno = ENOSYS;
        return -1;
    }
    int saved_err = errno;
    int rc = CTB_DARWIN_CALL5(
        int,
        native,
        socket_fd,
        level,
        option_name,
        option_value,
        option_len
    );
    /*
     * `SO_NOSIGPIPE` (`0x1022` at `SOL_SOCKET` `0xffff`) was introduced in
     * Mac OS X 10.2 Jaguar (`Darwin 6`). Pre-10.2 kernels (`Darwin 1.2` and
     * `Rhapsody 5.3`) return `ENOPROTOOPT` (42), causing Rust `std` Unix
     * domain socket creation to abort even though Rust `std` already masks
     * `SIGPIPE` to `SIG_IGN` at process startup.
     */
    if (rc == -1 && level == 0xffff && option_name == 0x1022
        && (errno == ENOPROTOOPT || errno == EINVAL)) {
        errno = saved_err;
        return 0;
    }
    return rc;
}

int setgroups(int ngroups, const gid_t *gidset) {
    typedef int (*fn_t)(int, const gid_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "setgroups");
    if (native == 0) {
        errno = ENOSYS;
        return -1;
    }
    int rc = CTB_DARWIN_CALL2(int, native, ngroups, gidset);
    /*
     * 4.4BSD / Rhapsody 5.3 / early XNU (`kern_prot.c`) rejects
     * `setgroups(0, NULL)` with `EINVAL` (`gidsetsize < 1`). Rust `std`
     * `CommandExt::uid().gid()` calls `setgid(gid)` followed by
     * `setgroups(0, NULL)` to drop supplementary root groups; retry with the
     * current effective GID as the sole group.
     */
    if (rc == -1 && ngroups == 0 && errno == EINVAL) {
        gid_t egid = getegid();
        rc = CTB_DARWIN_CALL2(int, native, 1, &egid);
    }
    return rc;
}

struct ctb_sf_hdtr {
    struct iovec *headers;
    int           hdr_cnt;
    struct iovec *trailers;
    int           trl_cnt;
};

int sendfile(int fd, int s, off_t offset, off_t *len, void *hdtr_ptr, int flags) {
    typedef int (*fn_t)(int, int, off_t, off_t *, void *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sendfile");
    if (native != 0) {
        return ctb_darwin_call_sendfile((const void *)(uintptr_t)native, fd, s, (int64_t)offset, (int64_t *)len, hdtr_ptr, flags);
    }
    if (len == 0 || offset < 0) {
        errno = (len == 0) ? EFAULT : EINVAL;
        return -1;
    }
    off_t req_bytes = *len;
    off_t sent_total = 0;
    const struct ctb_sf_hdtr *hdtr = (const struct ctb_sf_hdtr *)hdtr_ptr;

    if (hdtr != 0 && hdtr->headers != 0 && hdtr->hdr_cnt > 0) {
        for (int i = 0; i < hdtr->hdr_cnt; i++) {
            const uint8_t *p = (const uint8_t *)hdtr->headers[i].iov_base;
            size_t rem = hdtr->headers[i].iov_len;
            while (rem > 0) {
                ssize_t nw = write(s, p, rem);
                if (nw < 0) {
                    if (errno == EINTR) {
                        continue;
                    }
                    *len = sent_total;
                    return -1;
                }
                p += nw;
                rem -= (size_t)nw;
                sent_total += (off_t)nw;
            }
        }
    }

    uint8_t buf[16384];
    off_t file_off = offset;
    off_t file_rem = req_bytes;
    for (;;) {
        size_t chunk = sizeof(buf);
        if (req_bytes > 0) {
            if (file_rem <= 0) {
                break;
            }
            if ((off_t)chunk > file_rem) {
                chunk = (size_t)file_rem;
            }
        }
        ssize_t nr = pread(fd, buf, chunk, file_off);
        if (nr < 0) {
            if (errno == EINTR) {
                continue;
            }
            *len = sent_total;
            return -1;
        }
        if (nr == 0) {
            break;
        }
        size_t off_w = 0;
        while (off_w < (size_t)nr) {
            ssize_t nw = write(s, buf + off_w, (size_t)nr - off_w);
            if (nw < 0) {
                if (errno == EINTR) {
                    continue;
                }
                *len = sent_total;
                return -1;
            }
            off_w += (size_t)nw;
            sent_total += (off_t)nw;
        }
        file_off += (off_t)nr;
        if (req_bytes > 0) {
            file_rem -= (off_t)nr;
        }
    }

    if (hdtr != 0 && hdtr->trailers != 0 && hdtr->trl_cnt > 0) {
        for (int i = 0; i < hdtr->trl_cnt; i++) {
            const uint8_t *p = (const uint8_t *)hdtr->trailers[i].iov_base;
            size_t rem = hdtr->trailers[i].iov_len;
            while (rem > 0) {
                ssize_t nw = write(s, p, rem);
                if (nw < 0) {
                    if (errno == EINTR) {
                        continue;
                    }
                    *len = sent_total;
                    return -1;
                }
                p += nw;
                rem -= (size_t)nw;
                sent_total += (off_t)nw;
            }
        }
    }

    *len = sent_total;
    return 0;
}

uintptr_t __stack_chk_guard = 0x595e9fbdUL;

void __stack_chk_fail(void) {
    abort();
}

void *__memcpy_chk(void *dst, const void *src, size_t len, size_t dstlen) {
    if (len > dstlen) {
        abort();
    }
    return memcpy(dst, src, len);
}

void *__memmove_chk(void *dst, const void *src, size_t len, size_t dstlen) {
    if (len > dstlen) {
        abort();
    }
    return memmove(dst, src, len);
}

void *__memset_chk(void *dst, int val, size_t len, size_t dstlen) {
    if (len > dstlen) {
        abort();
    }
    return memset(dst, val, len);
}

int __vsnprintf_chk(
    char *str,
    size_t len,
    int flags,
    size_t slen,
    const char *format,
    va_list ap
) {
    (void)flags;
    if (len > slen) {
        abort();
    }
    return vsnprintf(str, len, format, ap);
}

int __snprintf_chk(
    char *str,
    size_t len,
    int flags,
    size_t slen,
    const char *format,
    ...
) {
    va_list ap;
    va_start(ap, format);
    int rc = __vsnprintf_chk(str, len, flags, slen, format, ap);
    va_end(ap);
    return rc;
}

/* ========================================================================== *
 * 16. `kevent` (`EV_RECEIPT` + `EVFILT_USER` Self-Pipe for Tokio/mio, 10.6+) *
 * ========================================================================== */

struct ctb_kevent32 {
    uintptr_t ident;
    int16_t   filter;
    uint16_t  flags;
    uint32_t  fflags;
    intptr_t  data;
    void     *udata;
};

#define CTB_EVFILT_READ   (-1)
#define CTB_EVFILT_WRITE  (-2)
#define CTB_EVFILT_USER   (-10)
#define CTB_EV_ADD        0x0001u
#define CTB_EV_DELETE     0x0002u
#define CTB_EV_ENABLE     0x0004u
#define CTB_EV_DISABLE    0x0008u
#define CTB_EV_ONESHOT    0x0010u
#define CTB_EV_CLEAR      0x0020u
#define CTB_EV_RECEIPT    0x0040u
#define CTB_EV_ERROR      0x4000u
#define CTB_NOTE_TRIGGER  0x01000000u

#define CTB_MAX_KQ_WAKERS 256
#define CTB_SIM_KQ_MAX    32
#define CTB_SIM_KNOTE_MAX 128

struct ctb_kq_waker_slot {
    int       active;
    int       waker_kq_fd;
    uintptr_t user_ident;
    void     *udata;
    int       pipe_r;
    int       pipe_w;
};

struct ctb_sim_knote {
    int       active;
    int       disabled;
    int       oneshot;
    uintptr_t ident;
    int16_t   filter;
    uint16_t  flags;
    void     *udata;
};

struct ctb_sim_kq {
    int                  active;
    int                  kq_fd;
    struct ctb_sim_knote notes[CTB_SIM_KNOTE_MAX];
};

static pthread_mutex_t s_kq_mutex = PTHREAD_MUTEX_INITIALIZER;
static struct ctb_kq_waker_slot s_kq_wakers[CTB_MAX_KQ_WAKERS];
static struct ctb_sim_kq s_sim_kqs[CTB_SIM_KQ_MAX];

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
static int ctb_is_sim_kqueue_fd(int fd) {
    int ok = 0;
    pthread_mutex_lock(&s_kq_mutex);
    for (int i = 0; i < CTB_SIM_KQ_MAX; i++) {
        if (s_sim_kqs[i].active && s_sim_kqs[i].kq_fd == fd) {
            ok = 1;
            break;
        }
    }
    pthread_mutex_unlock(&s_kq_mutex);
    return ok;
}
#endif

static int ctb_raw_close(int fd) {
    typedef int (*fn_t)(int);
    static void *volatile s_nc_u2003 = 0;
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_nc_u2003, "close$NOCANCEL$UNIX2003");
    if (fn == 0) {
        fn = (fn_t)ctb_lookup_libsystem(&s_u2003, "close$UNIX2003");
    }
    if (fn == 0) {
        fn = (fn_t)ctb_lookup_libsystem(&s_base, "close");
    }
    return (fn != 0) ? CTB_DARWIN_CALL1(int, fn, fd) : -1;
}

static int ctb_raw_select(
    int nfds,
    fd_set *rfds,
    fd_set *wfds,
    fd_set *efds,
    struct timeval *tv
) {
    typedef int (*fn_t)(int, fd_set *, fd_set *, fd_set *, struct timeval *);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_u2003, "select$1050");
    if (fn == 0) {
        fn = (fn_t)ctb_lookup_libsystem(&s_base, "select");
    }
    if (fn == 0) {
        errno = ENOSYS;
        return -1;
    }
    return CTB_DARWIN_CALL5(int, fn, nfds, rfds, wfds, efds, tv);
}

static int ctb_raw_kqueue(void) {
    typedef int (*fn_t)(void);
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "kqueue");
    if (fn != 0) {
        return CTB_DARWIN_CALL0(int, fn);
    }
    /* Progressive-enhancement select()-backed kqueue for pre-10.3 Darwin
     * (Mac OS X 10.0 Public Beta and Mac OS X Server 1.0 / Rhapsody 5.3). */
    int fd = ctb_open_common("/dev/null", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (fd < 0) {
        return -1;
    }
    int placed = 0;
    pthread_mutex_lock(&s_kq_mutex);
    for (int i = 0; i < CTB_SIM_KQ_MAX; i++) {
        if (!s_sim_kqs[i].active) {
            memset(&s_sim_kqs[i], 0, sizeof(s_sim_kqs[i]));
            s_sim_kqs[i].active = 1;
            s_sim_kqs[i].kq_fd = fd;
            placed = 1;
            break;
        }
    }
    pthread_mutex_unlock(&s_kq_mutex);
    if (!placed) {
        (void)ctb_raw_close(fd);
        errno = ENOMEM;
        return -1;
    }
    return fd;
}

int kqueue(void) {
    return ctb_raw_kqueue();
}

static int ctb_sim_kevent(
    int kq,
    const struct ctb_kevent32 *changelist,
    int nchanges,
    struct ctb_kevent32 *eventlist,
    int nevents,
    const struct timespec *timeout
) {
    pthread_mutex_lock(&s_kq_mutex);
    struct ctb_sim_kq *skq = 0;
    for (int i = 0; i < CTB_SIM_KQ_MAX; i++) {
        if (s_sim_kqs[i].active && s_sim_kqs[i].kq_fd == kq) {
            skq = &s_sim_kqs[i];
            break;
        }
    }
    if (skq == 0) {
        pthread_mutex_unlock(&s_kq_mutex);
        errno = EBADF;
        return -1;
    }

    for (int c = 0; c < nchanges; c++) {
        const struct ctb_kevent32 *chg = &changelist[c];
        if (chg->filter != CTB_EVFILT_READ && chg->filter != CTB_EVFILT_WRITE) {
            pthread_mutex_unlock(&s_kq_mutex);
            errno = EINVAL;
            return -1;
        }
        int existing = -1;
        int free_slot = -1;
        for (int n = 0; n < CTB_SIM_KNOTE_MAX; n++) {
            if (skq->notes[n].active) {
                if (skq->notes[n].ident == chg->ident
                    && skq->notes[n].filter == chg->filter) {
                    existing = n;
                    break;
                }
            } else if (free_slot < 0) {
                free_slot = n;
            }
        }
        if ((chg->flags & CTB_EV_DELETE) != 0) {
            if (existing < 0) {
                pthread_mutex_unlock(&s_kq_mutex);
                errno = ENOENT;
                return -1;
            }
            skq->notes[existing].active = 0;
            continue;
        }
        if ((chg->flags & CTB_EV_ADD) != 0) {
            int idx = (existing >= 0) ? existing : free_slot;
            if (idx < 0) {
                pthread_mutex_unlock(&s_kq_mutex);
                errno = ENOMEM;
                return -1;
            }
            skq->notes[idx].active = 1;
            skq->notes[idx].ident = chg->ident;
            skq->notes[idx].filter = chg->filter;
            skq->notes[idx].flags = chg->flags;
            skq->notes[idx].udata = chg->udata;
            skq->notes[idx].oneshot = (chg->flags & CTB_EV_ONESHOT) != 0;
            if ((chg->flags & CTB_EV_DISABLE) != 0) {
                skq->notes[idx].disabled = 1;
            } else if ((chg->flags & CTB_EV_ENABLE) != 0 || existing < 0) {
                skq->notes[idx].disabled = 0;
            }
            continue;
        }
        if (existing < 0) {
            pthread_mutex_unlock(&s_kq_mutex);
            errno = ENOENT;
            return -1;
        }
        if ((chg->flags & CTB_EV_DISABLE) != 0) {
            skq->notes[existing].disabled = 1;
        }
        if ((chg->flags & CTB_EV_ENABLE) != 0) {
            skq->notes[existing].disabled = 0;
        }
    }
    pthread_mutex_unlock(&s_kq_mutex);

    if (nevents <= 0 || eventlist == 0) {
        return 0;
    }

    int has_deadline = (timeout != 0);
    uint64_t deadline_ns = 0;
    if (has_deadline) {
        uint64_t wait_ns = ((uint64_t)timeout->tv_sec * 1000000000ULL)
            + (uint64_t)timeout->tv_nsec;
        deadline_ns = ctb_monotonic_ns() + wait_ns;
    }

    for (;;) {
        fd_set rfds;
        fd_set wfds;
        FD_ZERO(&rfds);
        FD_ZERO(&wfds);
        int maxfd = -1;

        pthread_mutex_lock(&s_kq_mutex);
        int still_valid = skq->active && (skq->kq_fd == kq);
        if (still_valid) {
            for (int n = 0; n < CTB_SIM_KNOTE_MAX; n++) {
                if (skq->notes[n].active && !skq->notes[n].disabled) {
                    int fd = (int)skq->notes[n].ident;
                    if (fd >= 0 && fd < FD_SETSIZE) {
                        if (skq->notes[n].filter == CTB_EVFILT_READ) {
                            FD_SET(fd, &rfds);
                        } else if (skq->notes[n].filter == CTB_EVFILT_WRITE) {
                            FD_SET(fd, &wfds);
                        }
                        if (fd > maxfd) {
                            maxfd = fd;
                        }
                    }
                }
            }
        }
        pthread_mutex_unlock(&s_kq_mutex);

        if (!still_valid) {
            errno = EBADF;
            return -1;
        }

        struct timeval slice_tv;
        if (has_deadline) {
            uint64_t now_ns = ctb_monotonic_ns();
            if (now_ns >= deadline_ns) {
                slice_tv.tv_sec = 0;
                slice_tv.tv_usec = 0;
            } else {
                uint64_t rem_ns = deadline_ns - now_ns;
                if (rem_ns > 20000000ULL) {
                    rem_ns = 20000000ULL;
                }
                slice_tv.tv_sec = (time_t)(rem_ns / 1000000000ULL);
                slice_tv.tv_usec = (suseconds_t)((rem_ns % 1000000000ULL + 999ULL) / 1000ULL);
            }
        } else {
            slice_tv.tv_sec = 0;
            slice_tv.tv_usec = 20000;
        }

        int rc = ctb_raw_select(maxfd + 1, &rfds, &wfds, 0, &slice_tv);
        if (rc < 0) {
            if (errno == EINTR && (!has_deadline || ctb_monotonic_ns() < deadline_ns)) {
                continue;
            }
            return -1;
        }

        if (rc > 0) {
            int out_count = 0;
            pthread_mutex_lock(&s_kq_mutex);
            if (skq->active && skq->kq_fd == kq) {
                for (int n = 0; n < CTB_SIM_KNOTE_MAX && out_count < nevents; n++) {
                    if (!skq->notes[n].active || skq->notes[n].disabled) {
                        continue;
                    }
                    int fd = (int)skq->notes[n].ident;
                    if (fd < 0 || fd >= FD_SETSIZE) {
                        continue;
                    }
                    int ready = 0;
                    if (skq->notes[n].filter == CTB_EVFILT_READ && FD_ISSET(fd, &rfds)) {
                        ready = 1;
                    } else if (skq->notes[n].filter == CTB_EVFILT_WRITE && FD_ISSET(fd, &wfds)) {
                        ready = 1;
                    }
                    if (ready) {
                        eventlist[out_count].ident = skq->notes[n].ident;
                        eventlist[out_count].filter = skq->notes[n].filter;
                        eventlist[out_count].flags = skq->notes[n].flags;
                        eventlist[out_count].fflags = 0;
                        eventlist[out_count].data = 1;
                        eventlist[out_count].udata = skq->notes[n].udata;
                        if (skq->notes[n].oneshot) {
                            skq->notes[n].active = 0;
                        }
                        out_count++;
                    }
                }
            }
            pthread_mutex_unlock(&s_kq_mutex);
            if (out_count > 0) {
                return out_count;
            }
        }

        if (has_deadline && ctb_monotonic_ns() >= deadline_ns) {
            return 0;
        }
    }
}

static int ctb_raw_kevent(
    int kq,
    const struct ctb_kevent32 *changelist,
    int nchanges,
    struct ctb_kevent32 *eventlist,
    int nevents,
    const struct timespec *timeout
) {
    typedef int (*fn_t)(
        int,
        const struct ctb_kevent32 *,
        int,
        struct ctb_kevent32 *,
        int,
        const struct timespec *
    );
    static void *volatile s_fn = 0;
    fn_t fn = (fn_t)ctb_lookup_libsystem(&s_fn, "kevent");
    if (fn != 0) {
        return CTB_DARWIN_CALL6(int, fn, kq, changelist, nchanges, eventlist, nevents, timeout);
    }
    return ctb_sim_kevent(kq, changelist, nchanges, eventlist, nevents, timeout);
}

static int ctb_has_native_evfilt_user(void) {
    static int volatile s_has = 0;
    int v = __atomic_load_n(&s_has, __ATOMIC_ACQUIRE);
    if (v != 0) {
        return v > 0;
    }
    static void *volatile s_kq_probe = 0;
    if (ctb_lookup_libsystem(&s_kq_probe, "kqueue") == 0) {
        __atomic_store_n(&s_has, -1, __ATOMIC_RELEASE);
        return 0;
    }
    int kq = ctb_raw_kqueue();
    int ok = 0;
    if (kq >= 0) {
        struct ctb_kevent32 ev;
        struct timespec zts = { 0, 0 };
        memset(&ev, 0, sizeof(ev));
        ev.ident = 0;
        ev.filter = CTB_EVFILT_USER;
        ev.flags = CTB_EV_ADD | CTB_EV_CLEAR | CTB_EV_RECEIPT;
        int rc = ctb_raw_kevent(kq, &ev, 1, &ev, 1, &zts);
        if (rc == 1 && (ev.flags & CTB_EV_ERROR) != 0 && ev.data == 0) {
            ok = 1;
        }
        (void)ctb_raw_close(kq);
    }
    v = ok ? 1 : -1;
    __atomic_store_n(&s_has, v, __ATOMIC_RELEASE);
    return v > 0;
}

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
struct ctb_kq_alias {
    int active;
    int alias_fd;
    int real_kq_fd;
};

static struct ctb_kq_alias s_kq_aliases[CTB_MAX_KQ_WAKERS];

static int ctb_register_kq_alias(int real_kq) {
    int dummy = open("/dev/null", O_RDONLY);
    if (dummy < 0) {
        return -1;
    }
    (void)ctb_raw_fcntl(dummy, F_SETFD, FD_CLOEXEC);
    pthread_mutex_lock(&s_kq_mutex);
    int placed = 0;
    for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
        if (!s_kq_aliases[i].active) {
            s_kq_aliases[i].active = 1;
            s_kq_aliases[i].alias_fd = dummy;
            s_kq_aliases[i].real_kq_fd = real_kq;
            placed = 1;
            break;
        }
    }
    pthread_mutex_unlock(&s_kq_mutex);
    if (!placed) {
        (void)ctb_raw_close(dummy);
        errno = ENOMEM;
        return -1;
    }
    errno = 0;
    return dummy;
}

static int ctb_resolve_kq_alias(int fd) {
    int out = fd;
    pthread_mutex_lock(&s_kq_mutex);
    for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
        if (s_kq_aliases[i].active && s_kq_aliases[i].alias_fd == fd) {
            out = s_kq_aliases[i].real_kq_fd;
            break;
        }
    }
    pthread_mutex_unlock(&s_kq_mutex);
    return out;
}
#endif

static void ctb_cleanup_kq_waker_on_close(int fd) {
    int r_to_close = -1;
    int w_to_close = -1;
    pthread_mutex_lock(&s_kq_mutex);
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    int was_alias = 0;
    for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
        if (s_kq_aliases[i].active && s_kq_aliases[i].alias_fd == fd) {
            s_kq_aliases[i].active = 0;
            was_alias = 1;
        } else if (s_kq_aliases[i].active && s_kq_aliases[i].real_kq_fd == fd) {
            s_kq_aliases[i].active = 0;
        }
    }
    if (was_alias) {
        pthread_mutex_unlock(&s_kq_mutex);
        return;
    }
#endif
    for (int i = 0; i < CTB_SIM_KQ_MAX; i++) {
        if (s_sim_kqs[i].active && s_sim_kqs[i].kq_fd == fd) {
            s_sim_kqs[i].active = 0;
            break;
        }
    }
    for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
        if (s_kq_wakers[i].active && s_kq_wakers[i].waker_kq_fd == fd) {
            r_to_close = s_kq_wakers[i].pipe_r;
            w_to_close = s_kq_wakers[i].pipe_w;
            s_kq_wakers[i].active = 0;
            break;
        }
    }
    pthread_mutex_unlock(&s_kq_mutex);
    if (r_to_close >= 0) {
        (void)ctb_raw_close(r_to_close);
    }
    if (w_to_close >= 0) {
        (void)ctb_raw_close(w_to_close);
    }
}

int ctb_close_nocancel_u2003(int fd) CTB_ASM_SYM("close$NOCANCEL$UNIX2003");
int ctb_close_nocancel_u2003(int fd) {
    ctb_forget_fd_path(fd);
    if (!ctb_has_native_evfilt_user() && fd >= 0) {
        ctb_cleanup_kq_waker_on_close(fd);
    }
    return ctb_raw_close(fd);
}

int ctb_close_nocancel(int fd) CTB_ASM_SYM("close$NOCANCEL");
int ctb_close_nocancel(int fd) {
    ctb_forget_fd_path(fd);
    if (!ctb_has_native_evfilt_user() && fd >= 0) {
        ctb_cleanup_kq_waker_on_close(fd);
    }
    return ctb_raw_close(fd);
}

int ctb_close_u2003(int fd) CTB_ASM_SYM("close$UNIX2003");
int ctb_close_u2003(int fd) {
    ctb_forget_fd_path(fd);
    if (!ctb_has_native_evfilt_user() && fd >= 0) {
        ctb_cleanup_kq_waker_on_close(fd);
    }
    return ctb_raw_close(fd);
}

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
int close(int fd) {
    return ctb_close_u2003(fd);
}
#endif

static int ctb_handle_evfilt_user_change(
    int kq,
    const struct ctb_kevent32 *chg
) {
    if ((chg->fflags & CTB_NOTE_TRIGGER) != 0) {
        int target_w = -1;
        pthread_mutex_lock(&s_kq_mutex);
        for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
            if (s_kq_wakers[i].active && s_kq_wakers[i].waker_kq_fd == kq) {
                target_w = s_kq_wakers[i].pipe_w;
                break;
            }
        }
        if (target_w < 0) {
            for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
                if (s_kq_wakers[i].active
                    && s_kq_wakers[i].user_ident == chg->ident
                    && s_kq_wakers[i].udata == chg->udata) {
                    target_w = s_kq_wakers[i].pipe_w;
                    break;
                }
            }
        }
        pthread_mutex_unlock(&s_kq_mutex);
        if (target_w < 0) {
            return ENOENT;
        }
        uint8_t byte = 1;
        ssize_t nw = write(target_w, &byte, 1);
        if (nw < 0 && errno != EAGAIN && errno != EINTR) {
            return errno;
        }
        return 0;
    }

    if ((chg->flags & CTB_EV_DELETE) != 0) {
        ctb_cleanup_kq_waker_on_close(kq);
        return 0;
    }

    if ((chg->flags & CTB_EV_ADD) != 0) {
        int p[2];
        if (pipe(p) != 0) {
            return errno;
        }
        (void)ctb_raw_fcntl(p[0], F_SETFD, FD_CLOEXEC);
        (void)ctb_raw_fcntl(p[1], F_SETFD, FD_CLOEXEC);
        int fl0 = ctb_raw_fcntl(p[0], F_GETFL, 0);
        if (fl0 >= 0) {
            (void)ctb_raw_fcntl(p[0], F_SETFL, fl0 | O_NONBLOCK);
        }
        int fl1 = ctb_raw_fcntl(p[1], F_GETFL, 0);
        if (fl1 >= 0) {
            (void)ctb_raw_fcntl(p[1], F_SETFL, fl1 | O_NONBLOCK);
        }

        struct ctb_kevent32 reg;
        struct timespec zts = { 0, 0 };
        memset(&reg, 0, sizeof(reg));
        reg.ident = (uintptr_t)p[0];
        reg.filter = CTB_EVFILT_READ;
        reg.flags = CTB_EV_ADD | CTB_EV_CLEAR;
        reg.udata = chg->udata;
        if (ctb_raw_kevent(kq, &reg, 1, 0, 0, &zts) < 0) {
            int saved = errno;
            (void)ctb_raw_close(p[0]);
            (void)ctb_raw_close(p[1]);
            return saved;
        }

        int placed = 0;
        int old_r = -1;
        int old_w = -1;
        pthread_mutex_lock(&s_kq_mutex);
        for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
            if (s_kq_wakers[i].active && s_kq_wakers[i].waker_kq_fd == kq) {
                old_r = s_kq_wakers[i].pipe_r;
                old_w = s_kq_wakers[i].pipe_w;
                s_kq_wakers[i].user_ident = chg->ident;
                s_kq_wakers[i].udata = chg->udata;
                s_kq_wakers[i].pipe_r = p[0];
                s_kq_wakers[i].pipe_w = p[1];
                placed = 1;
                break;
            }
        }
        if (!placed) {
            for (int i = 0; i < CTB_MAX_KQ_WAKERS; i++) {
                if (!s_kq_wakers[i].active) {
                    s_kq_wakers[i].active = 1;
                    s_kq_wakers[i].waker_kq_fd = kq;
                    s_kq_wakers[i].user_ident = chg->ident;
                    s_kq_wakers[i].udata = chg->udata;
                    s_kq_wakers[i].pipe_r = p[0];
                    s_kq_wakers[i].pipe_w = p[1];
                    placed = 1;
                    break;
                }
            }
        }
        pthread_mutex_unlock(&s_kq_mutex);

        if (old_r >= 0) {
            (void)ctb_raw_close(old_r);
        }
        if (old_w >= 0) {
            (void)ctb_raw_close(old_w);
        }
        if (!placed) {
            (void)ctb_raw_close(p[0]);
            (void)ctb_raw_close(p[1]);
            return ENOMEM;
        }
        return 0;
    }

    return 0;
}

int ctb_kevent_shim(
    int kq,
    const struct ctb_kevent32 *changelist,
    int nchanges,
    struct ctb_kevent32 *eventlist,
    int nevents,
    const struct timespec *timeout
) CTB_ASM_SYM("kevent");
int ctb_kevent_shim(
    int kq,
    const struct ctb_kevent32 *changelist,
    int nchanges,
    struct ctb_kevent32 *eventlist,
    int nevents,
    const struct timespec *timeout
) {
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    kq = ctb_resolve_kq_alias(kq);
#endif
    if (ctb_has_native_evfilt_user()) {
        return ctb_raw_kevent(kq, changelist, nchanges, eventlist, nevents, timeout);
    }

    int receipts_written = 0;
    int all_changes_requested_receipt = (nchanges > 0);

    for (int i = 0; i < nchanges; i++) {
        struct ctb_kevent32 chg = changelist[i];
        int want_receipt = (chg.flags & CTB_EV_RECEIPT) != 0;
        if (!want_receipt) {
            all_changes_requested_receipt = 0;
        }
        int err_code = 0;
        if (chg.filter == CTB_EVFILT_USER) {
            err_code = ctb_handle_evfilt_user_change(kq, &chg);
        } else {
            struct ctb_kevent32 stripped = chg;
            stripped.flags = (uint16_t)(chg.flags & ~CTB_EV_RECEIPT);
            /* Pass `nevents = 0` so XNU registers/modifies/deletes the knote
             * and returns any registration error via `errno` without calling
             * `kqueue_scan` and consuming ready `EV_CLEAR` edge events. */
            if (ctb_raw_kevent(kq, &stripped, 1, 0, 0, 0) < 0) {
                err_code = errno;
            }
        }

        if (want_receipt || err_code != 0) {
            if (eventlist != 0 && receipts_written < nevents) {
                struct ctb_kevent32 rec = chg;
                rec.flags = (uint16_t)(chg.flags | CTB_EV_ERROR);
                rec.data = (intptr_t)err_code;
                eventlist[receipts_written++] = rec;
            } else if (err_code != 0 && !want_receipt) {
                errno = err_code;
                return -1;
            }
        }
    }

    if (nchanges > 0 && (all_changes_requested_receipt || nevents <= receipts_written)) {
        return receipts_written;
    }

    int rem_events = nevents - receipts_written;
    struct ctb_kevent32 *out_ptr =
        (eventlist != 0) ? (eventlist + receipts_written) : 0;
    int got = ctb_raw_kevent(kq, 0, 0, out_ptr, rem_events, timeout);
    if (got < 0) {
        return (receipts_written > 0) ? receipts_written : -1;
    }

    /* Translate any woken self-pipe EVFILT_READ back to EVFILT_USER! */
    if (got > 0 && out_ptr != 0) {
        for (int j = 0; j < got; j++) {
            if (out_ptr[j].filter == CTB_EVFILT_READ) {
                int match_fd = -1;
                uintptr_t u_ident = 0;
                pthread_mutex_lock(&s_kq_mutex);
                for (int k = 0; k < CTB_MAX_KQ_WAKERS; k++) {
                    if (s_kq_wakers[k].active
                        && (uintptr_t)s_kq_wakers[k].pipe_r == out_ptr[j].ident) {
                        match_fd = s_kq_wakers[k].pipe_r;
                        u_ident = s_kq_wakers[k].user_ident;
                        break;
                    }
                }
                pthread_mutex_unlock(&s_kq_mutex);
                if (match_fd >= 0) {
                    uint8_t drain[64];
                    while (read(match_fd, drain, sizeof(drain)) > 0) {}
                    out_ptr[j].ident = u_ident;
                    out_ptr[j].filter = CTB_EVFILT_USER;
                    out_ptr[j].fflags = 0;
                    out_ptr[j].data = 0;
                }
            }
        }
    }

    return receipts_written + got;
}

/* ========================================================================== *
 * Darwin 7 (Mac OS X 10.3 Panther) PowerPC Compatibility Polyfills           *
 * ========================================================================== */

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)

static void *ctb_sc_handle(void) {
    static void *volatile s_handle = 0;
    void *h = ctb_dlopen_cached(
        &s_handle,
        "/System/Library/Frameworks/SystemConfiguration.framework/SystemConfiguration"
    );
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}

FILE *__stdinp = 0;
FILE *__stdoutp = 0;
FILE *__stderrp = 0;
int daylight = 0;
const void *kSCDynamicStoreUseSessionKeys = 0;
const void *kSCPropNetProxiesExcludeSimpleHostnames = 0;

__attribute__((constructor))
static void ctb_darwin7_init_globals(void) {
    void *h = ctb_libsystem_handle();
    void *lookup_h = (h != 0) ? h : (void *)(intptr_t)-2;
    if (dlsym(lookup_h, "chmod$UNIX2003") == 0) {
        /*
         * Pre-10.5 Darwin / Rhapsody `System.framework` exports user-space
         * stubs for unimplemented POSIX syscalls whose kernel entry (`nosys`)
         * posts `SIGSYS` (`12`) before returning `ENOSYS`. Ignoring `SIGSYS`
         * lets those syscalls return `-1` (`errno = ENOSYS`) cleanly to our
         * progressive fallbacks instead of terminating the process.
         */
        void *raw_sig = dlsym(lookup_h, "signal");
        if (raw_sig != 0) {
            (void)CTB_DARWIN_CALL2(void *, raw_sig, 12, (void *)(uintptr_t)1);
        }
    }
    {
        FILE **p_in = (FILE **)dlsym(lookup_h, "__stdinp");
        FILE **p_out = (FILE **)dlsym(lookup_h, "__stdoutp");
        FILE **p_err = (FILE **)dlsym(lookup_h, "__stderrp");
        if (p_in != 0) {
            __stdinp = *p_in;
        }
        if (p_out != 0) {
            __stdoutp = *p_out;
        }
        if (p_err != 0) {
            __stderrp = *p_err;
        }
        int *p_daylight = (int *)dlsym(lookup_h, "daylight");
        if (p_daylight != 0) {
            daylight = *p_daylight;
        }
    }
    if (__stdinp == 0 || __stdoutp == 0 || __stderrp == 0) {
        typedef FILE *(*fdopen_t)(int, const char *);
        typedef int (*setvbuf_t)(FILE *, char *, int, size_t);
        fdopen_t p_fdopen = (fdopen_t)dlsym(lookup_h, "fdopen");
        setvbuf_t p_setvbuf = (setvbuf_t)dlsym(lookup_h, "setvbuf");
        if (p_fdopen != 0) {
            if (__stdinp == 0) {
                __stdinp = CTB_DARWIN_CALL2(FILE *, p_fdopen, 0, "r");
            }
            if (__stdoutp == 0) {
                __stdoutp = CTB_DARWIN_CALL2(FILE *, p_fdopen, 1, "w");
            }
            if (__stderrp == 0) {
                __stderrp = CTB_DARWIN_CALL2(FILE *, p_fdopen, 2, "w");
                if (__stderrp != 0 && p_setvbuf != 0) {
                    (void)CTB_DARWIN_CALL4(int, p_setvbuf, __stderrp, 0, _IONBF, 0);
                }
            }
        }
    }

    void *sc = ctb_sc_handle();
    const void **p_sess = (const void **)((sc != 0) ? dlsym(sc, "kSCDynamicStoreUseSessionKeys") : 0);
    if (p_sess == 0) {
        p_sess = (const void **)dlsym((void *)(intptr_t)-2, "kSCDynamicStoreUseSessionKeys");
    }
    if (p_sess != 0) {
        kSCDynamicStoreUseSessionKeys = *p_sess;
    }
    const void **p_excl = (const void **)((sc != 0) ? dlsym(sc, "kSCPropNetProxiesExcludeSimpleHostnames") : 0);
    if (p_excl == 0) {
        p_excl = (const void **)dlsym((void *)(intptr_t)-2, "kSCPropNetProxiesExcludeSimpleHostnames");
    }
    if (p_excl != 0) {
        kSCPropNetProxiesExcludeSimpleHostnames = *p_excl;
    }
    if (kSCDynamicStoreUseSessionKeys == 0 || kSCPropNetProxiesExcludeSimpleHostnames == 0) {
        void *cf = ctb_cf_handle();
        typedef const void *(*cf_create_t)(
            const void *, const uint8_t *, long, uint32_t, uint8_t
        );
        typedef const void *(*cf_retain_t)(const void *);
        cf_create_t cf_create = (cf != 0) ? (cf_create_t)dlsym(cf, "CFStringCreateWithBytes") : 0;
        if (cf_create == 0) {
            cf_create = (cf_create_t)dlsym((void *)(intptr_t)-2, "CFStringCreateWithBytes");
        }
        cf_retain_t cf_retain = (cf != 0) ? (cf_retain_t)dlsym(cf, "CFRetain") : 0;
        if (cf_retain == 0) {
            cf_retain = (cf_retain_t)dlsym((void *)(intptr_t)-2, "CFRetain");
        }
        if (cf_create != 0) {
            if (kSCDynamicStoreUseSessionKeys == 0) {
                static const uint8_t s_sess[] = "UseSessionKeys";
                kSCDynamicStoreUseSessionKeys = CTB_DARWIN_CALL5(
                    const void *, cf_create, 0, s_sess, (long)(sizeof(s_sess) - 1), 0x08000100u, 0
                );
                /* Guard against callers (such as system-configuration 0.7.0)
                 * that wrap constant CFStringRef keys with the Create rule and
                 * call CFRelease on them. */
                if (kSCDynamicStoreUseSessionKeys != 0 && cf_retain != 0) {
                    for (int r = 0; r < 10000; r++) {
                        (void)CTB_DARWIN_CALL1(const void *, cf_retain, kSCDynamicStoreUseSessionKeys);
                    }
                }
            }
            if (kSCPropNetProxiesExcludeSimpleHostnames == 0) {
                static const uint8_t s_excl[] = "ExcludeSimpleHostnames";
                kSCPropNetProxiesExcludeSimpleHostnames = CTB_DARWIN_CALL5(
                    const void *, cf_create, 0, s_excl, (long)(sizeof(s_excl) - 1), 0x08000100u, 0
                );
                if (kSCPropNetProxiesExcludeSimpleHostnames != 0 && cf_retain != 0) {
                    for (int r = 0; r < 10000; r++) {
                        (void)CTB_DARWIN_CALL1(const void *, cf_retain, kSCPropNetProxiesExcludeSimpleHostnames);
                    }
                }
            }
        }
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
        else {
            /*
             * Rhapsody 5.3 (Mac OS X Server 1.0) predates CoreFoundation:
             * initialize these constant `CFStringRef` globals via our
             * progressive in-memory `CFStringCreateWithBytes` shim so callers
             * that wrap them before checking `SCDynamicStore` availability do
             * not encounter a `NULL` `CFStringRef`.
             */
            extern const void *CFStringCreateWithBytes(
                const void *, const uint8_t *, long, uint32_t, uint8_t
            );
            extern const void *CFRetain(const void *);
            if (kSCDynamicStoreUseSessionKeys == 0) {
                static const uint8_t s_sess[] = "UseSessionKeys";
                kSCDynamicStoreUseSessionKeys = CFStringCreateWithBytes(
                    0, s_sess, (long)(sizeof(s_sess) - 1), 0x08000100u, 0
                );
                if (kSCDynamicStoreUseSessionKeys != 0) {
                    for (int r = 0; r < 10000; r++) {
                        (void)CFRetain(kSCDynamicStoreUseSessionKeys);
                    }
                }
            }
            if (kSCPropNetProxiesExcludeSimpleHostnames == 0) {
                static const uint8_t s_excl[] = "ExcludeSimpleHostnames";
                kSCPropNetProxiesExcludeSimpleHostnames = CFStringCreateWithBytes(
                    0, s_excl, (long)(sizeof(s_excl) - 1), 0x08000100u, 0
                );
                if (kSCPropNetProxiesExcludeSimpleHostnames != 0) {
                    for (int r = 0; r < 10000; r++) {
                        (void)CFRetain(kSCPropNetProxiesExcludeSimpleHostnames);
                    }
                }
            }
        }
#endif
    }
}

void __assert_rtn(const char *func, const char *file, int line, const char *expr) {
    typedef int (*fn_t)(const char *, const char *, int, const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "__assert_rtn");
    if (native != 0) {
        (void)CTB_DARWIN_CALL4(int, native, func, file, line, expr);
    }
    char buf[512];
    int n = snprintf(
        buf,
        sizeof(buf),
        "Assertion failed: (%s), function %s, file %s, line %d.\n",
        expr ? expr : "",
        func ? func : "",
        file ? file : "",
        line
    );
    if (n > 0) {
        size_t len = (size_t)n < sizeof(buf) ? (size_t)n : sizeof(buf) - 1;
        (void)write(2, buf, len);
    }
    abort();
}

int lchown(const char *path, uid_t owner, gid_t group) {
    typedef int (*fn_t)(const char *, uid_t, gid_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "lchown");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, path, owner, group);
    }
    struct ctb_stat_inode64 st;
    if (ctb_lstat_inode64(path, &st) != 0) {
        return -1;
    }
    if (S_ISLNK(st.st_mode)) {
        errno = ENOTSUP;
        return -1;
    }
    return chown(path, owner, group);
}

struct ctb_darwin_statvfs {
    unsigned long f_bsize;
    unsigned long f_frsize;
    uint32_t f_blocks;
    uint32_t f_bfree;
    uint32_t f_bavail;
    uint32_t f_files;
    uint32_t f_ffree;
    uint32_t f_favail;
    unsigned long f_fsid;
    unsigned long f_flag;
    unsigned long f_namemax;
};

static void ctb_statfs_to_statvfs(
    const struct ctb_darwin8_statfs *src,
    struct ctb_darwin_statvfs *dst
) {
    memset(dst, 0, sizeof(*dst));
    dst->f_bsize = (unsigned long)src->f_iosize;
    dst->f_frsize = (unsigned long)src->f_bsize;
    dst->f_blocks = (uint32_t)src->f_blocks;
    dst->f_bfree = (uint32_t)src->f_bfree;
    dst->f_bavail = (uint32_t)src->f_bavail;
    dst->f_files = (uint32_t)src->f_files;
    dst->f_ffree = (uint32_t)src->f_ffree;
    dst->f_favail = (uint32_t)src->f_ffree;
    dst->f_fsid = (unsigned long)src->f_fsid[0];
    dst->f_flag = (unsigned long)((src->f_flags & 0x1) ? 0x1 : 0);
    dst->f_namemax = 255;
}

int statvfs(const char *path, struct ctb_darwin_statvfs *buf) {
    typedef int (*fn_t)(const char *, struct ctb_darwin_statvfs *);
    typedef int (*statfs_t)(const char *, struct ctb_darwin8_statfs *);
    static void *volatile s_fn = 0;
    static void *volatile s_statfs = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "statvfs");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, path, buf);
    }
    statfs_t sf = (statfs_t)ctb_lookup_libsystem(&s_statfs, "statfs");
    if (sf == 0 || buf == 0) {
        errno = ENOSYS;
        return -1;
    }
    struct ctb_darwin8_statfs raw;
    if (CTB_DARWIN_CALL2(int, sf, path, &raw) != 0) {
        return -1;
    }
    ctb_statfs_to_statvfs(&raw, buf);
    return 0;
}

int fstatvfs(int fd, struct ctb_darwin_statvfs *buf) {
    typedef int (*fn_t)(int, struct ctb_darwin_statvfs *);
    typedef int (*fstatfs_t)(int, struct ctb_darwin8_statfs *);
    static void *volatile s_fn = 0;
    static void *volatile s_fstatfs = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fstatvfs");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, fd, buf);
    }
    fstatfs_t sf = (fstatfs_t)ctb_lookup_libsystem(&s_fstatfs, "fstatfs");
    if (sf == 0 || buf == 0) {
        errno = ENOSYS;
        return -1;
    }
    struct ctb_darwin8_statfs raw;
    if (CTB_DARWIN_CALL2(int, sf, fd, &raw) != 0) {
        return -1;
    }
    ctb_statfs_to_statvfs(&raw, buf);
    return 0;
}

#define CTB_ENOATTR           93
#define CTB_XATTR_NOFOLLOW    0x0001
#define CTB_XATTR_CREATE      0x0002
#define CTB_XATTR_REPLACE     0x0004
#define CTB_ATTR_CMN_FNDRINFO 0x00004000u

static int ctb_raw_open3(const char *path, int oflag, int mode) {
    typedef int (*fn_t)(const char *, int, int);
    static void *volatile s_base = 0;
    fn_t raw_open = (fn_t)ctb_lookup_libsystem(&s_base, "open");
    if (raw_open == 0) {
        errno = ENOSYS;
        return -1;
    }
    return CTB_DARWIN_CALL3(int, raw_open, path, oflag, mode);
}

static int ctb_xattr_resolve_target(
    const char *path,
    int fd,
    int options,
    char out_path[PATH_MAX],
    struct ctb_stat_inode64 *out_st
) {
    if (fd >= 0) {
        return ctb_resolve_verified_fd_path(fd, out_path, out_st);
    }
    if (path == 0 || path[0] == '\0') {
        errno = (path == 0) ? EFAULT : ENOENT;
        return -1;
    }
    size_t plen = strlen(path);
    if (plen >= PATH_MAX) {
        errno = ENAMETOOLONG;
        return -1;
    }
    int nofollow = (options & CTB_XATTR_NOFOLLOW) != 0;
    if (nofollow) {
        if (ctb_lstat_inode64(path, out_st) != 0) {
            return -1;
        }
        memcpy(out_path, path, plen + 1);
        return 0;
    }
    if (ctb_stat_inode64(path, out_st) != 0) {
        return -1;
    }
    struct ctb_stat_inode64 lst;
    if (ctb_lstat_inode64(path, &lst) == 0 && S_ISLNK(lst.st_mode)) {
        if (ctb_realpath_extsn(path, out_path) == 0) {
            memcpy(out_path, path, plen + 1);
        }
    } else {
        memcpy(out_path, path, plen + 1);
    }
    return 0;
}

static int ctb_hfs_get_finder_info(
    const char *target_path,
    int32_t dev,
    int nofollow,
    uint8_t out_fndr[32]
) {
    if (!ctb_pre_darwin8_dev_is_hfs(dev)) {
        return -1;
    }
    struct ctb_attrlist al;
    struct {
        uint32_t length;
        uint8_t  fndr[32];
    } abuf;
    memset(&al, 0, sizeof(al));
    memset(&abuf, 0, sizeof(abuf));
    al.bitmapcount = CTB_ATTR_BIT_MAP_COUNT;
    al.commonattr = CTB_ATTR_CMN_FNDRINFO;
    unsigned long opts = nofollow ? CTB_FSOPT_NOFOLLOW : 0;
    if (getattrlist(target_path, &al, &abuf, sizeof(abuf), opts) != 0) {
        return -1;
    }
    memcpy(out_fndr, abuf.fndr, 32);
    return 0;
}

static int ctb_fndr_is_nonzero(const uint8_t fndr[32]) {
    for (int i = 0; i < 32; i++) {
        if (fndr[i] != 0) {
            return 1;
        }
    }
    return 0;
}

static int ctb_open_hfs_rsrc_fork(
    const char *target_path,
    const struct ctb_stat_inode64 *st,
    int oflag
) {
    if (!S_ISREG(st->st_mode)) {
        errno = EPERM;
        return -1;
    }
    size_t len = strlen(target_path);
    char fork_path[PATH_MAX];
    if (len + sizeof("/..namedfork/rsrc") <= sizeof(fork_path)) {
        memcpy(fork_path, target_path, len);
        memcpy(fork_path + len, "/..namedfork/rsrc", sizeof("/..namedfork/rsrc"));
        int rfd = ctb_raw_open3(fork_path, oflag, 0666);
        if (rfd >= 0) {
            return rfd;
        }
    }
    if (len + sizeof("/rsrc") <= sizeof(fork_path)) {
        memcpy(fork_path, target_path, len);
        memcpy(fork_path + len, "/rsrc", sizeof("/rsrc"));
        int rfd = ctb_raw_open3(fork_path, oflag, 0666);
        if (rfd >= 0) {
            return rfd;
        }
    }
    return -1;
}

static ssize_t ctb_legacy_getxattr_common(
    const char *path,
    int fd,
    const char *name,
    void *value,
    size_t size,
    uint32_t position,
    int options
) {
    if (name == 0 || name[0] == '\0') {
        errno = EINVAL;
        return -1;
    }
    char target[PATH_MAX];
    struct ctb_stat_inode64 st;
    if (ctb_xattr_resolve_target(path, fd, options, target, &st) != 0) {
        return -1;
    }
    int nofollow = (fd >= 0) ? 1 : ((options & CTB_XATTR_NOFOLLOW) != 0);
    uint8_t fndr[32];
    if (ctb_hfs_get_finder_info(target, st.st_dev, nofollow, fndr) != 0) {
        errno = ENOTSUP;
        return -1;
    }
    if (strcmp(name, "com.apple.FinderInfo") == 0) {
        if (position != 0) {
            errno = EINVAL;
            return -1;
        }
        if (!ctb_fndr_is_nonzero(fndr)) {
            errno = CTB_ENOATTR;
            return -1;
        }
        if (value == 0 && size == 0) {
            return 32;
        }
        if (size < 32) {
            errno = ERANGE;
            return -1;
        }
        if (value == 0) {
            errno = EFAULT;
            return -1;
        }
        memcpy(value, fndr, 32);
        return 32;
    }
    if (strcmp(name, "com.apple.ResourceFork") == 0) {
        if (!S_ISREG(st.st_mode)) {
            errno = CTB_ENOATTR;
            return -1;
        }
        int rfd = ctb_open_hfs_rsrc_fork(target, &st, O_RDONLY);
        if (rfd < 0) {
            errno = (errno == ENOENT) ? CTB_ENOATTR : ENOTSUP;
            return -1;
        }
        struct ctb_darwin8_stat rst;
        if (ctb_raw_fstat32(rfd, &rst) != 0) {
            int e = errno;
            (void)ctb_raw_close(rfd);
            errno = e;
            return -1;
        }
        if (rst.st_size <= 0) {
            (void)ctb_raw_close(rfd);
            errno = CTB_ENOATTR;
            return -1;
        }
        uint64_t fsz = (uint64_t)rst.st_size;
        uint64_t avail = (position >= fsz) ? 0u : (fsz - (uint64_t)position);
        if (value == 0 && size == 0) {
            (void)ctb_raw_close(rfd);
            return (ssize_t)avail;
        }
        if ((uint64_t)size < avail) {
            (void)ctb_raw_close(rfd);
            errno = ERANGE;
            return -1;
        }
        if (avail == 0) {
            (void)ctb_raw_close(rfd);
            return 0;
        }
        if (value == 0) {
            (void)ctb_raw_close(rfd);
            errno = EFAULT;
            return -1;
        }
        if (lseek(rfd, (off_t)position, SEEK_SET) < 0) {
            int e = errno;
            (void)ctb_raw_close(rfd);
            errno = e;
            return -1;
        }
        size_t got = 0;
        while (got < (size_t)avail) {
            ssize_t rn = read(rfd, (uint8_t *)value + got, (size_t)avail - got);
            if (rn < 0) {
                int e = errno;
                (void)ctb_raw_close(rfd);
                errno = e;
                return -1;
            }
            if (rn == 0) {
                break;
            }
            got += (size_t)rn;
        }
        (void)ctb_raw_close(rfd);
        return (ssize_t)got;
    }
    errno = CTB_ENOATTR;
    return -1;
}

static int ctb_legacy_setxattr_common(
    const char *path,
    int fd,
    const char *name,
    const void *value,
    size_t size,
    uint32_t position,
    int options
) {
    if (name == 0 || name[0] == '\0') {
        errno = EINVAL;
        return -1;
    }
    if ((options & CTB_XATTR_CREATE) != 0 && (options & CTB_XATTR_REPLACE) != 0) {
        errno = EINVAL;
        return -1;
    }
    char target[PATH_MAX];
    struct ctb_stat_inode64 st;
    if (ctb_xattr_resolve_target(path, fd, options, target, &st) != 0) {
        return -1;
    }
    int nofollow = (fd >= 0) ? 1 : ((options & CTB_XATTR_NOFOLLOW) != 0);
    uint8_t fndr[32];
    if (ctb_hfs_get_finder_info(target, st.st_dev, nofollow, fndr) != 0) {
        errno = ENOTSUP;
        return -1;
    }
    if (strcmp(name, "com.apple.FinderInfo") == 0) {
        if (position != 0 || size != 32) {
            errno = (position != 0) ? EINVAL : ERANGE;
            return -1;
        }
        if (value == 0) {
            errno = EFAULT;
            return -1;
        }
        int exists = ctb_fndr_is_nonzero(fndr);
        if ((options & CTB_XATTR_CREATE) != 0 && exists) {
            errno = EEXIST;
            return -1;
        }
        if ((options & CTB_XATTR_REPLACE) != 0 && !exists) {
            errno = CTB_ENOATTR;
            return -1;
        }
        struct ctb_attrlist al;
        memset(&al, 0, sizeof(al));
        al.bitmapcount = CTB_ATTR_BIT_MAP_COUNT;
        al.commonattr = CTB_ATTR_CMN_FNDRINFO;
        unsigned long opts = nofollow ? CTB_FSOPT_NOFOLLOW : 0;
        return setattrlist(target, &al, (void *)(uintptr_t)value, 32, opts);
    }
    if (strcmp(name, "com.apple.ResourceFork") == 0) {
        if (!S_ISREG(st.st_mode)) {
            errno = EPERM;
            return -1;
        }
        if (size > 0 && value == 0) {
            errno = EFAULT;
            return -1;
        }
        int rfd = ctb_open_hfs_rsrc_fork(target, &st, O_RDWR | O_CREAT);
        if (rfd < 0) {
            errno = ENOTSUP;
            return -1;
        }
        struct ctb_darwin8_stat rst;
        int exists = (ctb_raw_fstat32(rfd, &rst) == 0 && rst.st_size > 0);
        if ((options & CTB_XATTR_CREATE) != 0 && exists) {
            (void)ctb_raw_close(rfd);
            errno = EEXIST;
            return -1;
        }
        if ((options & CTB_XATTR_REPLACE) != 0 && !exists) {
            (void)ctb_raw_close(rfd);
            errno = CTB_ENOATTR;
            return -1;
        }
        if (position == 0 && ftruncate(rfd, 0) != 0) {
            int e = errno;
            (void)ctb_raw_close(rfd);
            errno = e;
            return -1;
        }
        if (lseek(rfd, (off_t)position, SEEK_SET) < 0) {
            int e = errno;
            (void)ctb_raw_close(rfd);
            errno = e;
            return -1;
        }
        size_t written = 0;
        while (written < size) {
            ssize_t wn = write(rfd, (const uint8_t *)value + written, size - written);
            if (wn <= 0) {
                int e = (wn < 0) ? errno : EIO;
                (void)ctb_raw_close(rfd);
                errno = e;
                return -1;
            }
            written += (size_t)wn;
        }
        (void)ctb_raw_close(rfd);
        /* Match Darwin 8+ VNOP_SETXATTR: writing resource fork updates ctime,
         * while preserving the file's data-fork atime and mtime. */
        struct timeval saved_tv[2];
        saved_tv[0].tv_sec = st.st_atime_sec;
        saved_tv[0].tv_usec = st.st_atime_nsec / 1000;
        saved_tv[1].tv_sec = st.st_mtime_sec;
        saved_tv[1].tv_usec = st.st_mtime_nsec / 1000;
        if (fd >= 0) {
            (void)futimes(fd, saved_tv);
        } else {
            (void)utimes(target, saved_tv);
        }
        return 0;
    }
    errno = ENOTSUP;
    return -1;
}

static ssize_t ctb_legacy_listxattr_common(
    const char *path,
    int fd,
    char *namebuf,
    size_t size,
    int options
) {
    char target[PATH_MAX];
    struct ctb_stat_inode64 st;
    if (ctb_xattr_resolve_target(path, fd, options, target, &st) != 0) {
        return -1;
    }
    int nofollow = (fd >= 0) ? 1 : ((options & CTB_XATTR_NOFOLLOW) != 0);
    uint8_t fndr[32];
    if (ctb_hfs_get_finder_info(target, st.st_dev, nofollow, fndr) != 0) {
        errno = ENOTSUP;
        return -1;
    }
    char local_buf[64];
    size_t total = 0;
    if (ctb_fndr_is_nonzero(fndr)) {
        const char k_fi[] = "com.apple.FinderInfo";
        memcpy(local_buf + total, k_fi, sizeof(k_fi));
        total += sizeof(k_fi);
    }
    if (S_ISREG(st.st_mode)) {
        int rfd = ctb_open_hfs_rsrc_fork(target, &st, O_RDONLY);
        if (rfd >= 0) {
            struct ctb_darwin8_stat rst;
            if (ctb_raw_fstat32(rfd, &rst) == 0 && rst.st_size > 0) {
                const char k_rf[] = "com.apple.ResourceFork";
                memcpy(local_buf + total, k_rf, sizeof(k_rf));
                total += sizeof(k_rf);
            }
            (void)ctb_raw_close(rfd);
        }
    }
    if (namebuf == 0 && size == 0) {
        return (ssize_t)total;
    }
    if (size < total) {
        errno = ERANGE;
        return -1;
    }
    if (total > 0) {
        if (namebuf == 0) {
            errno = EFAULT;
            return -1;
        }
        memcpy(namebuf, local_buf, total);
    }
    return (ssize_t)total;
}

static int ctb_legacy_removexattr_common(
    const char *path,
    int fd,
    const char *name,
    int options
) {
    if (name == 0 || name[0] == '\0') {
        errno = EINVAL;
        return -1;
    }
    char target[PATH_MAX];
    struct ctb_stat_inode64 st;
    if (ctb_xattr_resolve_target(path, fd, options, target, &st) != 0) {
        return -1;
    }
    int nofollow = (fd >= 0) ? 1 : ((options & CTB_XATTR_NOFOLLOW) != 0);
    uint8_t fndr[32];
    if (ctb_hfs_get_finder_info(target, st.st_dev, nofollow, fndr) != 0) {
        errno = ENOTSUP;
        return -1;
    }
    if (strcmp(name, "com.apple.FinderInfo") == 0) {
        if (!ctb_fndr_is_nonzero(fndr)) {
            errno = CTB_ENOATTR;
            return -1;
        }
        uint8_t zeros[32];
        memset(zeros, 0, sizeof(zeros));
        struct ctb_attrlist al;
        memset(&al, 0, sizeof(al));
        al.bitmapcount = CTB_ATTR_BIT_MAP_COUNT;
        al.commonattr = CTB_ATTR_CMN_FNDRINFO;
        unsigned long opts = nofollow ? CTB_FSOPT_NOFOLLOW : 0;
        return setattrlist(target, &al, zeros, sizeof(zeros), opts);
    }
    if (strcmp(name, "com.apple.ResourceFork") == 0) {
        if (!S_ISREG(st.st_mode)) {
            errno = CTB_ENOATTR;
            return -1;
        }
        int rfd = ctb_open_hfs_rsrc_fork(target, &st, O_RDWR);
        if (rfd < 0) {
            errno = CTB_ENOATTR;
            return -1;
        }
        struct ctb_darwin8_stat rst;
        if (ctb_raw_fstat32(rfd, &rst) != 0 || rst.st_size <= 0) {
            (void)ctb_raw_close(rfd);
            errno = CTB_ENOATTR;
            return -1;
        }
        int rc = ftruncate(rfd, 0);
        int e = errno;
        (void)ctb_raw_close(rfd);
        if (rc != 0) {
            errno = e;
            return -1;
        }
        struct timeval saved_tv[2];
        saved_tv[0].tv_sec = st.st_atime_sec;
        saved_tv[0].tv_usec = st.st_atime_nsec / 1000;
        saved_tv[1].tv_sec = st.st_mtime_sec;
        saved_tv[1].tv_usec = st.st_mtime_nsec / 1000;
        if (fd >= 0) {
            (void)futimes(fd, saved_tv);
        } else {
            (void)utimes(target, saved_tv);
        }
        return 0;
    }
    errno = CTB_ENOATTR;
    return -1;
}

ssize_t getxattr(
    const char *path,
    const char *name,
    void *value,
    size_t size,
    uint32_t position,
    int options
) {
    typedef ssize_t (*fn_t)(const char *, const char *, void *, size_t, uint32_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getxattr");
    if (native != 0) {
        return CTB_DARWIN_CALL6(ssize_t, native, path, name, value, size, position, options);
    }
    return ctb_legacy_getxattr_common(path, -1, name, value, size, position, options);
}

ssize_t fgetxattr(
    int fd,
    const char *name,
    void *value,
    size_t size,
    uint32_t position,
    int options
) {
    typedef ssize_t (*fn_t)(int, const char *, void *, size_t, uint32_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fgetxattr");
    if (native != 0) {
        return CTB_DARWIN_CALL6(ssize_t, native, fd, name, value, size, position, options);
    }
    return ctb_legacy_getxattr_common(0, fd, name, value, size, position, options);
}

int setxattr(
    const char *path,
    const char *name,
    const void *value,
    size_t size,
    uint32_t position,
    int options
) {
    typedef int (*fn_t)(const char *, const char *, const void *, size_t, uint32_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "setxattr");
    if (native != 0) {
        return CTB_DARWIN_CALL6(int, native, path, name, value, size, position, options);
    }
    return ctb_legacy_setxattr_common(path, -1, name, value, size, position, options);
}

int fsetxattr(
    int fd,
    const char *name,
    const void *value,
    size_t size,
    uint32_t position,
    int options
) {
    typedef int (*fn_t)(int, const char *, const void *, size_t, uint32_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fsetxattr");
    if (native != 0) {
        return CTB_DARWIN_CALL6(int, native, fd, name, value, size, position, options);
    }
    return ctb_legacy_setxattr_common(0, fd, name, value, size, position, options);
}

ssize_t listxattr(const char *path, char *namebuf, size_t size, int options) {
    typedef ssize_t (*fn_t)(const char *, char *, size_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "listxattr");
    if (native != 0) {
        return CTB_DARWIN_CALL4(ssize_t, native, path, namebuf, size, options);
    }
    return ctb_legacy_listxattr_common(path, -1, namebuf, size, options);
}

ssize_t flistxattr(int fd, char *namebuf, size_t size, int options) {
    typedef ssize_t (*fn_t)(int, char *, size_t, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "flistxattr");
    if (native != 0) {
        return CTB_DARWIN_CALL4(ssize_t, native, fd, namebuf, size, options);
    }
    return ctb_legacy_listxattr_common(0, fd, namebuf, size, options);
}

int removexattr(const char *path, const char *name, int options) {
    typedef int (*fn_t)(const char *, const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "removexattr");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, path, name, options);
    }
    return ctb_legacy_removexattr_common(path, -1, name, options);
}

int fremovexattr(int fd, const char *name, int options);
int fremovexattr(int fd, const char *name, int options) {
    typedef int (*fn_t)(int, const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fremovexattr");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, fd, name, options);
    }
    return ctb_legacy_removexattr_common(0, fd, name, options);
}

ssize_t acl_copy_ext(void *buf_p, void *acl, ssize_t size) {
    typedef ssize_t (*fn_t)(void *, void *, ssize_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_copy_ext");
    if (native != 0) {
        return CTB_DARWIN_CALL3(ssize_t, native, buf_p, acl, size);
    }
    errno = ENOTSUP;
    return -1;
}

void *acl_copy_int(const void *buf_p) {
    typedef void *(*fn_t)(const void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_copy_int");
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, buf_p);
    }
    errno = ENOTSUP;
    return 0;
}

int acl_free(void *obj_p) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_free");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, obj_p);
    }
    if (obj_p == 0) {
        return 0;
    }
    errno = ENOTSUP;
    return -1;
}

void *acl_from_text(const char *buf_p) {
    typedef void *(*fn_t)(const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_from_text");
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, buf_p);
    }
    errno = ENOTSUP;
    return 0;
}

void *acl_get_fd(int fd) {
    typedef void *(*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_get_fd");
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, fd);
    }
    errno = ENOTSUP;
    return 0;
}

void *acl_get_file(const char *path_p, int type) {
    typedef void *(*fn_t)(const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_get_file");
    if (native != 0) {
        return CTB_DARWIN_CALL2(void *, native, path_p, type);
    }
    errno = ENOTSUP;
    return 0;
}

int acl_set_fd(int fd, void *acl) {
    typedef int (*fn_t)(int, void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_set_fd");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, fd, acl);
    }
    errno = ENOTSUP;
    return -1;
}

int acl_set_file(const char *path_p, int type, void *acl) {
    typedef int (*fn_t)(const char *, int, void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_set_file");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, path_p, type, acl);
    }
    errno = ENOTSUP;
    return -1;
}

char *acl_to_text(void *acl, ssize_t *len_p) {
    typedef char *(*fn_t)(void *, ssize_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_to_text");
    if (native != 0) {
        return CTB_DARWIN_CALL2(char *, native, acl, len_p);
    }
    errno = ENOTSUP;
    return 0;
}

int acl_valid(void *acl) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_valid");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, acl);
    }
    errno = ENOTSUP;
    return -1;
}

const void *CFStringCreateWithBytesNoCopy(
    const void *alloc,
    const uint8_t *bytes,
    long num_bytes,
    uint32_t encoding,
    uint8_t is_external,
    const void *contents_deallocator
) {
    typedef const void *(*nocopy_t)(
        const void *, const uint8_t *, long, uint32_t, uint8_t, const void *
    );
    typedef const void *(*copy_t)(
        const void *, const uint8_t *, long, uint32_t, uint8_t
    );
    static void *volatile s_nocopy = 0;
    static void *volatile s_copy = 0;
    void *cf = ctb_cf_handle();
    void *fn = __atomic_load_n(&s_nocopy, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        fn = (cf != 0) ? dlsym(cf, "CFStringCreateWithBytesNoCopy") : 0;
        if (fn == 0) {
            fn = dlsym((void *)(intptr_t)-2, "CFStringCreateWithBytesNoCopy");
        }
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_nocopy, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL6(
            const void *,
            (nocopy_t)fn,
            alloc,
            bytes,
            num_bytes,
            encoding,
            is_external,
            contents_deallocator
        );
    }
    void *cp = __atomic_load_n(&s_copy, __ATOMIC_ACQUIRE);
    if (cp == 0) {
        cp = (cf != 0) ? dlsym(cf, "CFStringCreateWithBytes") : 0;
        if (cp == 0) {
            cp = dlsym((void *)(intptr_t)-2, "CFStringCreateWithBytes");
        }
        if (cp == 0) {
            cp = CTB_SENTINEL;
        }
        __atomic_store_n(&s_copy, cp, __ATOMIC_RELEASE);
    }
    if (cp != CTB_SENTINEL) {
        return CTB_DARWIN_CALL5(
            const void *,
            (copy_t)cp,
            alloc,
            bytes,
            num_bytes,
            encoding,
            is_external
        );
    }
    return 0;
}

void *SCDynamicStoreCreateWithOptions(
    const void *allocator,
    const void *name,
    const void *store_options,
    void *callout,
    void *context
) {
    typedef void *(*with_opts_t)(const void *, const void *, const void *, void *, void *);
    typedef void *(*basic_t)(const void *, const void *, void *, void *);
    static void *volatile s_opts = 0;
    static void *volatile s_basic = 0;
    void *sc = ctb_sc_handle();
    void *fn = __atomic_load_n(&s_opts, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        fn = (sc != 0) ? dlsym(sc, "SCDynamicStoreCreateWithOptions") : 0;
        if (fn == 0) {
            fn = dlsym((void *)(intptr_t)-2, "SCDynamicStoreCreateWithOptions");
        }
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_opts, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL5(
            void *, (with_opts_t)fn, allocator, name, store_options, callout, context
        );
    }
    void *bf = __atomic_load_n(&s_basic, __ATOMIC_ACQUIRE);
    if (bf == 0) {
        bf = (sc != 0) ? dlsym(sc, "SCDynamicStoreCreate") : 0;
        if (bf == 0) {
            bf = dlsym((void *)(intptr_t)-2, "SCDynamicStoreCreate");
        }
        if (bf == 0) {
            bf = CTB_SENTINEL;
        }
        __atomic_store_n(&s_basic, bf, __ATOMIC_RELEASE);
    }
    if (bf != CTB_SENTINEL) {
        return CTB_DARWIN_CALL4(
            void *, (basic_t)bf, allocator, name, callout, context
        );
    }
    return 0;
}

/* ========================================================================== *
 * Darwin 1.2 (Mac OS X 10.0 Public Beta) & Rhapsody 5.3 Progressive Shims    *
 * ========================================================================== */

extern int NSIsSymbolNameDefined(const char *symbolName);
extern void *NSLookupAndBindSymbol(const char *symbolName);
extern void *NSAddressOfSymbol(void *symbol);

static void *ctb_ns_lookup_raw(const char *macho_sym) {
    if (macho_sym == 0 || !NSIsSymbolNameDefined(macho_sym)) {
        return 0;
    }
    void *nsym = NSLookupAndBindSymbol(macho_sym);
    if (nsym == 0) {
        return 0;
    }
    return NSAddressOfSymbol(nsym);
}

static void *ctb_ns_lookup_c(const char *c_sym) {
    if (c_sym == 0) {
        return 0;
    }
    char buf[256];
    size_t len = strlen(c_sym);
    if (len + 2 > sizeof(buf)) {
        return 0;
    }
    buf[0] = '_';
    memcpy(buf + 1, c_sym, len + 1);
    return ctb_ns_lookup_raw(buf);
}

void *dlopen(const char *path, int mode) {
    typedef void *(*fn_t)(const char *, int);
    static void *volatile s_native = 0;
    void *fn = __atomic_load_n(&s_native, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        fn = ctb_ns_lookup_raw("_dlopen");
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL2(void *, (fn_t)fn, path, mode);
    }
    if (path == 0) {
        return (void *)(intptr_t)-2;
    }
    if (strcmp(path, "/usr/lib/libSystem.B.dylib") == 0
        || strcmp(path, "/System/Library/Frameworks/System.framework/Versions/B/System") == 0) {
        /* Distinct from RTLD_DEFAULT (-2) so ctb_lookup_libsystem never resolves
         * back to our own ctb_ppc_weak_shim_lookup polyfills via dlsym. */
        return (void *)(intptr_t)-4;
    }
    typedef const void *(*add_img_t)(const char *, uint32_t);
    static void *volatile s_add_img = 0;
    void *afn = __atomic_load_n(&s_add_img, __ATOMIC_ACQUIRE);
    if (afn == 0) {
        afn = ctb_ns_lookup_raw("_NSAddImage");
        if (afn == 0) {
            afn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_add_img, afn, __ATOMIC_RELEASE);
    }
    if (afn != CTB_SENTINEL) {
        return (void *)CTB_DARWIN_CALL2(const void *, (add_img_t)afn, path, 3u);
    }
    /* Mac OS X 10.0 Public Beta (Darwin 1.2) and Mac OS X Server 1.0
     * (Rhapsody 5.3) predate `NSAddImage` (10.1) and expose `NSAddLibrary`. */
    typedef int (*add_lib_t)(const char *);
    static void *volatile s_add_lib = 0;
    void *lfn = __atomic_load_n(&s_add_lib, __ATOMIC_ACQUIRE);
    if (lfn == 0) {
        lfn = ctb_ns_lookup_raw("_NSAddLibrary");
        if (lfn == 0) {
            lfn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_add_lib, lfn, __ATOMIC_RELEASE);
    }
    if (lfn != CTB_SENTINEL && access(path, R_OK) == 0) {
        if (CTB_DARWIN_CALL1(int, (add_lib_t)lfn, path) != 0) {
            return (void *)(intptr_t)-3;
        }
    }
    return 0;
}

static void *ctb_native_dlsym_global(const char *symbol) {
    typedef void *(*fn_t)(void *, const char *);
    static void *volatile s_native = 0;
    if (symbol == 0) {
        return 0;
    }
    void *fn = __atomic_load_n(&s_native, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        fn = ctb_ns_lookup_raw("_dlsym");
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        /*
         * Mac OS X 10.3 Panther's `dlcompat` (`libSystem.B.dylib` in Darwin 7)
         * predates `RTLD_DEFAULT` (`(void *)-2`, added in 10.4 Tiger) and
         * dereferences `(struct dlstatus *)-2` (`0xfffffffe` -> `SIGBUS`) if
         * `-2` is passed to `_dlsym`. Resolve global lookups via the POSIX
         * `dlopen(NULL, RTLD_LAZY | RTLD_GLOBAL)` handle plus dyld
         * `NSLookupAndBindSymbol`.
         */
        static void *volatile s_global_dl = 0;
        void *gh = __atomic_load_n(&s_global_dl, __ATOMIC_ACQUIRE);
        if (gh == 0) {
            gh = dlopen(0, 9);
            if (gh == 0 || (intptr_t)gh < 0) {
                gh = CTB_SENTINEL;
            }
            __atomic_store_n(&s_global_dl, gh, __ATOMIC_RELEASE);
        }
        if (gh != CTB_SENTINEL) {
            void *res = CTB_DARWIN_CALL2(void *, (fn_t)fn, gh, symbol);
            if (res != 0) {
                return res;
            }
        }
    }
    return ctb_ns_lookup_c(symbol);
}

static void *ctb_ppc_weak_shim_lookup(const char *symbol) {
    if (symbol == 0) {
        return 0;
    }
    if (strcmp(symbol, "openat") == 0) return (void *)&openat;
    if (strcmp(symbol, "unlinkat") == 0) return (void *)&unlinkat;
    if (strcmp(symbol, "mkdirat") == 0) return (void *)&mkdirat;
    if (strcmp(symbol, "symlinkat") == 0) return (void *)&symlinkat;
    if (strcmp(symbol, "link") == 0) return (void *)&link;
    if (strcmp(symbol, "linkat") == 0) return (void *)&linkat;
    if (strcmp(symbol, "fchownat") == 0) return (void *)&fchownat;
    if (strcmp(symbol, "fchmodat") == 0) return (void *)&fchmodat;
    if (strcmp(symbol, "readlinkat") == 0) return (void *)&readlinkat;
    if (strcmp(symbol, "renameat") == 0) return (void *)&renameat;
    if (strcmp(symbol, "futimens") == 0) return (void *)&futimens;
    if (strcmp(symbol, "utimensat") == 0) return (void *)&utimensat;
    if (strcmp(symbol, "futimes") == 0) return (void *)&futimes;
    if (strcmp(symbol, "lutimes") == 0) return (void *)&lutimes;
    if (strcmp(symbol, "setsockopt") == 0) return (void *)&setsockopt;
    if (strcmp(symbol, "setgroups") == 0) return (void *)&setgroups;
    if (strcmp(symbol, "fdopendir") == 0 || strcmp(symbol, "fdopendir$INODE64") == 0) {
        return (void *)&fdopendir;
    }
    if (strcmp(symbol, "fstatat$INODE64") == 0) return (void *)&ctb_fstatat_inode64;
    if (strcmp(symbol, "getxattr") == 0) return (void *)&getxattr;
    if (strcmp(symbol, "fgetxattr") == 0) return (void *)&fgetxattr;
    if (strcmp(symbol, "setxattr") == 0) return (void *)&setxattr;
    if (strcmp(symbol, "fsetxattr") == 0) return (void *)&fsetxattr;
    if (strcmp(symbol, "listxattr") == 0) return (void *)&listxattr;
    if (strcmp(symbol, "flistxattr") == 0) return (void *)&flistxattr;
    if (strcmp(symbol, "removexattr") == 0) return (void *)&removexattr;
    if (strcmp(symbol, "fremovexattr") == 0) return (void *)&fremovexattr;
    return 0;
}

void *dlsym(void *handle, const char *symbol) {
    typedef void *(*fn_t)(void *, const char *);
    static void *volatile s_native = 0;
    if (symbol == 0) {
        return 0;
    }
    if ((intptr_t)handle < 0 && handle != (void *)(intptr_t)-1) {
        void *res = ctb_native_dlsym_global(symbol);
        if (res != 0) {
            return res;
        }
        if (handle == (void *)(intptr_t)-2) {
            return ctb_ppc_weak_shim_lookup(symbol);
        }
        return 0;
    }
    void *fn = __atomic_load_n(&s_native, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        fn = ctb_ns_lookup_raw("_dlsym");
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL2(void *, (fn_t)fn, handle, symbol);
    }
    (void)handle;
    return ctb_ns_lookup_c(symbol);
}

int dladdr(const void *addr, Dl_info *info) {
    typedef int (*fn_t)(const void *, Dl_info *);
    static void *volatile s_native = 0;
    void *fn = __atomic_load_n(&s_native, __ATOMIC_RELAXED);
    if (fn == 0) {
        fn = ctb_ns_lookup_raw("_dladdr");
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL2(int, (fn_t)fn, addr, info);
    }
    if (info != 0) {
        memset(info, 0, sizeof(*info));
    }
    return 0;
}

int dlclose(void *handle) {
    typedef int (*fn_t)(void *);
    static void *volatile s_native = 0;
    if (handle == 0 || (intptr_t)handle < 0) {
        return 0;
    }
    void *fn = __atomic_load_n(&s_native, __ATOMIC_RELAXED);
    if (fn == 0) {
        fn = ctb_ns_lookup_raw("_dlclose");
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL1(int, (fn_t)fn, handle);
    }
    return 0;
}

char *dlerror(void) {
    typedef char *(*fn_t)(void);
    static void *volatile s_native = 0;
    void *fn = __atomic_load_n(&s_native, __ATOMIC_RELAXED);
    if (fn == 0) {
        fn = ctb_ns_lookup_raw("_dlerror");
        if (fn == 0) {
            fn = CTB_SENTINEL;
        }
        __atomic_store_n(&s_native, fn, __ATOMIC_RELEASE);
    }
    if (fn != CTB_SENTINEL) {
        return CTB_DARWIN_CALL0(char *, (fn_t)fn);
    }
    return 0;
}

extern char **NXArgv;
extern const char *__progname;

char **_NSGetProgname(void) {
    typedef char **(*fn_t)(void);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "_NSGetProgname");
    if (native != 0) {
        return CTB_DARWIN_CALL0(char **, native);
    }
    return (char **)&__progname;
}

int _NSGetExecutablePath(char *buf, uint32_t *bufsize) {
    typedef int (*fn_t)(char *, uint32_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "_NSGetExecutablePath");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, buf, bufsize);
    }
    if (bufsize == 0) {
        return -1;
    }
    const char *src = (NXArgv != 0 && NXArgv[0] != 0) ? NXArgv[0] : "";
    uint32_t need = (uint32_t)(strlen(src) + 1);
    if (buf == 0 || *bufsize < need) {
        *bufsize = need;
        return -1;
    }
    memcpy(buf, src, need);
    return 0;
}

double fmax(double x, double y) {
    if (x != x) {
        return y;
    }
    if (y != y) {
        return x;
    }
    if (x == 0.0 && y == 0.0) {
        return (1.0 / x > 0.0) ? x : y;
    }
    return (x > y) ? x : y;
}

double fmin(double x, double y) {
    if (x != x) {
        return y;
    }
    if (y != y) {
        return x;
    }
    if (x == 0.0 && y == 0.0) {
        return (1.0 / x < 0.0) ? x : y;
    }
    return (x < y) ? x : y;
}

uint64_t mach_absolute_time(void) {
    typedef uint64_t (*fn_t)(void);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mach_absolute_time");
    if (native != 0) {
        return native();
    }
    struct timeval tv;
    if (gettimeofday(&tv, 0) != 0) {
        return 0;
    }
    return ((uint64_t)(uint32_t)tv.tv_sec * 1000000000ULL)
         + ((uint64_t)(uint32_t)tv.tv_usec * 1000ULL);
}

int mach_timebase_info(struct ctb_mach_timebase_info *info) {
    typedef int (*fn_t)(struct ctb_mach_timebase_info *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mach_timebase_info");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, info);
    }
    if (info != 0) {
        info->numer = 1;
        info->denom = 1;
    }
    return 0;
}

struct ctb_pollfd {
    int fd;
    short events;
    short revents;
};

#define CTB_POLLIN  0x0001
#define CTB_POLLPRI 0x0002
#define CTB_POLLOUT 0x0004
#define CTB_POLLERR 0x0008
#define CTB_POLLNVAL 0x0020

extern int select(int nfds, fd_set *rfds, fd_set *wfds, fd_set *efds, struct timeval *tv);

int poll(struct ctb_pollfd *fds, unsigned int nfds, int timeout) {
    typedef int (*fn_t)(struct ctb_pollfd *, unsigned int, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "poll");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, fds, nfds, timeout);
    }
    fd_set rfds;
    fd_set wfds;
    fd_set efds;
    FD_ZERO(&rfds);
    FD_ZERO(&wfds);
    FD_ZERO(&efds);
    int maxfd = -1;
    for (unsigned int i = 0; i < nfds; i++) {
        fds[i].revents = 0;
        int fd = fds[i].fd;
        if (fd < 0) {
            continue;
        }
        if (fd >= FD_SETSIZE) {
            fds[i].revents = CTB_POLLNVAL;
            continue;
        }
        if (fds[i].events & CTB_POLLIN) {
            FD_SET(fd, &rfds);
        }
        if (fds[i].events & CTB_POLLOUT) {
            FD_SET(fd, &wfds);
        }
        if (fds[i].events & CTB_POLLPRI) {
            FD_SET(fd, &efds);
        }
        if (fd > maxfd) {
            maxfd = fd;
        }
    }
    struct timeval tv;
    struct timeval *tvp = 0;
    if (timeout >= 0) {
        tv.tv_sec = timeout / 1000;
        tv.tv_usec = (timeout % 1000) * 1000;
        tvp = &tv;
    }
    int rc = select(maxfd + 1, &rfds, &wfds, &efds, tvp);
    if (rc <= 0) {
        return rc;
    }
    int ready = 0;
    for (unsigned int i = 0; i < nfds; i++) {
        int fd = fds[i].fd;
        if (fd < 0 || fd >= FD_SETSIZE) {
            continue;
        }
        short rev = 0;
        if (FD_ISSET(fd, &rfds)) {
            rev |= CTB_POLLIN;
        }
        if (FD_ISSET(fd, &wfds)) {
            rev |= CTB_POLLOUT;
        }
        if (FD_ISSET(fd, &efds)) {
            rev |= CTB_POLLPRI;
        }
        fds[i].revents = rev;
        if (rev != 0) {
            ready++;
        }
    }
    return ready;
}

int pthread_mutexattr_settype(pthread_mutexattr_t *attr, int type) {
    typedef int (*fn_t)(pthread_mutexattr_t *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_mutexattr_settype");
    if (native != 0) {
        return CTB_DARWIN_CALL2(int, native, attr, type);
    }
    if (attr != 0) {
        ((uint32_t *)attr)[1] = (uint32_t)type;
    }
    return 0;
}

#define CTB_RWLOCK_BUCKETS 16
static pthread_mutex_t s_rwlock_fallback[CTB_RWLOCK_BUCKETS] = {
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_MUTEX_INITIALIZER,
};

static pthread_mutex_t *ctb_rwlock_bucket(const void *rwlock) {
    uintptr_t h = ((uintptr_t)rwlock >> 4) ^ ((uintptr_t)rwlock >> 12);
    return &s_rwlock_fallback[h & (CTB_RWLOCK_BUCKETS - 1)];
}

int pthread_rwlock_rdlock(pthread_rwlock_t *rwlock) {
    typedef int (*fn_t)(pthread_rwlock_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_rwlock_rdlock");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, rwlock);
    }
    return pthread_mutex_lock(ctb_rwlock_bucket(rwlock));
}

int pthread_rwlock_wrlock(pthread_rwlock_t *rwlock) {
    typedef int (*fn_t)(pthread_rwlock_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_rwlock_wrlock");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, rwlock);
    }
    return pthread_mutex_lock(ctb_rwlock_bucket(rwlock));
}

int pthread_rwlock_unlock(pthread_rwlock_t *rwlock) {
    typedef int (*fn_t)(pthread_rwlock_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_rwlock_unlock");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, rwlock);
    }
    return pthread_mutex_unlock(ctb_rwlock_bucket(rwlock));
}

struct ctb_darwin_passwd {
    char   *pw_name;
    char   *pw_passwd;
    uid_t   pw_uid;
    gid_t   pw_gid;
    int32_t pw_change;
    char   *pw_class;
    char   *pw_gecos;
    char   *pw_dir;
    char   *pw_shell;
    int32_t pw_expire;
};

static pthread_mutex_t s_getpw_mutex = PTHREAD_MUTEX_INITIALIZER;

static int ctb_pack_pw_str(
    const char *src,
    char **out_ptr,
    char *buf,
    size_t buflen,
    size_t *cursor
) {
    const char *s = (src != 0) ? src : "";
    size_t n = strlen(s) + 1;
    if (*cursor + n > buflen) {
        return ERANGE;
    }
    char *dst = buf + *cursor;
    memcpy(dst, s, n);
    *out_ptr = dst;
    *cursor += n;
    return 0;
}

int getpwuid_r(uid_t uid, void *pwd, char *buf, size_t buflen, void **result) {
    typedef int (*fn_t)(uid_t, void *, char *, size_t, void **);
    typedef struct ctb_darwin_passwd *(*getpwuid_t)(uid_t);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getpwuid_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, uid, pwd, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (pwd == 0 || buf == 0) {
        return EINVAL;
    }

    struct ctb_darwin_passwd *dst = (struct ctb_darwin_passwd *)pwd;
    pthread_mutex_lock(&s_getpw_mutex);
    getpwuid_t legacy = (getpwuid_t)ctb_lookup_libsystem(&s_legacy, "getpwuid");
    struct ctb_darwin_passwd *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_passwd *, legacy, uid)
        : 0;
    if (src != 0 && src->pw_dir != 0 && src->pw_dir[0] != '\0') {
        memset(dst, 0, sizeof(*dst));
        dst->pw_uid = src->pw_uid;
        dst->pw_gid = src->pw_gid;
        dst->pw_change = src->pw_change;
        dst->pw_expire = src->pw_expire;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->pw_name, &dst->pw_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_passwd, &dst->pw_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_class, &dst->pw_class, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_gecos, &dst->pw_gecos, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_dir, &dst->pw_dir, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_shell, &dst->pw_shell, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    /* Single-user fallback when NetInfo / lookupd is inactive: scan `/etc/passwd`. */
    int pfd = ctb_open_common("/etc/passwd", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (pfd < 0) {
        return 0;
    }
    char pwfile[4096];
    ssize_t pn = read(pfd, pwfile, sizeof(pwfile) - 1);
    (void)ctb_raw_close(pfd);
    if (pn <= 0) {
        return 0;
    }
    pwfile[pn] = '\0';

    char *line = pwfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[7];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 7) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc == 7 && fields[2][0] >= '0' && fields[2][0] <= '9') {
                unsigned long f_uid = strtoul(fields[2], 0, 10);
                if ((uid_t)f_uid == uid) {
                    memset(dst, 0, sizeof(*dst));
                    dst->pw_uid = uid;
                    dst->pw_gid = (gid_t)strtoul(fields[3], 0, 10);
                    size_t cur = 0;
                    int err = ctb_pack_pw_str(fields[0], &dst->pw_name, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->pw_passwd, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str("", &dst->pw_class, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str(fields[4], &dst->pw_gecos, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str(fields[5], &dst->pw_dir, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str(fields[6], &dst->pw_shell, buf, buflen, &cur);
                    if (err != 0) {
                        return err;
                    }
                    if (result != 0) {
                        *result = dst;
                    }
                    return 0;
                }
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

static pthread_mutex_t s_strerror_mutex = PTHREAD_MUTEX_INITIALIZER;

int strerror_r(int errnum, char *buf, size_t buflen) {
    typedef int (*fn_t)(int, char *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "strerror_r");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, errnum, buf, buflen);
    }
    if (buf == 0 || buflen == 0) {
        return ERANGE;
    }
    typedef char *(*strerr_t)(int);
    static void *volatile s_se = 0;
    strerr_t se = (strerr_t)ctb_lookup_libsystem(&s_se, "strerror");
    pthread_mutex_lock(&s_strerror_mutex);
    const char *msg = (se != 0) ? CTB_DARWIN_CALL1(char *, se, errnum) : "Unknown error";
    if (msg == 0) {
        msg = "Unknown error";
    }
    size_t len = strlen(msg);
    int rc = 0;
    if (len >= buflen) {
        memcpy(buf, msg, buflen - 1);
        buf[buflen - 1] = '\0';
        rc = ERANGE;
    } else {
        memcpy(buf, msg, len + 1);
    }
    pthread_mutex_unlock(&s_strerror_mutex);
    return rc;
}

long sysconf(int name) {
    typedef long (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sysconf");
    if (native != 0) {
        long rc = CTB_DARWIN_CALL1(long, native, name);
        if (rc != -1L) {
            return rc;
        }
    }
    /* Darwin 1.2 (Mac OS X 10.0 Public Beta) and Rhapsody 5.3 lack several
     * POSIX.1-2001 sysconf keys (`_SC_PAGESIZE` = 29, `_SC_NPROCESSORS_*` =
     * 57/58, `_SC_GETGR_R_SIZE_MAX` = 70, `_SC_GETPW_R_SIZE_MAX` = 71). */
    if (name == 29) {
        typedef int (*gp_t)(void);
        static void *volatile s_gp = 0;
        gp_t gp = (gp_t)ctb_lookup_libsystem(&s_gp, "getpagesize");
        if (gp != 0) {
            int ps = CTB_DARWIN_CALL0(int, gp);
            if (ps > 0) {
                return (long)ps;
            }
        }
        return 4096L;
    }
    if (name == 57 || name == 58) {
        return 1L;
    }
    if (name == 70 || name == 71) {
        return 1024L;
    }
    return -1L;
}

/* ========================================================================== *
 * C99 Math & Pre-Darwin-8 System.framework Polyfills (PowerPC 10.0/Rhapsody) *
 * ========================================================================== */

float fmaxf(float x, float y) {
    if (x != x) {
        return y;
    }
    if (y != y) {
        return x;
    }
    if (x == 0.0f && y == 0.0f) {
        return (1.0f / x > 0.0f) ? x : y;
    }
    return (x > y) ? x : y;
}

float fminf(float x, float y) {
    if (x != x) {
        return y;
    }
    if (y != y) {
        return x;
    }
    if (x == 0.0f && y == 0.0f) {
        return (1.0f / x < 0.0f) ? x : y;
    }
    return (x < y) ? x : y;
}

static double ctb_call_libm_f64_1(void *volatile *slot, const char *name, double x) {
    void *fn = ctb_lookup_libsystem(slot, name);
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    return 0.0;
}

static double ctb_call_libm_f64_2(
    void *volatile *slot,
    const char *name,
    double x,
    double y
) {
    void *fn = ctb_lookup_libsystem(slot, name);
    if (fn != 0) {
        return ctb_darwin_call_f64_2(fn, x, y);
    }
    return 0.0;
}

#define CTB_DEFINE_F32_FROM_F64_1(fname, dname) \
    float fname(float x) { \
        static void *volatile s_f32 = 0; \
        static void *volatile s_f64 = 0; \
        void *fn32 = ctb_lookup_libsystem(&s_f32, #fname); \
        if (fn32 != 0) { \
            return ctb_darwin_call_f32_1(fn32, x); \
        } \
        return (float)ctb_call_libm_f64_1(&s_f64, #dname, (double)x); \
    }

#define CTB_DEFINE_F32_FROM_F64_2(fname, dname) \
    float fname(float x, float y) { \
        static void *volatile s_f32 = 0; \
        static void *volatile s_f64 = 0; \
        void *fn32 = ctb_lookup_libsystem(&s_f32, #fname); \
        if (fn32 != 0) { \
            return ctb_darwin_call_f32_2(fn32, x, y); \
        } \
        return (float)ctb_call_libm_f64_2(&s_f64, #dname, (double)x, (double)y); \
    }

CTB_DEFINE_F32_FROM_F64_1(acosf, acos)
CTB_DEFINE_F32_FROM_F64_1(asinf, asin)
CTB_DEFINE_F32_FROM_F64_1(atanf, atan)
CTB_DEFINE_F32_FROM_F64_2(atan2f, atan2)
CTB_DEFINE_F32_FROM_F64_1(cosf, cos)
CTB_DEFINE_F32_FROM_F64_1(sinf, sin)
CTB_DEFINE_F32_FROM_F64_1(tanf, tan)
CTB_DEFINE_F32_FROM_F64_1(coshf, cosh)
CTB_DEFINE_F32_FROM_F64_1(sinhf, sinh)
CTB_DEFINE_F32_FROM_F64_1(tanhf, tanh)
CTB_DEFINE_F32_FROM_F64_1(expf, exp)
CTB_DEFINE_F32_FROM_F64_1(logf, log)
CTB_DEFINE_F32_FROM_F64_1(log10f, log10)
CTB_DEFINE_F32_FROM_F64_2(powf, pow)
CTB_DEFINE_F32_FROM_F64_1(sqrtf, sqrt)
CTB_DEFINE_F32_FROM_F64_1(ceilf, ceil)
CTB_DEFINE_F32_FROM_F64_1(floorf, floor)
CTB_DEFINE_F32_FROM_F64_2(fmodf, fmod)
CTB_DEFINE_F32_FROM_F64_1(rintf, rint)

float fabsf(float x) {
    uint32_t u = 0;
    memcpy(&u, &x, sizeof(u));
    u &= 0x7fffffffu;
    memcpy(&x, &u, sizeof(x));
    return x;
}

double copysign(double x, double y) {
    uint64_t ux = 0, uy = 0;
    memcpy(&ux, &x, sizeof(ux));
    memcpy(&uy, &y, sizeof(uy));
    ux = (ux & 0x7fffffffffffffffULL) | (uy & 0x8000000000000000ULL);
    memcpy(&x, &ux, sizeof(x));
    return x;
}

float copysignf(float x, float y) {
    uint32_t ux = 0, uy = 0;
    memcpy(&ux, &x, sizeof(ux));
    memcpy(&uy, &y, sizeof(uy));
    ux = (ux & 0x7fffffffu) | (uy & 0x80000000u);
    memcpy(&x, &ux, sizeof(x));
    return x;
}

double trunc(double x) {
    uint64_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 52) & 0x7ffULL) - 1023;
    if (exp < 0) {
        u &= 0x8000000000000000ULL;
    } else if (exp < 52) {
        u &= ~(0x000fffffffffffffULL >> exp);
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

float truncf(float x) {
    uint32_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 23) & 0xffu) - 127;
    if (exp < 0) {
        u &= 0x80000000u;
    } else if (exp < 23) {
        u &= ~(0x007fffffu >> exp);
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

double round(double x) {
    uint64_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 52) & 0x7ffULL) - 1023;
    if (exp < -1) {
        u &= 0x8000000000000000ULL;
    } else if (exp == -1) {
        u = (u & 0x8000000000000000ULL) | 0x3ff0000000000000ULL;
    } else if (exp < 52) {
        uint64_t mask = 0x000fffffffffffffULL >> exp;
        u += (mask + 1ULL) >> 1;
        u &= ~mask;
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

float roundf(float x) {
    uint32_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 23) & 0xffu) - 127;
    if (exp < -1) {
        u &= 0x80000000u;
    } else if (exp == -1) {
        u = (u & 0x80000000u) | 0x3f800000u;
    } else if (exp < 23) {
        uint32_t mask = 0x007fffffu >> exp;
        u += (mask + 1u) >> 1;
        u &= ~mask;
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

float hypotf(float x, float y) {
    static void *volatile s_f32 = 0;
    void *fn32 = ctb_lookup_libsystem(&s_f32, "hypotf");
    if (fn32 != 0) {
        return ctb_darwin_call_f32_2(fn32, x, y);
    }
    static void *volatile s_hyp = 0;
    void *fn64 = ctb_lookup_libsystem(&s_hyp, "hypot");
    if (fn64 != 0) {
        return (float)ctb_darwin_call_f64_2(fn64, (double)x, (double)y);
    }
    static void *volatile s_sq = 0;
    double dx = (double)x;
    double dy = (double)y;
    return (float)ctb_call_libm_f64_1(&s_sq, "sqrt", dx * dx + dy * dy);
}

float cbrtf(float x) {
    static void *volatile s_f32 = 0;
    void *fn32 = ctb_lookup_libsystem(&s_f32, "cbrtf");
    if (fn32 != 0) {
        return ctb_darwin_call_f32_1(fn32, x);
    }
    static void *volatile s_cb = 0;
    void *fn64 = ctb_lookup_libsystem(&s_cb, "cbrt");
    if (fn64 != 0) {
        return (float)ctb_darwin_call_f64_1(fn64, (double)x);
    }
    if (x == 0.0f || x != x) {
        return x;
    }
    static void *volatile s_pw = 0;
    double ax = (x < 0.0f) ? -(double)x : (double)x;
    double r = ctb_call_libm_f64_2(&s_pw, "pow", ax, 1.0 / 3.0);
    return (float)((x < 0.0f) ? -r : r);
}

double exp2(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "exp2");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    static void *volatile s_pw = 0;
    return ctb_call_libm_f64_2(&s_pw, "pow", 2.0, x);
}

float exp2f(float x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "exp2f");
    if (fn != 0) {
        return ctb_darwin_call_f32_1(fn, x);
    }
    return (float)exp2((double)x);
}

double log2(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "log2");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    static void *volatile s_lg = 0;
    return ctb_call_libm_f64_1(&s_lg, "log", x) * 1.44269504088896340736;
}

float log2f(float x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "log2f");
    if (fn != 0) {
        return ctb_darwin_call_f32_1(fn, x);
    }
    return (float)log2((double)x);
}

double expm1(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "expm1");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    if (x != x || x == 0.0) {
        return x;
    }
    double ax = (x < 0.0) ? -x : x;
    if (ax < 1.0e-5) {
        double x2 = x * x;
        return x + 0.5 * x2 + (x2 * x) / 6.0 + (x2 * x2) / 24.0;
    }
    static void *volatile s_ex = 0;
    return ctb_call_libm_f64_1(&s_ex, "exp", x) - 1.0;
}

double atanh(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "atanh");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    if (x != x || x == 0.0) {
        return x;
    }
    double ax = (x < 0.0) ? -x : x;
    if (ax < 1.0e-5) {
        return x + (x * x * x) / 3.0;
    }
    static void *volatile s_l1p = 0;
    void *l1p = ctb_lookup_libsystem(&s_l1p, "log1p");
    if (l1p != 0) {
        return 0.5 * (ctb_darwin_call_f64_1(l1p, x) - ctb_darwin_call_f64_1(l1p, -x));
    }
    static void *volatile s_lg = 0;
    return 0.5 * ctb_call_libm_f64_1(&s_lg, "log", (1.0 + x) / (1.0 - x));
}

double erf(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "erf");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    if (x != x || x == 0.0) {
        return x;
    }
    static void *volatile s_erfc = 0;
    void *erfc_fn = ctb_lookup_libsystem(&s_erfc, "erfc");
    if (erfc_fn != 0) {
        double ax = (x < 0.0) ? -x : x;
        double r = 1.0 - ctb_darwin_call_f64_1(erfc_fn, ax);
        return (x < 0.0) ? -r : r;
    }
    /* Abramowitz & Stegun 7.1.26 fallback (max error < 1.5e-7) */
    static void *volatile s_ex = 0;
    double ax = (x < 0.0) ? -x : x;
    double t = 1.0 / (1.0 + 0.3275911 * ax);
    double poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 +
                  t * (-1.453152027 + t * 1.061405429))));
    double r = 1.0 - poly * ctb_call_libm_f64_1(&s_ex, "exp", -(ax * ax));
    return (x < 0.0) ? -r : r;
}

double nextafter(double x, double y) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "nextafter");
    if (fn != 0) {
        return ctb_darwin_call_f64_2(fn, x, y);
    }
    if (x != x || y != y) {
        return x + y;
    }
    if (x == y) {
        return y;
    }
    if (x == 0.0) {
        uint64_t u = (y < 0.0) ? 0x8000000000000001ULL : 0x0000000000000001ULL;
        double out = 0.0;
        memcpy(&out, &u, sizeof(out));
        return out;
    }
    uint64_t ux = 0;
    memcpy(&ux, &x, sizeof(ux));
    if ((x < y) == (x > 0.0)) {
        ux++;
    } else {
        ux--;
    }
    double out = 0.0;
    memcpy(&out, &ux, sizeof(out));
    return out;
}

double remainder(double x, double y) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "remainder");
    if (fn != 0) {
        return ctb_darwin_call_f64_2(fn, x, y);
    }
    if (x != x || y != y || y == 0.0) {
        return (x * y) / (x * y);
    }
    static void *volatile s_fm = 0;
    static void *volatile s_fl = 0;
    double ay = (y < 0.0) ? -y : y;
    double r = ctb_call_libm_f64_2(&s_fm, "fmod", x, 2.0 * ay);
    if (r < 0.0) {
        r += 2.0 * ay;
    }
    if (r > ay) {
        r -= 2.0 * ay;
    } else if (r > 0.5 * ay) {
        r -= ay;
    } else if (r < -0.5 * ay) {
        r += ay;
    }
    (void)s_fl;
    return (r == 0.0) ? copysign(0.0, x) : r;
}

ssize_t acl_size(void *acl) {
    typedef ssize_t (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_size");
    if (native != 0) {
        return CTB_DARWIN_CALL1(ssize_t, native, acl);
    }
    (void)acl;
    errno = ENOTSUP;
    return -1;
}

static pthread_mutex_t s_tm_mutex = PTHREAD_MUTEX_INITIALIZER;
static char s_utc_zone[] = "UTC";

struct tm *gmtime_r(const time_t *clock, struct tm *result) {
    typedef struct tm *(*fn_r_t)(const time_t *, struct tm *);
    typedef struct tm *(*fn_t)(const time_t *);
    static void *volatile s_fn_r = 0;
    static void *volatile s_fn = 0;
    fn_r_t native = (fn_r_t)ctb_lookup_libsystem(&s_fn_r, "gmtime_r");
    if (native != 0) {
        return CTB_DARWIN_CALL2(struct tm *, native, clock, result);
    }
    if (clock == 0 || result == 0) {
        errno = EINVAL;
        return 0;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_fn, "gmtime");
    if (legacy == 0) {
        errno = ENOSYS;
        return 0;
    }
    pthread_mutex_lock(&s_tm_mutex);
    struct tm *src = CTB_DARWIN_CALL1(struct tm *, legacy, clock);
    if (src != 0) {
        memcpy(result, src, sizeof(*result));
        if (result->tm_zone == 0) {
            result->tm_zone = s_utc_zone;
        }
    }
    pthread_mutex_unlock(&s_tm_mutex);
    return (src != 0) ? result : 0;
}

struct tm *localtime_r(const time_t *clock, struct tm *result) {
    typedef struct tm *(*fn_r_t)(const time_t *, struct tm *);
    typedef struct tm *(*fn_t)(const time_t *);
    static void *volatile s_fn_r = 0;
    static void *volatile s_fn = 0;
    fn_r_t native = (fn_r_t)ctb_lookup_libsystem(&s_fn_r, "localtime_r");
    if (native != 0) {
        return CTB_DARWIN_CALL2(struct tm *, native, clock, result);
    }
    if (clock == 0 || result == 0) {
        errno = EINVAL;
        return 0;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_fn, "localtime");
    if (legacy == 0) {
        return gmtime_r(clock, result);
    }
    pthread_mutex_lock(&s_tm_mutex);
    struct tm *src = CTB_DARWIN_CALL1(struct tm *, legacy, clock);
    if (src != 0) {
        memcpy(result, src, sizeof(*result));
        if (result->tm_zone == 0) {
            result->tm_zone = s_utc_zone;
        }
    }
    pthread_mutex_unlock(&s_tm_mutex);
    return (src != 0) ? result : 0;
}

int getpwnam_r(
    const char *name,
    void *pwd,
    char *buf,
    size_t buflen,
    void **result
) {
    typedef int (*fn_t)(const char *, void *, char *, size_t, void **);
    typedef struct ctb_darwin_passwd *(*getpwnam_t)(const char *);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getpwnam_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, name, pwd, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (name == 0 || pwd == 0 || buf == 0) {
        return EINVAL;
    }
    struct ctb_darwin_passwd *dst = (struct ctb_darwin_passwd *)pwd;
    pthread_mutex_lock(&s_getpw_mutex);
    getpwnam_t legacy = (getpwnam_t)ctb_lookup_libsystem(&s_legacy, "getpwnam");
    struct ctb_darwin_passwd *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_passwd *, legacy, name)
        : 0;
    if (src != 0 && src->pw_name != 0) {
        memset(dst, 0, sizeof(*dst));
        dst->pw_uid = src->pw_uid;
        dst->pw_gid = src->pw_gid;
        dst->pw_change = src->pw_change;
        dst->pw_expire = src->pw_expire;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->pw_name, &dst->pw_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_passwd, &dst->pw_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_class, &dst->pw_class, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_gecos, &dst->pw_gecos, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_dir, &dst->pw_dir, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_shell, &dst->pw_shell, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    int pfd = ctb_open_common("/etc/passwd", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (pfd < 0) {
        return 0;
    }
    char pwfile[4096];
    ssize_t pn = read(pfd, pwfile, sizeof(pwfile) - 1);
    (void)ctb_raw_close(pfd);
    if (pn <= 0) {
        return 0;
    }
    pwfile[pn] = '\0';
    char *line = pwfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[7];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 7) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc == 7 && strcmp(fields[0], name) == 0) {
                memset(dst, 0, sizeof(*dst));
                dst->pw_uid = (uid_t)strtoul(fields[2], 0, 10);
                dst->pw_gid = (gid_t)strtoul(fields[3], 0, 10);
                size_t cur = 0;
                int err = ctb_pack_pw_str(fields[0], &dst->pw_name, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->pw_passwd, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str("", &dst->pw_class, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[4], &dst->pw_gecos, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[5], &dst->pw_dir, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[6], &dst->pw_shell, buf, buflen, &cur);
                if (err != 0) {
                    return err;
                }
                if (result != 0) {
                    *result = dst;
                }
                return 0;
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

struct ctb_darwin_group {
    char  *gr_name;
    char  *gr_passwd;
    gid_t  gr_gid;
    char **gr_mem;
};

static int ctb_pack_empty_gr_mem(
    char ***out_mem,
    char *buf,
    size_t buflen,
    size_t *cursor
) {
    size_t aligned = (*cursor + sizeof(char *) - 1u) & ~(sizeof(char *) - 1u);
    if (aligned + sizeof(char *) > buflen) {
        return ERANGE;
    }
    char **arr = (char **)(void *)(buf + aligned);
    arr[0] = 0;
    *out_mem = arr;
    *cursor = aligned + sizeof(char *);
    return 0;
}

int getgrgid_r(gid_t gid, void *grp, char *buf, size_t buflen, void **result) {
    typedef int (*fn_t)(gid_t, void *, char *, size_t, void **);
    typedef struct ctb_darwin_group *(*getgrgid_t)(gid_t);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getgrgid_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, gid, grp, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (grp == 0 || buf == 0) {
        return EINVAL;
    }
    struct ctb_darwin_group *dst = (struct ctb_darwin_group *)grp;
    pthread_mutex_lock(&s_getpw_mutex);
    getgrgid_t legacy = (getgrgid_t)ctb_lookup_libsystem(&s_legacy, "getgrgid");
    struct ctb_darwin_group *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_group *, legacy, gid)
        : 0;
    if (src != 0 && src->gr_name != 0) {
        memset(dst, 0, sizeof(*dst));
        dst->gr_gid = src->gr_gid;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->gr_name, &dst->gr_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->gr_passwd, &dst->gr_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    int gfd = ctb_open_common("/etc/group", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (gfd < 0) {
        return 0;
    }
    char grfile[4096];
    ssize_t gn = read(gfd, grfile, sizeof(grfile) - 1);
    (void)ctb_raw_close(gfd);
    if (gn <= 0) {
        return 0;
    }
    grfile[gn] = '\0';
    char *line = grfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[4];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 4) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc >= 3 && fields[2][0] >= '0' && fields[2][0] <= '9') {
                if ((gid_t)strtoul(fields[2], 0, 10) == gid) {
                    memset(dst, 0, sizeof(*dst));
                    dst->gr_gid = gid;
                    size_t cur = 0;
                    int err = ctb_pack_pw_str(fields[0], &dst->gr_name, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->gr_passwd, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
                    if (err != 0) {
                        return err;
                    }
                    if (result != 0) {
                        *result = dst;
                    }
                    return 0;
                }
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

int getgrnam_r(
    const char *name,
    void *grp,
    char *buf,
    size_t buflen,
    void **result
) {
    typedef int (*fn_t)(const char *, void *, char *, size_t, void **);
    typedef struct ctb_darwin_group *(*getgrnam_t)(const char *);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getgrnam_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, name, grp, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (name == 0 || grp == 0 || buf == 0) {
        return EINVAL;
    }
    struct ctb_darwin_group *dst = (struct ctb_darwin_group *)grp;
    pthread_mutex_lock(&s_getpw_mutex);
    getgrnam_t legacy = (getgrnam_t)ctb_lookup_libsystem(&s_legacy, "getgrnam");
    struct ctb_darwin_group *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_group *, legacy, name)
        : 0;
    if (src != 0 && src->gr_name != 0) {
        memset(dst, 0, sizeof(*dst));
        dst->gr_gid = src->gr_gid;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->gr_name, &dst->gr_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->gr_passwd, &dst->gr_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    int gfd = ctb_open_common("/etc/group", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (gfd < 0) {
        return 0;
    }
    char grfile[4096];
    ssize_t gn = read(gfd, grfile, sizeof(grfile) - 1);
    (void)ctb_raw_close(gfd);
    if (gn <= 0) {
        return 0;
    }
    grfile[gn] = '\0';
    char *line = grfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[4];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 4) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc >= 3 && strcmp(fields[0], name) == 0) {
                memset(dst, 0, sizeof(*dst));
                dst->gr_gid = (gid_t)strtoul(fields[2], 0, 10);
                size_t cur = 0;
                int err = ctb_pack_pw_str(fields[0], &dst->gr_name, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->gr_passwd, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
                if (err != 0) {
                    return err;
                }
                if (result != 0) {
                    *result = dst;
                }
                return 0;
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

int ttyname_r(int fd, char *buf, size_t len) {
    typedef int (*fn_r_t)(int, char *, size_t);
    typedef char *(*fn_t)(int);
    static void *volatile s_fn_r = 0;
    static void *volatile s_fn = 0;
    fn_r_t native = (fn_r_t)ctb_lookup_libsystem(&s_fn_r, "ttyname_r");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, fd, buf, len);
    }
    if (buf == 0 || len == 0) {
        return EINVAL;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_fn, "ttyname");
    if (legacy == 0) {
        return ENOTTY;
    }
    pthread_mutex_lock(&s_strerror_mutex);
    char *s = CTB_DARWIN_CALL1(char *, legacy, fd);
    int rc = 0;
    if (s == 0) {
        rc = (errno != 0) ? errno : ENOTTY;
    } else {
        size_t slen = strlen(s) + 1u;
        if (slen > len) {
            rc = ERANGE;
        } else {
            memcpy(buf, s, slen);
        }
    }
    pthread_mutex_unlock(&s_strerror_mutex);
    return rc;
}

int pthread_sigmask(int how, const sigset_t *set, sigset_t *oset) {
    typedef int (*fn_t)(int, const sigset_t *, sigset_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_sigmask");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, how, set, oset);
    }
    static void *volatile s_sp = 0;
    fn_t sp = (fn_t)ctb_lookup_libsystem(&s_sp, "sigprocmask");
    if (sp != 0) {
        if (CTB_DARWIN_CALL3(int, sp, how, set, oset) == 0) {
            return 0;
        }
        return (errno != 0) ? errno : EINVAL;
    }
    return ENOSYS;
}

#ifdef sigfillset
#undef sigfillset
#endif
int sigfillset(sigset_t *set) {
    typedef int (*fn_t)(sigset_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sigfillset");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, set);
    }
    if (set == 0) {
        errno = EINVAL;
        return -1;
    }
    *set = ~(sigset_t)0;
    return 0;
}

char *strsignal(int sig) {
    typedef char *(*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "strsignal");
    if (native != 0) {
        return CTB_DARWIN_CALL1(char *, native, sig);
    }
    static const char *const s_names[32] = {
        "Signal 0", "Hangup", "Interrupt", "Quit",
        "Illegal instruction", "Trace/BPT trap", "Abort trap", "EMT trap",
        "Floating point exception", "Killed", "Bus error", "Segmentation fault",
        "Bad system call", "Broken pipe", "Alarm clock", "Terminated",
        "Urgent I/O condition", "Suspended (signal)", "Suspended", "Continued",
        "Child exited", "Stopped (tty input)", "Stopped (tty output)", "I/O possible",
        "Cputime limit exceeded", "Filesize limit exceeded", "Virtual timer expired",
        "Profiling timer expired", "Window size changes", "Information request",
        "User defined signal 1", "User defined signal 2"
    };
    if (sig >= 0 && sig < 32) {
        return (char *)s_names[sig];
    }
    return (char *)"Unknown signal";
}

char *nl_langinfo(int item) {
    typedef char *(*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "nl_langinfo");
    if (native != 0) {
        return CTB_DARWIN_CALL1(char *, native, item);
    }
    switch (item) {
        case 0:  return (char *)"UTF-8";                /* CODESET */
        case 1:  return (char *)"%a %b %e %H:%M:%S %Y"; /* D_T_FMT */
        case 2:  return (char *)"%m/%d/%y";             /* D_FMT */
        case 3:  return (char *)"%H:%M:%S";             /* T_FMT */
        case 4:  return (char *)"%I:%M:%S %p";          /* T_FMT_AMPM */
        case 5:  return (char *)"AM";                   /* AM_STR */
        case 6:  return (char *)"PM";                   /* PM_STR */
        case 50: return (char *)".";                    /* RADIXCHAR */
        case 51: return (char *)"";                     /* THOUSEP */
        case 52: return (char *)"^[yY]";                /* YESEXPR */
        case 53: return (char *)"^[nN]";                /* NOEXPR */
        default: return (char *)"";
    }
}

int getpgid(pid_t pid) {
    typedef int (*fn_t)(pid_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getpgid");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, pid);
    }
    if (pid == 0 || pid == getpid()) {
        typedef int (*pgrp_t)(void);
        static void *volatile s_pgrp = 0;
        pgrp_t pgrp = (pgrp_t)ctb_lookup_libsystem(&s_pgrp, "getpgrp");
        if (pgrp != 0) {
            return CTB_DARWIN_CALL0(int, pgrp);
        }
    }
    errno = ENOSYS;
    return -1;
}

int getsid(pid_t pid) {
    typedef int (*fn_t)(pid_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getsid");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, pid);
    }
    (void)pid;
    errno = ENOSYS;
    return -1;
}

int sched_get_priority_min(int policy) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sched_get_priority_min");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, policy);
    }
    (void)policy;
    return 15;
}

int sched_get_priority_max(int policy) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sched_get_priority_max");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, policy);
    }
    (void)policy;
    return 47;
}

struct ctb_sockaddr_in {
    uint8_t  sin_len;
    uint8_t  sin_family;
    uint16_t sin_port;
    uint32_t sin_addr;
    char     sin_zero[8];
};

struct ctb_ifaddrs {
    struct ctb_ifaddrs *ifa_next;
    char               *ifa_name;
    unsigned int        ifa_flags;
    void               *ifa_addr;
    void               *ifa_netmask;
    void               *ifa_dstaddr;
    void               *ifa_data;
};

int getifaddrs(void **ifap) {
    typedef int (*fn_t)(void **);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getifaddrs");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, ifap);
    }
    if (ifap == 0) {
        errno = EINVAL;
        return -1;
    }
    /* Synthesize standard loopback `lo0` (127.0.0.1/8, IFF_UP|IFF_LOOPBACK|IFF_RUNNING). */
    size_t total = sizeof(struct ctb_ifaddrs) + 4u + 2u * sizeof(struct ctb_sockaddr_in);
    uint8_t *blk = (uint8_t *)calloc(1u, total);
    if (blk == 0) {
        errno = ENOMEM;
        return -1;
    }
    struct ctb_ifaddrs *ifa = (struct ctb_ifaddrs *)(void *)blk;
    char *nm = (char *)(blk + sizeof(struct ctb_ifaddrs));
    struct ctb_sockaddr_in *addr =
        (struct ctb_sockaddr_in *)(void *)(blk + sizeof(struct ctb_ifaddrs) + 4u);
    struct ctb_sockaddr_in *mask = addr + 1;
    memcpy(nm, "lo0", 4u);
    addr->sin_len = (uint8_t)sizeof(*addr);
    addr->sin_family = 2u; /* AF_INET */
    addr->sin_addr = 0x7f000001u; /* big-endian 127.0.0.1 */
    mask->sin_len = (uint8_t)sizeof(*mask);
    mask->sin_family = 2u;
    mask->sin_addr = 0xff000000u;
    ifa->ifa_name = nm;
    ifa->ifa_flags = 0x49u; /* IFF_UP (0x1) | IFF_LOOPBACK (0x8) | IFF_RUNNING (0x40) */
    ifa->ifa_addr = addr;
    ifa->ifa_netmask = mask;
    *ifap = ifa;
    return 0;
}

void freeifaddrs(void *ifa) {
    typedef void (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "freeifaddrs");
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, ifa);
        return;
    }
    struct ctb_ifaddrs *cur = (struct ctb_ifaddrs *)ifa;
    while (cur != 0) {
        struct ctb_ifaddrs *next = cur->ifa_next;
        free(cur);
        cur = next;
    }
}

struct ctb_if_nameindex {
    unsigned int if_index;
    char        *if_name;
};

void *if_nameindex(void) {
    typedef void *(*fn_t)(void);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "if_nameindex");
    if (native != 0) {
        return CTB_DARWIN_CALL0(void *, native);
    }
    uint8_t *blk = (uint8_t *)calloc(1u, 2u * sizeof(struct ctb_if_nameindex) + 4u);
    if (blk == 0) {
        errno = ENOMEM;
        return 0;
    }
    struct ctb_if_nameindex *arr = (struct ctb_if_nameindex *)(void *)blk;
    char *nm = (char *)(blk + 2u * sizeof(struct ctb_if_nameindex));
    memcpy(nm, "lo0", 4u);
    arr[0].if_index = 1u;
    arr[0].if_name = nm;
    return arr;
}

void if_freenameindex(void *ptr) {
    typedef void (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "if_freenameindex");
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, ptr);
        return;
    }
    free(ptr);
}

char *if_indextoname(unsigned int ifindex, char *ifname) {
    typedef char *(*fn_t)(unsigned int, char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "if_indextoname");
    if (native != 0) {
        return CTB_DARWIN_CALL2(char *, native, ifindex, ifname);
    }
    if (ifindex == 1u && ifname != 0) {
        memcpy(ifname, "lo0", 4u);
        return ifname;
    }
    errno = ENXIO;
    return 0;
}

int getnameinfo(
    const void *sa,
    uint32_t salen,
    char *host,
    uint32_t hostlen,
    char *serv,
    uint32_t servlen,
    int flags
) {
    typedef int (*fn_t)(
        const void *, uint32_t, char *, uint32_t, char *, uint32_t, int
    );
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getnameinfo");
    if (native != 0) {
        return CTB_DARWIN_CALL7(
            int, native, sa, salen, host, hostlen, serv, servlen, flags
        );
    }
    if (sa == 0 || salen < 4u) {
        return 6; /* EAI_FAMILY */
    }
    const uint8_t *raw = (const uint8_t *)sa;
    uint8_t family = raw[1];
    if (family != 2u || salen < sizeof(struct ctb_sockaddr_in)) {
        return 6; /* EAI_FAMILY */
    }
    if ((flags & 4) != 0 && (flags & 2) == 0) { /* NI_NAMEREQD && !NI_NUMERICHOST */
        return 8; /* EAI_NONAME */
    }
    const struct ctb_sockaddr_in *sin = (const struct ctb_sockaddr_in *)sa;
    if (host != 0 && hostlen > 0u) {
        const uint8_t *ip = (const uint8_t *)&sin->sin_addr;
        int n = snprintf(
            host, (size_t)hostlen, "%u.%u.%u.%u", ip[0], ip[1], ip[2], ip[3]
        );
        if (n < 0 || (uint32_t)n >= hostlen) {
            return 12; /* EAI_OVERFLOW */
        }
    }
    if (serv != 0 && servlen > 0u) {
        uint16_t port = sin->sin_port; /* network == big-endian on PPC */
        int n = snprintf(serv, (size_t)servlen, "%u", (unsigned int)port);
        if (n < 0 || (uint32_t)n >= servlen) {
            return 12;
        }
    }
    return 0;
}

int host_processor_info(
    uint32_t host,
    int flavor,
    unsigned int *out_processor_count,
    void **out_processor_info,
    unsigned int *out_processor_infoCnt
) {
    typedef int (*fn_t)(
        uint32_t, int, unsigned int *, void **, unsigned int *
    );
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "host_processor_info");
    if (native != 0) {
        return CTB_DARWIN_CALL5(
            int,
            native,
            host,
            flavor,
            out_processor_count,
            out_processor_info,
            out_processor_infoCnt
        );
    }
    if (out_processor_count != 0) *out_processor_count = 0u;
    if (out_processor_info != 0) *out_processor_info = 0;
    if (out_processor_infoCnt != 0) *out_processor_infoCnt = 0u;
    return 4; /* KERN_INVALID_ARGUMENT / unsupported */
}

int host_statistics(
    unsigned int host_priv,
    int flavor,
    int *host_info_out,
    unsigned int *host_info_outCnt
) {
    typedef int (*fn_t)(unsigned int, int, int *, unsigned int *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "host_statistics");
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            int, native, host_priv, flavor, host_info_out, host_info_outCnt
        );
    }
    if (host_info_out != 0 && host_info_outCnt != 0 && *host_info_outCnt > 0u) {
        memset(host_info_out, 0, (size_t)(*host_info_outCnt) * sizeof(int));
    }
    return 4;
}

int task_for_pid(uint32_t target_tport, int pid, uint32_t *t) {
    typedef int (*fn_t)(uint32_t, int, uint32_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "task_for_pid");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, target_tport, pid, t);
    }
    if (t != 0) {
        *t = 0u;
    }
    return 5; /* KERN_FAILURE */
}

int sysctlbyname(
    const char *name,
    void *oldp,
    size_t *oldlenp,
    const void *newp,
    size_t newlen
) {
    typedef int (*fn_t)(const char *, void *, size_t *, const void *, size_t);
    typedef int (*sysctl_t)(int *, unsigned int, void *, size_t *, const void *, size_t);
    static void *volatile s_fn = 0;
    static void *volatile s_sc = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sysctlbyname");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, name, oldp, oldlenp, newp, newlen);
    }
    if (name == 0) {
        errno = EINVAL;
        return -1;
    }
    sysctl_t sc = (sysctl_t)ctb_lookup_libsystem(&s_sc, "sysctl");
    if (sc != 0) {
        int mib[2] = { 0, 0 };
        if (strcmp(name, "hw.ncpu") == 0) { mib[0] = 6; mib[1] = 3; }
        else if (strcmp(name, "hw.physmem") == 0) { mib[0] = 6; mib[1] = 5; }
        else if (strcmp(name, "hw.usermem") == 0) { mib[0] = 6; mib[1] = 6; }
        else if (strcmp(name, "hw.pagesize") == 0) { mib[0] = 6; mib[1] = 7; }
        else if (strcmp(name, "hw.machine") == 0) { mib[0] = 6; mib[1] = 1; }
        else if (strcmp(name, "hw.model") == 0) { mib[0] = 6; mib[1] = 2; }
        else if (strcmp(name, "kern.ostype") == 0) { mib[0] = 1; mib[1] = 1; }
        else if (strcmp(name, "kern.osrelease") == 0) { mib[0] = 1; mib[1] = 2; }
        else if (strcmp(name, "kern.hostname") == 0) { mib[0] = 1; mib[1] = 10; }
        if (mib[0] != 0) {
            return CTB_DARWIN_CALL6(
                int, sc, mib, 2u, oldp, oldlenp, newp, newlen
            );
        }
        if (strcmp(name, "hw.memsize") == 0 && oldp != 0 && oldlenp != 0 && *oldlenp >= sizeof(uint64_t)) {
            uint32_t phys32 = 0u;
            size_t len32 = sizeof(phys32);
            mib[0] = 6;
            mib[1] = 5; /* HW_PHYSMEM */
            if (CTB_DARWIN_CALL6(int, sc, mib, 2u, &phys32, &len32, 0, 0u) == 0 && phys32 > 0u) {
                uint64_t phys64 = (uint64_t)phys32;
                memcpy(oldp, &phys64, sizeof(phys64));
                *oldlenp = sizeof(phys64);
                return 0;
            }
        }
    }
    errno = ENOENT;
    return -1;
}

int mlockall(int flags) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mlockall");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, flags);
    }
    (void)flags;
    errno = ENOSYS;
    return -1;
}

int sem_wait(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_wait");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_trywait(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_trywait");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_post(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_post");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_close(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_close");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_unlink(const char *name) {
    typedef int (*fn_t)(const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_unlink");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, name);
    }
    errno = ENOSYS;
    return -1;
}

#endif /* __powerpc__ */


