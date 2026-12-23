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
