#include "compat.h"
#include "vmem.h"
#include "wr_val.h"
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
 * wr_std.c -- Portable `wr_be.h` backend lifecycle, call, yield, and
 * checkpoint/resume adapter (`wr_mnew`..`wr_irst`).
 */

wr_inst_t *g_wr_in;

int wr_sycb(inst, args, argc, results, res_c)
struct wr_wins *inst;
struct wr_val *args;
int argc;
struct wr_val *results;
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

wr_mod_t *wr_mnew()
{
    char *c_calloc();
    wr_mod_t *m;
    struct wr_wmod *wm;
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

int wr_load(m, bytes, len)
wr_mod_t *m;
char *bytes;
int len;
{
    return (wp_load(m->wm_impl, bytes, len) == WR_OK) ? 0 : -1;
}

int wr_ldfl(m, path)
wr_mod_t *m;
char *path;
{
    return (wp_ldfl(m->wm_impl, path) == WR_OK) ? 0 : -1;
}

wr_inst_t *wr_inew()
{
    char *c_calloc();
    wr_inst_t *in;
    struct wr_wins *wi;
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

int wr_idel(in)
wr_inst_t *in;
{
    if (!in) return 0;
    if (in->wi_impl) c_free(in->wi_impl);
    c_free(in);
    return 0;
}

int wr_ayld(in, fn)
wr_inst_t *in;
int (*fn)();
{
    in->wi_yld = fn;
    return (wp_ahst(in->wi_impl, "env", "__ctb_capability_yield",
                    wr_sycb, -1) == WR_OK) ? 0 : -1;
}

int wr_syld(in, ychn)
wr_inst_t *in;
int ychn;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    wi->wi_ychn = ychn;
    return 0;
}

int wr_init(in, m)
wr_inst_t *in;
wr_mod_t *m;
{
    struct wr_wins *wi;
    int err;
    in->wi_mod = m;
    wi = in->wi_impl;
    err = we_pini(wi, m->wm_impl);
    if (err == WR_OK && wi->wi_nfrm > 0) {
        err = we_run(wi, C_NULL, 0);
    }
    return (err == WR_OK) ? 0 : -1;
}

int wr_ifree(in)
wr_inst_t *in;
{
    we_free(in->wi_impl);
    return 0;
}

int wr_fexp(m, name, kind)
wr_mod_t *m;
char *name;
int kind;
{
    return wp_fexp(m->wm_impl, name, (kind == WR_KGLOB) ? 3 : 0);
}

int wr_call(in, fidx, out_val)
wr_inst_t *in;
int fidx;
int *out_val;
{
    wr_inst_t *saved;
    struct wr_val res[1];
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

int wr_resm(in, out_val)
wr_inst_t *in;
int *out_val;
{
    wr_inst_t *saved;
    struct wr_val res[1];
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

int wr_isav(in, path)
wr_inst_t *in;
char *path;
{
    return (we_isav(in->wi_impl, path) == WR_OK) ? 0 : -1;
}

int wr_irst(in, m, path)
wr_inst_t *in;
wr_mod_t *m;
char *path;
{
    in->wi_mod = m;
    return (we_ires(in->wi_impl, m->wm_impl, path) == WR_OK) ? 0 : -1;
}
