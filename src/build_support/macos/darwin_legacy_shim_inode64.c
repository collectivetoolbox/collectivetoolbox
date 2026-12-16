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
