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
