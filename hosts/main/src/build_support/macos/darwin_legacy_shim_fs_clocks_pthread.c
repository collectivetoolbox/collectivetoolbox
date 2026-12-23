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

static void ctb_flush_pre_darwin6_link_parent(const char *target_path) {
    typedef int (*open_fn)(const char *, int, ...);
    static void *volatile s_op = 0;
    static int volatile s_has_futimes = 0;
    if (target_path == 0) {
        return;
    }
    int hf = __atomic_load_n(&s_has_futimes, __ATOMIC_RELAXED);
    if (hf == 0) {
        static void *volatile s_ft = 0;
        hf = (ctb_lookup_libsystem(&s_ft, "futimes") != 0) ? 1 : -1;
        __atomic_store_n(&s_has_futimes, hf, __ATOMIC_RELEASE);
    }
    if (hf >= 0) {
        return;
    }
    /*
     * Pre-Darwin-6 (`xnu-103` / Mac OS X 10.0–10.1) HFS+ `hfs_vnop_link` sets
     * lazy `C_UPDATE | C_CHANGE` flags on the target parent directory cnode
     * when adding a 3rd+ hard link without materializing `c_mtime`/`c_ctime`
     * for `stat`/`lstat` until `hfs_fsync`/`hfs_update` runs. Flush the parent
     * directory vnode synchronously before returning to user space.
     */
    int saved_err = errno;
    char parent[PATH_MAX];
    const char *slash = strrchr(target_path, '/');
    const char *dir_path = ".";
    if (slash != 0) {
        size_t dir_len = (slash == target_path) ? 1u : (size_t)(slash - target_path);
        if (dir_len < sizeof(parent)) {
            memcpy(parent, target_path, dir_len);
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
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "link");
    if (native == 0) {
        errno = ENOSYS;
        return -1;
    }
    int rc = CTB_DARWIN_CALL2(int, native, path1, path2);
    if (rc == 0) {
        ctb_flush_pre_darwin6_link_parent(path2);
    }
    return rc;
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
