#include "compat.h"
#include "vmem.h"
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
 * wr_std.c -- Portable `wr_be.h` backend adapter connecting `host.c` / `p_wrun.c`
 * to the float-free, `vmem_t`-paged, explicit-stack `wasmrt` engine.
 */

wr_inst_t *g_wr_in;

/* wr_sycb: host-import trampoline bound to `env.__ctb_capability_yield`. */
int wr_sycb(inst, args, argc, results, res_c)
WR_wins *inst;
WR_val *args;
int argc;
WR_val *results;
int res_c;
{
    int (*yfn)();
    if (res_c > 0 && results) {
        wn_zero(results[0].vl_b, 16);
        results[0].vl_typ = WR_TI32;
    }
    if (g_wr_in && g_wr_in->wi_yld) {
        yfn = g_wr_in->wi_yld;
        (*yfn)(g_wr_in);
    }
    return WR_OK;
}

/* wr_mnew: allocate an opaque `wr_mod_t` and its backing `WR_wmod`. */
wr_mod_t *wr_mnew()
{
    char *c_calloc();
    wr_mod_t *m;
    WR_wmod *wm;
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

/* wr_mdel: release parsed module arrays and free `wr_mod_t`. */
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

/* wr_load: parse `bytes[0..len-1]` in RAM into `m`. */
int wr_load(m, bytes, len)
wr_mod_t *m;
char *bytes;
int len;
{
    return (wp_load(m->wm_impl, bytes, len) == WR_OK) ? 0 : -1;
}

/* wr_ldfl: stream-parse `.wasm` file `path` into `m`. */
int wr_ldfl(m, path)
wr_mod_t *m;
char *path;
{
    return (wp_ldfl(m->wm_impl, path) == WR_OK) ? 0 : -1;
}

/* wr_inew: allocate an opaque `wr_inst_t` and its backing `WR_wins`. */
wr_inst_t *wr_inew()
{
    char *c_calloc();
    wr_inst_t *in;
    WR_wins *wi;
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

/* wr_idel: free `wr_inst_t` and its backing `WR_wins`. */
int wr_idel(in)
wr_inst_t *in;
{
    if (!in) return 0;
    if (in->wi_impl) c_free(in->wi_impl);
    c_free(in);
    return 0;
}

/* wr_ayld: register in-process yield callback `fn(wr_inst_t*)`. */
int wr_ayld(in, fn)
wr_inst_t *in;
int (*fn)();
{
    in->wi_yld = fn;
    return (wp_ahst(in->wi_impl, "env", "__ctb_capability_yield",
                    wr_sycb, -1) == WR_OK) ? 0 : -1;
}

/* wr_syld: enable (`ychn = 1`) or disable (`0`) yield-to-checkpoint mode. */
int wr_syld(in, ychn)
wr_inst_t *in;
int ychn;
{
    WR_wins *wi;
    wi = in->wi_impl;
    wi->wi_ychn = ychn;
    return 0;
}

/* wr_init: instantiate parsed module `m` into instance `in`. */
int wr_init(in, m)
wr_inst_t *in;
wr_mod_t *m;
{
    in->wi_mod = m;
    return (we_init(in->wi_impl, m->wm_impl) == WR_OK) ? 0 : -1;
}

/* wr_ifree: release instance linear memory, active frames, and tables. */
int wr_ifree(in)
wr_inst_t *in;
{
    we_free(in->wi_impl);
    return 0;
}

/* wr_fexp: look up export `name` of `kind` (`WR_KFUNC` or `WR_KGLOB`), or `-1`. */
int wr_fexp(m, name, kind)
wr_mod_t *m;
char *name;
int kind;
{
    int ek;
    ek = (kind == WR_KGLOB) ? WR_EGLB : WR_EFUNC;
    return wp_fexp(m->wm_impl, name, ek);
}

/*
 * wr_call: invoke exported 0-arg function `fidx` on `in`.
 * Returns `0` on completion (writing `*out_val`), `2` on `WR_EYLD` checkpoint
 * yield (when `wr_syld(in, 1)` is active), or `-1` on trap/error.
 */
int wr_call(in, fidx, out_val)
wr_inst_t *in;
int fidx;
int *out_val;
{
    wr_inst_t *saved;
    WR_val res[1];
    int err;
    wn_zero(res[0].vl_b, 16);
    res[0].vl_typ = WR_TI32;
    saved = g_wr_in;
    g_wr_in = in;
    err = we_call(in->wi_impl, fidx, C_NULL, 0, res, 1);
    g_wr_in = saved;
    if (err == WR_EYLD) return 2;
    if (out_val) *out_val = wn_g16(res[0].vl_b);
    return (err == WR_OK) ? 0 : -1;
}

/* wr_resm: resume an instance suspended on `WR_EYLD`. Returns `0`, `2`, or `-1`. */
int wr_resm(in, out_val)
wr_inst_t *in;
int *out_val;
{
    wr_inst_t *saved;
    WR_val res[1];
    int err;
    wn_zero(res[0].vl_b, 16);
    res[0].vl_typ = WR_TI32;
    saved = g_wr_in;
    g_wr_in = in;
    err = we_run(in->wi_impl, res, 1);
    g_wr_in = saved;
    if (err == WR_EYLD) return 2;
    if (out_val) *out_val = wn_g16(res[0].vl_b);
    return (err == WR_OK) ? 0 : -1;
}

/* wr_isav: serialize yielded instance `in` to `path` and detach memory shards. */
int wr_isav(in, path)
wr_inst_t *in;
char *path;
{
    return (we_isav(in->wi_impl, path) == WR_OK) ? 0 : -1;
}

/* wr_irst: restore yielded instance `in` for module `m` from `path`. */
int wr_irst(in, m, path)
wr_inst_t *in;
wr_mod_t *m;
char *path;
{
    in->wi_mod = m;
    return (we_ires(in->wi_impl, m->wm_impl, path) == WR_OK) ? 0 : -1;
}

/* wr_msz4: copy exact 32-bit byte size of linear memory into `out4`. */
int wr_msz4(in, out4)
wr_inst_t *in;
char *out4;
{
    WR_wins *wi;
    wi = in->wi_impl;
    wn_copy(out4, wi->wi_mem.vm_sz4, 4);
    return 0;
}

/* wr_msiz: return low 16/32 bits of linear memory byte size. */
int wr_msiz(in)
wr_inst_t *in;
{
    WR_wins *wi;
    wi = in->wi_impl;
    return wn_g16(wi->wi_mem.vm_sz4);
}

/* wr_mptr: return contiguous RAM pointer when unpaged, or `C_NULL` when paged. */
char *wr_mptr(in)
wr_inst_t *in;
{
    WR_wins *wi;
    wi = in->wi_impl;
    return wi->wi_mem.vm_pgd ? C_NULL : wi->wi_mem.vm_ram;
}

/* wr_mrd: read `len` bytes from linear memory at 32-bit `off4` into `dst`. */
int wr_mrd(in, off4, dst, len)
wr_inst_t *in;
char *off4;
char *dst;
int len;
{
    WR_wins *wi;
    wi = in->wi_impl;
    return vm_rd(&wi->wi_mem, off4, dst, len);
}

/* wr_mwr: write `len` bytes from `src` into linear memory at 32-bit `off4`. */
int wr_mwr(in, off4, src, len)
wr_inst_t *in;
char *off4;
char *src;
int len;
{
    WR_wins *wi;
    wi = in->wi_impl;
    return vm_wr(&wi->wi_mem, off4, src, len);
}

/* wr_mgr4: grow linear memory (in 64 KiB pages) to at least 32-bit `need4` bytes. */
int wr_mgr4(in, need4)
wr_inst_t *in;
char *need4;
{
    WR_wins *wi;
    char pad4[4];
    char sum4[4];
    char npg4[4];
    char dlt4[4];
    char old4[4];

    wi = in->wi_impl;
    if (wn_cmpu(need4, wi->wi_mem.vm_sz4, 4) <= 0) return 0;
    pad4[0] = 0377; pad4[1] = 0377; pad4[2] = 0; pad4[3] = 0;
    wn_add(sum4, need4, pad4, 4);
    if (wn_cmpu(sum4, need4, 4) < 0) return -1;
    wn_shru(npg4, sum4, 16, 4);
    if (wn_cmpu(npg4, wi->wi_mpgs, 4) <= 0) return 0;
    wn_sub(dlt4, npg4, wi->wi_mpgs, 4);
    return (we_mgr4(wi, dlt4, old4) == 0) ? 0 : -1;
}

/* wr_mgrow: convenience `int` wrapper around `wr_mgr4`. */
int wr_mgrow(in, need)
wr_inst_t *in;
int need;
{
    char n4[4];
    if (need < 0) return -1;
    wn_u32i(n4, need, 4);
    return wr_mgr4(in, n4);
}

/* wr_gg32: copy 4-byte LE i32 global `gidx` into `out4`. */
int wr_gg32(in, gidx, out4)
wr_inst_t *in;
int gidx;
char *out4;
{
    WR_wins *wi;
    wi = in->wi_impl;
    if (gidx < 0 || gidx >= wi->wi_nglb) {
        wn_zero(out4, 4);
        return 0;
    }
    wn_copy(out4, wi->wi_glb[gidx].gb_val, 4);
    return 0;
}

/* wr_gs32: write 4-byte LE i32 `in4` into global `gidx`. */
int wr_gs32(in, gidx, in4)
wr_inst_t *in;
int gidx;
char *in4;
{
    WR_wins *wi;
    wi = in->wi_impl;
    if (gidx < 0 || gidx >= wi->wi_nglb) return 0;
    wn_copy(wi->wi_glb[gidx].gb_val, in4, 4);
    return 0;
}

/* wr_gget: read i32 global `gidx` as native `int`. */
int wr_gget(in, gidx)
wr_inst_t *in;
int gidx;
{
    char b4[4];
    wr_gg32(in, gidx, b4);
    return wn_g16(b4);
}

/* wr_gset: write native `int val` into i32 global `gidx`. */
int wr_gset(in, gidx, val)
wr_inst_t *in;
int gidx;
int val;
{
    char b4[4];
    wn_s32i(b4, val, 4);
    return wr_gs32(in, gidx, b4);
}
