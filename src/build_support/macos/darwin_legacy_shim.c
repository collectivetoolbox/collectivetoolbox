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
    void *h = __atomic_load_n(slot, __ATOMIC_ACQUIRE);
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
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}

static void *ctb_libgcc_handle(void) {
    static void *volatile s_handle = 0;
    void *h = ctb_dlopen_cached(&s_handle, "/usr/lib/libgcc_s.1.dylib");
    return (h == (void *)(uintptr_t)1) ? 0 : h;
}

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

static void *ctb_lookup_libsystem(void *volatile *cache, const char *sym_name) {
    void *fn = __atomic_load_n(cache, __ATOMIC_ACQUIRE);
    if (fn == 0) {
        void *h = ctb_libsystem_handle();
        fn = (h != 0) ? dlsym(h, sym_name) : 0;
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
        return ((fn_t)fn)(ctx, ip_before_insn);
    }
    if (ip_before_insn != 0) {
        *ip_before_insn = 0;
    }
    return _Unwind_GetIP(ctx);
}

/* ========================================================================== *
 * 3. Memory Allocation, Pattern Fill, & Math Compiler Intrinsics             *
 * ========================================================================== */

extern void *valloc(size_t size);

int posix_memalign(void **memptr, size_t alignment, size_t size) {
    typedef int (*fn_t)(void **, size_t, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "posix_memalign");
    if (native != 0) {
        return native(memptr, alignment, size);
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
        native(b, pattern4, len);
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
        native(b, pattern8, len);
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
        native(b, pattern16, len);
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

void ctb_bzero_shim(void *s, size_t n) __asm__("___bzero");
void ctb_bzero_shim(void *s, size_t n) {
    typedef void (*fn_t)(void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "bzero");
    if (native != 0) {
        native(s, n);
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

struct ctb_sincos_d ctb_sincos_stret(double x) __asm__("___sincos_stret");
struct ctb_sincos_d ctb_sincos_stret(double x) {
    struct ctb_sincos_d r;
    r.s = sin(x);
    r.c = cos(x);
    return r;
}

struct ctb_sincos_f ctb_sincosf_stret(float x) __asm__("___sincosf_stret");
struct ctb_sincos_f ctb_sincosf_stret(float x) {
    struct ctb_sincos_f r;
    r.s = sinf(x);
    r.c = cosf(x);
    return r;
}

/* ========================================================================== *
 * 4. `$UNIX2003` / `$DARWIN_EXTSN` Shims With Semantic Differences           *
 * ========================================================================== */

#define CTB_O_DIRECTORY 0x00100000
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
    return raw_fn(fd, out);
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
    return fn(fd, cmd, arg);
}

static int ctb_open_common(const char *path, int oflag, mode_t mode) {
    typedef int (*fn_t)(const char *, int, ...);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;

    /* Check if the running kernel natively supports O_CLOEXEC (10.7+) by
     * testing whether libSystem exports `_tlv_bootstrap` (also added in 10.7). */
    static int volatile s_has_10_7_open = 0;
    int has_10_7 = __atomic_load_n(&s_has_10_7_open, __ATOMIC_ACQUIRE);
    if (has_10_7 == 0) {
        void *h = ctb_libsystem_handle();
        has_10_7 = (h != 0 && dlsym(h, "_tlv_bootstrap") != 0) ? 1 : -1;
        __atomic_store_n(&s_has_10_7_open, has_10_7, __ATOMIC_RELEASE);
    }

    fn_t raw_open = (fn_t)ctb_lookup_libsystem(&s_u2003, "open$UNIX2003");
    if (raw_open == 0) {
        raw_open = (fn_t)ctb_lookup_libsystem(&s_base, "open");
    }
    if (raw_open == 0) {
        errno = ENOSYS;
        return -1;
    }

    if (has_10_7 > 0) {
        return raw_open(path, oflag, (int)mode);
    }

    int want_cloexec = (oflag & CTB_O_CLOEXEC) != 0;
    int want_dir = (oflag & CTB_O_DIRECTORY) != 0;
    int stripped = oflag & ~(CTB_O_CLOEXEC | CTB_O_DIRECTORY);

    int fd = raw_open(path, stripped, (int)mode);
    if (fd < 0) {
        return -1;
    }
    if (want_dir) {
        /* Verify opened descriptor is a directory (`O_DIRECTORY` arrived in 10.5). */
        struct stat st64;
        typedef int (*fstat64_fn)(int, struct stat *);
        static void *volatile s_fstat64 = 0;
        fstat64_fn fn64 = (fstat64_fn)ctb_lookup_libsystem(&s_fstat64, "fstat$INODE64");
        int is_dir = 0;
        if (fn64 != 0) {
            if (fn64(fd, &st64) == 0 && S_ISDIR(st64.st_mode)) {
                is_dir = 1;
            }
        } else {
            struct ctb_darwin8_stat st32;
            if (ctb_raw_fstat32(fd, &st32) == 0 && S_ISDIR(st32.st_mode)) {
                is_dir = 1;
            }
        }
        if (!is_dir) {
            close(fd);
            errno = ENOTDIR;
            return -1;
        }
    }
    if (want_cloexec) {
        int cur = ctb_raw_fcntl(fd, F_GETFD, 0);
        if (cur >= 0) {
            (void)ctb_raw_fcntl(fd, F_SETFD, cur | FD_CLOEXEC);
        }
    }
    return fd;
}

int ctb_open_unix2003(const char *path, int oflag, ...) __asm__("_open$UNIX2003");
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
    __asm__("_open$NOCANCEL$UNIX2003");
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

int ctb_fcntl_unix2003(int fd, int cmd, ...) __asm__("_fcntl$UNIX2003");
int ctb_fcntl_unix2003(int fd, int cmd, ...) {
    va_list ap;
    va_start(ap, cmd);
    intptr_t arg = va_arg(ap, intptr_t);
    va_end(ap);

    int rc = ctb_raw_fcntl(fd, cmd, arg);
    if (rc < 0 && cmd == CTB_F_DUPFD_CLOEXEC && errno == EINVAL) {
        int nfd = ctb_raw_fcntl(fd, F_DUPFD, arg);
        if (nfd >= 0) {
            int flags = ctb_raw_fcntl(nfd, F_GETFD, 0);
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

int ctb_unsetenv_unix2003(const char *name) __asm__("_unsetenv$UNIX2003");
int ctb_unsetenv_unix2003(const char *name) {
    typedef int (*fn_u2003_t)(const char *);
    typedef void (*fn_legacy_t)(const char *);
    static void *volatile s_u2003 = 0;
    static void *volatile s_base = 0;
    fn_u2003_t native = (fn_u2003_t)ctb_lookup_libsystem(&s_u2003, "unsetenv$UNIX2003");
    if (native != 0) {
        return native(name);
    }
    if (name == 0 || name[0] == '\0' || strchr(name, '=') != 0) {
        errno = EINVAL;
        return -1;
    }
    fn_legacy_t legacy = (fn_legacy_t)ctb_lookup_libsystem(&s_base, "unsetenv");
    if (legacy != 0) {
        legacy(name);
    }
    return 0;
}

char *ctb_realpath_extsn(const char *path, char *resolved)
    __asm__("_realpath$DARWIN_EXTSN");
char *ctb_realpath_extsn(const char *path, char *resolved) {
    typedef char *(*fn_t)(const char *, char *);
    static void *volatile s_ext = 0;
    static void *volatile s_base = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_ext, "realpath$DARWIN_EXTSN");
    if (native != 0) {
        return native(path, resolved);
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
        return legacy(path, resolved);
    }
    char *alloc_buf = (char *)malloc(PATH_MAX);
    if (alloc_buf == 0) {
        errno = ENOMEM;
        return 0;
    }
    char *res = legacy(path, alloc_buf);
    if (res == 0) {
        int saved = errno;
        free(alloc_buf);
        errno = saved;
        return 0;
    }
    return res;
}

void ctb_syslog_extsn(int priority, const char *message, ...)
    __asm__("_syslog$DARWIN_EXTSN");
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

int ctb_stat_inode64(const char *path, struct ctb_stat_inode64 *buf)
    __asm__("_stat$INODE64");
int ctb_stat_inode64(const char *path, struct ctb_stat_inode64 *buf) {
    typedef int (*fn64_t)(const char *, struct ctb_stat_inode64 *);
    typedef int (*fn32_t)(const char *, struct ctb_darwin8_stat *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "stat$INODE64");
    if (native != 0) {
        return native(path, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "stat");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_stat st32;
    if (legacy(path, &st32) != 0) {
        return -1;
    }
    ctb_convert_stat32_to_64(&st32, buf);
    if (path != 0) {
        ctb_try_fill_birthtime(path, 0, buf);
    }
    return 0;
}

int ctb_lstat_inode64(const char *path, struct ctb_stat_inode64 *buf)
    __asm__("_lstat$INODE64");
int ctb_lstat_inode64(const char *path, struct ctb_stat_inode64 *buf) {
    typedef int (*fn64_t)(const char *, struct ctb_stat_inode64 *);
    typedef int (*fn32_t)(const char *, struct ctb_darwin8_stat *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "lstat$INODE64");
    if (native != 0) {
        return native(path, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "lstat");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_stat st32;
    if (legacy(path, &st32) != 0) {
        return -1;
    }
    ctb_convert_stat32_to_64(&st32, buf);
    if (path != 0) {
        ctb_try_fill_birthtime(path, 1, buf);
    }
    return 0;
}

int ctb_fstat_inode64(int fd, struct ctb_stat_inode64 *buf)
    __asm__("_fstat$INODE64");
int ctb_fstat_inode64(int fd, struct ctb_stat_inode64 *buf) {
    typedef int (*fn64_t)(int, struct ctb_stat_inode64 *);
    static void *volatile s_fn64 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "fstat$INODE64");
    if (native != 0) {
        return native(fd, buf);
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
    char pathbuf[PATH_MAX];
    if (ctb_raw_fcntl(fd, CTB_F_GETPATH, (intptr_t)pathbuf) == 0) {
        ctb_try_fill_birthtime(pathbuf, 1, buf);
    }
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
    __asm__("_statfs$INODE64");
int ctb_statfs_inode64(const char *path, struct ctb_statfs_inode64 *buf) {
    typedef int (*fn64_t)(const char *, struct ctb_statfs_inode64 *);
    typedef int (*fn32_t)(const char *, struct ctb_darwin8_statfs *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "statfs$INODE64");
    if (native != 0) {
        return native(path, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "statfs");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_statfs raw;
    memset(&raw, 0, sizeof(raw));
    if (legacy(path, &raw) != 0) {
        return -1;
    }
    ctb_convert_statfs32_to_64(&raw, buf);
    return 0;
}

int ctb_fstatfs_inode64(int fd, struct ctb_statfs_inode64 *buf)
    __asm__("_fstatfs$INODE64");
int ctb_fstatfs_inode64(int fd, struct ctb_statfs_inode64 *buf) {
    typedef int (*fn64_t)(int, struct ctb_statfs_inode64 *);
    typedef int (*fn32_t)(int, struct ctb_darwin8_statfs *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "fstatfs$INODE64");
    if (native != 0) {
        return native(fd, buf);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "fstatfs");
    if (legacy == 0 || buf == 0) {
        errno = (buf == 0) ? EFAULT : ENOSYS;
        return -1;
    }
    struct ctb_darwin8_statfs raw;
    memset(&raw, 0, sizeof(raw));
    if (legacy(fd, &raw) != 0) {
        return -1;
    }
    ctb_convert_statfs32_to_64(&raw, buf);
    return 0;
}

int ctb_getfsstat_inode64(struct ctb_statfs_inode64 *buf, int bufsize, int flags)
    __asm__("_getfsstat$INODE64");
int ctb_getfsstat_inode64(struct ctb_statfs_inode64 *buf, int bufsize, int flags) {
    typedef int (*fn64_t)(struct ctb_statfs_inode64 *, int, int);
    typedef int (*fn32_t)(struct ctb_darwin8_statfs *, int, int);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "getfsstat$INODE64");
    if (native != 0) {
        return native(buf, bufsize, flags);
    }
    fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "getfsstat");
    if (legacy == 0) {
        errno = ENOSYS;
        return -1;
    }
    if (buf == 0 || bufsize <= 0) {
        return legacy(0, 0, flags);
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
    int count = legacy(raw_arr, raw_bytes, flags);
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
    __asm__("_getmntinfo$INODE64");
int ctb_getmntinfo_inode64(struct ctb_statfs_inode64 **mntbufp, int flags) {
    typedef int (*fn64_t)(struct ctb_statfs_inode64 **, int);
    static void *volatile s_fn64 = 0;
    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "getmntinfo$INODE64");
    if (native != 0) {
        return native(mntbufp, flags);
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
        return native(path);
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_base, "opendir");
    if (legacy == 0) {
        errno = ENOSYS;
        return 0;
    }
    void *raw = legacy(path);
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
            (void)cfn(raw);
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

void *ctb_opendir_inode64(const char *path) __asm__("_opendir$INODE64");
void *ctb_opendir_inode64(const char *path) {
    return ctb_opendir_impl(path);
}

void *ctb_opendir_inode64_u2003(const char *path)
    __asm__("_opendir$INODE64$UNIX2003");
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
        return native(fd);
    }

    /* Pre-10.10 fallback: resolve path via F_GETPATH, open a directory stream,
     * and retain ownership of `fd` inside `ctb_dir_wrap` until `closedir`! */
    char pathbuf[PATH_MAX];
    if (ctb_raw_fcntl(fd, CTB_F_GETPATH, (intptr_t)pathbuf) != 0) {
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
        raw = op64(pathbuf);
        is_in64 = 1;
    } else {
        open_fn op32 = (open_fn)ctb_lookup_libsystem(&s_op32, "opendir");
        if (op32 == 0) {
            errno = ENOSYS;
            return 0;
        }
        raw = op32(pathbuf);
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
            (void)cfn(raw);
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

void *ctb_fdopendir_inode64(int fd) __asm__("_fdopendir$INODE64");
void *ctb_fdopendir_inode64(int fd) {
    return ctb_fdopendir_impl(fd);
}

void *ctb_fdopendir_inode64_u2003(int fd)
    __asm__("_fdopendir$INODE64$UNIX2003");
void *ctb_fdopendir_inode64_u2003(int fd) {
    return ctb_fdopendir_impl(fd);
}

void *fdopendir(int fd) {
    return ctb_fdopendir_impl(fd);
}

struct ctb_dirent_inode64 *ctb_readdir_inode64(void *dirp)
    __asm__("_readdir$INODE64");
struct ctb_dirent_inode64 *ctb_readdir_inode64(void *dirp) {
    typedef struct ctb_dirent_inode64 *(*fn64_t)(void *);
    typedef struct ctb_darwin8_dirent *(*fn32_t)(void *);
    static void *volatile s_fn64 = 0;
    static void *volatile s_fn32 = 0;

    if (ctb_is_dir_wrap(dirp)) {
        struct ctb_dir_wrap *wrap = (struct ctb_dir_wrap *)dirp;
        if (wrap->raw_is_inode64) {
            fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "readdir$INODE64");
            return (native != 0) ? native(wrap->raw_dir) : 0;
        }
        fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "readdir");
        if (legacy == 0) {
            errno = ENOSYS;
            return 0;
        }
        struct ctb_darwin8_dirent *d32 = legacy(wrap->raw_dir);
        if (d32 == 0) {
            return 0;
        }
        ctb_convert_dirent32_to_64(d32, &wrap->entry_buf);
        return &wrap->entry_buf;
    }

    fn64_t native = (fn64_t)ctb_lookup_libsystem(&s_fn64, "readdir$INODE64");
    if (native != 0) {
        return native(dirp);
    }
    errno = EBADF;
    return 0;
}

int ctb_readdir_r_inode64(
    void *dirp,
    struct ctb_dirent_inode64 *entry,
    struct ctb_dirent_inode64 **result
) __asm__("_readdir_r$INODE64");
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
            return (native != 0) ? native(wrap->raw_dir, entry, result) : ENOSYS;
        }
        fn32_t legacy = (fn32_t)ctb_lookup_libsystem(&s_fn32, "readdir_r");
        if (legacy == 0) {
            return ENOSYS;
        }
        struct ctb_darwin8_dirent tmp32;
        struct ctb_darwin8_dirent *res32 = 0;
        int rc = legacy(wrap->raw_dir, &tmp32, &res32);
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
        return native(dirp, entry, result);
    }
    return EBADF;
}

int ctb_closedir_u2003(void *dirp) __asm__("_closedir$UNIX2003");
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
        int rc = raw_close(raw);
        if (fd >= 0) {
            int close_rc = close(fd);
            if (rc == 0 && close_rc != 0) {
                rc = close_rc;
            }
        }
        return rc;
    }
    return raw_close(dirp);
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
                legacy(wrap->raw_dir);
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
        native(dirp);
    }
}

void ctb_rewinddir_inode64(void *dirp) __asm__("_rewinddir$INODE64");
void ctb_rewinddir_inode64(void *dirp) {
    ctb_rewinddir_impl(dirp);
}

void ctb_rewinddir_inode64_u2003(void *dirp)
    __asm__("_rewinddir$INODE64$UNIX2003");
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
                legacy(wrap->raw_dir, loc);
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
        native(dirp, loc);
    }
}

void ctb_seekdir_inode64(void *dirp, long loc) __asm__("_seekdir$INODE64");
void ctb_seekdir_inode64(void *dirp, long loc) {
    ctb_seekdir_impl(dirp, loc);
}

void ctb_seekdir_inode64_u2003(void *dirp, long loc)
    __asm__("_seekdir$INODE64$UNIX2003");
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
            return (legacy != 0) ? legacy(wrap->raw_dir) : -1;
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
    return (native != 0) ? native(dirp) : -1;
}

long ctb_telldir_inode64(void *dirp) __asm__("_telldir$INODE64");
long ctb_telldir_inode64(void *dirp) {
    return ctb_telldir_impl(dirp);
}

long ctb_telldir_inode64_u2003(void *dirp)
    __asm__("_telldir$INODE64$UNIX2003");
long ctb_telldir_inode64_u2003(void *dirp) {
    return ctb_telldir_impl(dirp);
}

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
        return native(dirp);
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
    if (ctb_raw_fcntl(fd, CTB_F_GETPATH, (intptr_t)base) != 0) {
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
        return native(dirfd, path, oflag, (int)mode);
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
) __asm__("_fstatat$INODE64");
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
        return native(dirfd, path, buf, flag);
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
        return native(dirfd, path, flag);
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
        return native(dirfd, path, mode);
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
        return native(target, newdirfd, linkpath);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(newdirfd, linkpath, resolved) != 0) {
        return -1;
    }
    return symlink(target, resolved);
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
        return native(olddirfd, oldpath, newdirfd, newpath, flags);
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
        return native(dirfd, path, owner, group, flag);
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
        return native(dirfd, path, mode, flag);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    if ((flag & CTB_AT_SYMLINK_NOFOLLOW) != 0) {
        typedef int (*lchmod_fn)(const char *, mode_t);
        static void *volatile s_lchmod = 0;
        lchmod_fn lc = (lchmod_fn)ctb_lookup_libsystem(&s_lchmod, "lchmod");
        if (lc != 0) {
            return lc(resolved, mode);
        }
        int sfd = ctb_open_common(resolved, O_SYMLINK | O_RDONLY, 0);
        if (sfd < 0) {
            return -1;
        }
        int rc = fchmod(sfd, mode);
        int saved = errno;
        close(sfd);
        errno = saved;
        return rc;
    }
    return chmod(resolved, mode);
}

ssize_t readlinkat(int dirfd, const char *path, char *buf, size_t bufsiz) {
    typedef ssize_t (*fn_t)(int, const char *, char *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "readlinkat");
    if (native != 0) {
        return native(dirfd, path, buf, bufsiz);
    }
    char resolved[PATH_MAX];
    if (ctb_resolve_at_path(dirfd, path, resolved) != 0) {
        return -1;
    }
    return readlink(resolved, buf, bufsiz);
}

int renameat(int olddirfd, const char *oldpath, int newdirfd, const char *newpath) {
    typedef int (*fn_t)(int, const char *, int, const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "renameat");
    if (native != 0) {
        return native(olddirfd, oldpath, newdirfd, newpath);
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
        return native(fromfd, from, tofd, to, flags);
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
        return native(dirfd, path, mode, flags);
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
        return native(dirfd, path, mode);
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
        return native(dirfd, path, mode, dev);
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
        return native(fd, times);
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
        return native(dirfd, path, times, flag);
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
                return lut(resolved, 0);
            }
            int sfd = ctb_open_common(resolved, O_SYMLINK | O_RDWR, 0);
            if (sfd >= 0) {
                int rc = futimes(sfd, 0);
                int saved = errno;
                close(sfd);
                errno = saved;
                return rc;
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
            return lut(resolved, tv);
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
        return setattrlist(resolved, &al, &tbuf, sizeof(tbuf), CTB_FSOPT_NOFOLLOW);
    }
    return utimes(resolved, tv);
}

int fclonefileat(int srcfd, int dst_dirfd, const char *dst, uint32_t flags) {
    typedef int (*fn_t)(int, int, const char *, uint32_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "fclonefileat");
    if (native != 0) {
        return native(srcfd, dst_dirfd, dst, flags);
    }
    errno = ENOTSUP;
    return -1;
}

int clonefile(const char *src, const char *dst, uint32_t flags) {
    typedef int (*fn_t)(const char *, const char *, uint32_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "clonefile");
    if (native != 0) {
        return native(src, dst, flags);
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
            return native();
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
            return native(s);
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
            return native(s, flag, dst);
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
            return native(s, flag, src);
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
            return native(from_fd, to_fd, state, flags);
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
        return native(clk_id, tp);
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
        return native(clk_id, tp);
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
        return native(clk_id, tp);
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
        return native(clk_id);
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
        return native(bytes, count);
    }
    return (ctb_read_urandom(bytes, count) == 0) ? 0 : -1;
}

int getentropy(void *buf, size_t buflen) {
    typedef int (*fn_t)(void *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getentropy");
    if (native != 0) {
        return native(buf, buflen);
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
        native(buf, nbytes);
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
extern unsigned int mach_task_self_;
extern int semaphore_create(
    unsigned int task,
    unsigned int *semaphore,
    int policy,
    int value
);
extern int semaphore_destroy(unsigned int task, unsigned int semaphore);
extern int semaphore_signal(unsigned int semaphore);
extern int semaphore_wait(unsigned int semaphore);
extern int semaphore_timedwait(
    unsigned int semaphore,
    struct ctb_mach_timespec wait_time
);

#define CTB_DISPATCH_TIME_NOW     0ULL
#define CTB_DISPATCH_TIME_FOREVER (~0ULL)
#define CTB_KERN_SUCCESS          0
#define CTB_KERN_ABORTED          14

struct ctb_dispatch_sema {
    volatile int32_t refcnt;
    unsigned int     port;
};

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
        return native(value);
    }
    if (value < 0) {
        return 0;
    }
    unsigned int port = 0;
    if (semaphore_create(mach_task_self_, &port, 0 /* SYNC_POLICY_FIFO */, (int)value)
        != CTB_KERN_SUCCESS) {
        return 0;
    }
    struct ctb_dispatch_sema *ds =
        (struct ctb_dispatch_sema *)malloc(sizeof(struct ctb_dispatch_sema));
    if (ds == 0) {
        (void)semaphore_destroy(mach_task_self_, port);
        return 0;
    }
    ds->refcnt = 1;
    ds->port = port;
    return ds;
}

uint64_t dispatch_time(uint64_t when, int64_t delta) {
    if (ctb_has_native_gcd()) {
        typedef uint64_t (*fn_t)(uint64_t, int64_t);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_time");
        return native(when, delta);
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
        return native(dsema, timeout);
    }
    struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)dsema;
    if (timeout == CTB_DISPATCH_TIME_FOREVER) {
        int kr;
        do {
            kr = semaphore_wait(ds->port);
        } while (kr == CTB_KERN_ABORTED);
        return (kr == CTB_KERN_SUCCESS) ? 0 : -1;
    }
    if (timeout == CTB_DISPATCH_TIME_NOW) {
        struct ctb_mach_timespec zero_ts = { 0, 0 };
        int kr = semaphore_timedwait(ds->port, zero_ts);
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
        int kr = semaphore_timedwait(ds->port, mts);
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
        return native(dsema);
    }
    struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)dsema;
    (void)semaphore_signal(ds->port);
    return 0;
}

void dispatch_retain(void *object) {
    if (ctb_has_native_gcd()) {
        typedef void (*fn_t)(void *);
        static void *volatile s_fn = 0;
        fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "dispatch_retain");
        native(object);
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
        native(object);
        return;
    }
    if (object != 0) {
        struct ctb_dispatch_sema *ds = (struct ctb_dispatch_sema *)object;
        if (__atomic_sub_fetch(&ds->refcnt, 1, __ATOMIC_ACQ_REL) == 0) {
            (void)semaphore_destroy(mach_task_self_, ds->port);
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
        return native(thread, thread_id);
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
        return native(name);
    }
    (void)name;
    return 0;
}

int pthread_getname_np(pthread_t thread, char *name, size_t len) {
    typedef int (*fn_t)(pthread_t, char *, size_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_getname_np");
    if (native != 0) {
        return native(thread, name, len);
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
        return native(path);
    }
    errno = ENOSYS;
    return -1;
}

int pthread_fchdir_np(int fd) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_fchdir_np");
    if (native != 0) {
        return native(fd);
    }
    errno = ENOSYS;
    return -1;
}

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

int backtrace(void **array, int size) {
    typedef int (*fn_t)(void **, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "backtrace");
    if (native != 0) {
        return native(array, size);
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
}

char **backtrace_symbols(void *const *array, int size) {
    typedef char **(*fn_t)(void *const *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "backtrace_symbols");
    if (native != 0) {
        return native(array, size);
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
        native(array, size, fd);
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
        return native(attr);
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
        return native(attr);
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
        return native(attr, flags);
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
        return native(attr, flags);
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
        return native(attr, pgroup);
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
        return native(attr, pgroup);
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
        return native(attr, sigdefault);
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
        return native(attr, sigmask);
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
        return native(file_actions);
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
        return native(file_actions);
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
        return native(file_actions, fd);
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
        return native(file_actions, fd, newfd);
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
        return native(file_actions, fd, path, oflag, mode);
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
        return native(pid, path, file_actions, attrp, argv, envp);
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
        return native(pid, file, file_actions, attrp, argv, envp);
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
        return native(fd, iov, iovcnt, offset);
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
        return native(fd, iov, iovcnt, offset);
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
        return native(path, type);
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
        return file_fn(path, type);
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
        return native(path, type, acl);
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
        return file_fn(path, type, acl);
    }
    errno = ENOTSUP;
    return -1;
}

int acl_delete_link_np(const char *path, int type) {
    typedef int (*fn_t)(const char *, int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_delete_link_np");
    if (native != 0) {
        return native(path, type);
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
        return native(host_priv, flavor, host_info64_out, host_info64_outCnt);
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
        return native(buffer, buffersize);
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
        return native(pid, flavor, arg, buffer, buffersize);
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
        return native(pid, buffer, buffersize);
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
        return native(pid, flavor, buffer);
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
        return ((fn_t)fn)(url, eff_key, propertyValueTypeRefPtr, error);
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
        return ((fn_t)fn)();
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
    return (fn != CTB_SENTINEL && err != 0) ? ((fn_t)fn)(err) : -1;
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
    return (fn != CTB_SENTINEL && err != 0) ? ((fn_t)fn)(err) : 0;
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
        return ((fn_t)fn)(anchors);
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
    return (fn != CTB_SENTINEL) ? ((fn_t)fn)(trust) : 0;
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
    return (fn != CTB_SENTINEL) ? ((fn_t)fn)(trust, exceptions) : 0;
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
        return ((fn_t)fn)(trust, error);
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
        int32_t status = ((legacy_eval_fn)lfn)(trust, &res);
        /* kSecTrustResultProceed == 1, kSecTrustResultUnspecified == 4 */
        if (status == 0 && (res == 1 || res == 4)) {
            return 1;
        }
    }
    return 0;
}
