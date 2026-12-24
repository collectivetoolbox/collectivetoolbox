#include "compat.h"
#include "wasmrt.h"
#include "wr_be.h"
/* SPDX-License-Identifier: AGPL-3.0-or-later AND Apache-2.0 */
/* SPDX-License-Identifier for parts from wasm-rt: Apache-2.0 */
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
//  Copyright 2026 Abdi Moalim
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
*/


/*
 * wr_std.c -- Pure pre-ANSI K&R C adapter connecting the wr_be.h backend
 * interface directly to the unified pure-K&R wasmrt engine
 * (wr_num.c + wr_parse.c + wr_ext.c + wr_ops.c + wr_flt.c + wr_exec.c +
 *  wr_init.c + wr_simd.c).
 * Replaces the old duplicate wr_v5.c stub runtime.
 */

wr_inst_t *g_wr_inst;

/*
 * wr_std_yld: wasmrt host-import trampoline bound to
 * `env.__ctb_capability_yield`. Forwards control to `g_wr_inst->wi_yld`.
 */
int wr_std_yld(inst, args, argc, results, res_c)
WR_wins *inst;
WR_val *args;
int argc;
WR_val *results;
int res_c;
{
    int (*yfn)(); /* local function pointer for V4/V5 indirect call */
    if (res_c > 0 && results) {
        wn_zero(results[0].vl_b, 16);
        results[0].vl_typ = WR_TI32;
    }
    if (g_wr_inst && g_wr_inst->wi_yld) {
        yfn = g_wr_inst->wi_yld;
        (*yfn)(g_wr_inst);
    }
    return WR_OK;
}

/* wr_mnew: allocate an opaque wr_mod_t and its backing WR_wmod. */
wr_mod_t *wr_mnew()
{
    char *c_calloc();
    wr_mod_t *m;   /* allocated wrapper handle */
    WR_wmod *wm;   /* backing module struct (for V5 sizeof expr) */
    m = c_calloc(1, sizeof *m);
    if (!m) return C_NULL;
    wm = c_calloc(1, sizeof *wm);
    if (!wm) {
        c_free(m);
        return C_NULL;
    }
    m->wm_impl = wm;
    return m;
}

/* wr_mdel: release parsed module arrays and free wr_mod_t. */
int wr_mdel(m)
wr_mod_t *m;
{
    if (!m) return 0;
    if (m->wm_impl) {
        wp_free(m->wm_impl);
        c_free(m->wm_impl);
    }
    c_free(m);
    return 0;
}

/* wr_load: parse `bytes[0..len-1]` as binary Wasm into `m`. */
int wr_load(m, bytes, len)
wr_mod_t *m;
char *bytes;
int len;
{
    return (wp_load(m->wm_impl, bytes, len) == WR_OK) ? 0 : -1;
}

/* wr_inew: allocate an opaque wr_inst_t and its backing WR_wins. */
wr_inst_t *wr_inew()
{
    char *c_calloc();
    wr_inst_t *in; /* allocated wrapper handle */
    WR_wins *wi;   /* backing instance struct (for V5 sizeof expr) */
    in = c_calloc(1, sizeof *in);
    if (!in) return C_NULL;
    wi = c_calloc(1, sizeof *wi);
    if (!wi) {
        c_free(in);
        return C_NULL;
    }
    in->wi_impl = wi;
    return in;
}

/* wr_idel: free wr_inst_t and its backing WR_wins. */
int wr_idel(in)
wr_inst_t *in;
{
    if (!in) return 0;
    if (in->wi_impl) c_free(in->wi_impl);
    c_free(in);
    return 0;
}

/* wr_ayld: register yield callback `fn(wr_inst_t*)` for env.__ctb_capability_yield. */
int wr_ayld(in, fn)
wr_inst_t *in;
int (*fn)();
{
    in->wi_yld = fn;
    return (wp_ahst(in->wi_impl, "env", "__ctb_capability_yield", wr_std_yld, -1) == WR_OK) ? 0 : -1;
}

/* wr_init: instantiate parsed module `m` into instance `in`. */
int wr_init(in, m)
wr_inst_t *in;
wr_mod_t *m;
{
    in->wi_mod = m;
    return (we_init(in->wi_impl, m->wm_impl) == WR_OK) ? 0 : -1;
}

/* wr_ifree: release instance linear memory and tables. */
int wr_ifree(in)
wr_inst_t *in;
{
    we_free(in->wi_impl);
    return 0;
}

/* wr_fexp: look up export `name` of `kind` (WR_KFUNC or WR_KGLOB), returning index or -1. */
int wr_fexp(m, name, kind)
wr_mod_t *m;
char *name;
int kind;
{
    int ek; /* mapped wasmrt extern kind */
    ek = (kind == WR_KGLOB) ? WR_EGLB : WR_EFUNC;
    return wp_fexp(m->wm_impl, name, ek);
}

/* wr_call: invoke exported 0-arg function `fidx` on `in`, storing result in `*out_val`. */
int wr_call(in, fidx, out_val)
wr_inst_t *in;
int fidx;
int *out_val;
{
    wr_inst_t *saved; /* previous g_wr_inst restored on return */
    WR_val res[1];    /* result slot */
    int err;          /* execution status */
    wn_zero(res[0].vl_b, 16);
    res[0].vl_typ = WR_TI32;
    saved = g_wr_inst;
    g_wr_inst = in;
    err = we_call(in->wi_impl, fidx, C_NULL, 0, res, 1);
    g_wr_inst = saved;
    if (out_val) *out_val = wn_g16(res[0].vl_b);
    return (err == WR_OK) ? 0 : -1;
}

/* wr_msiz: return current linear memory size of `in` in bytes. */
int wr_msiz(in)
wr_inst_t *in;
{
    WR_wins *wi; /* inner wasmrt instance */
    wi = in->wi_impl;
    return wi->wi_msz;
}

/* wr_mptr: return base pointer to linear memory of `in`. */
char *wr_mptr(in)
wr_inst_t *in;
{
    WR_wins *wi; /* inner wasmrt instance */
    wi = in->wi_impl;
    return wi->wi_mem;
}

/* wr_mgrow: grow linear memory of `in` to hold at least `need` bytes. */
int wr_mgrow(in, need)
wr_inst_t *in;
int need;
{
    char *c_calloc();
    char *c_mcpy();
    WR_wins *wi;   /* inner wasmrt instance */
    int curp;      /* current page count */
    int needp;     /* required page count */
    int sz;        /* native int byte width (no #ifdef) */
    char *nm;      /* reallocated buffer on 16-bit PDP-11 */
    wi = in->wi_impl;
    if (need <= wi->wi_msz) return 0;
    sz = sizeof sz;
    if (sz >= 4) {
        curp = wi->wi_msz >> 16;
        needp = (need + 32767 + 32768) >> 16;
        if (needp <= curp) return 0;
        return (we_mgro(wi, needp - curp) >= 0) ? 0 : -1;
    }
    nm = c_calloc(1, need);
    if (!nm) return -1;
    if (wi->wi_msz > 0 && wi->wi_mem) {
        c_mcpy(nm, wi->wi_mem, wi->wi_msz);
        c_free(wi->wi_mem);
    }
    wi->wi_mem = nm;
    wi->wi_msz = need;
    wn_u32i(wi->wi_msz4, need, 4);
    return 0;
}

/* wr_gget: read i32 global at index `gidx` (returns 0 if gidx < 0). */
int wr_gget(in, gidx)
wr_inst_t *in;
int gidx;
{
    WR_wins *wi; /* inner wasmrt instance */
    wi = in->wi_impl;
    if (gidx < 0 || gidx >= wi->wi_nglb) return 0;
    return wn_g16(wi->wi_glb[gidx].gb_val);
}

/* wr_gset: write i32 `val` into global at index `gidx` (no-op if gidx < 0). */
int wr_gset(in, gidx, val)
wr_inst_t *in;
int gidx;
int val;
{
    WR_wins *wi; /* inner wasmrt instance */
    wi = in->wi_impl;
    if (gidx < 0 || gidx >= wi->wi_nglb) return 0;
    wn_s32i(wi->wi_glb[gidx].gb_val, val, 4);
    return 0;
}
