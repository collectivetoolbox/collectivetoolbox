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
