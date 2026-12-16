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
