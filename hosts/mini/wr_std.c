#include "wasmrt.h"
#include <stdlib.h>
#include <string.h>
#include "compat.h"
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

/* Modern C adapter connecting wr_be.h to the full wasmrt engine. */

static wr_inst_t *g_wr_inst = C_NULL;

static wasm_val wr_std_yield(inst, args, argc)
wasm_instance *inst;
wasm_val *args;
int argc;
{
    wasm_val r;
    (void)inst;
    (void)args;
    (void)argc;
    r.type = val_i32;
    r.val.i32 = 0;
    if (g_wr_inst && g_wr_inst->wi_yld) {
        g_wr_inst->wi_yld(g_wr_inst);
    }
    return r;
}

wr_mod_t *wr_mnew()
{
    char *c_calloc();
    wr_mod_t *m;
    m = (wr_mod_t *)calloc(1, sizeof(wr_mod_t));
    if (!m) return C_NULL;
    m->wm_impl = (char *)calloc(1, sizeof(wasm_module));
    if (!m->wm_impl) {
        free(m);
        return C_NULL;
    }
    return m;
}

int wr_mdel(m)
wr_mod_t *m;
{
    if (!m) return 0;
    free(m->wm_impl);
    free(m);
    return 0;
}

int wr_load(m, bytes, len)
wr_mod_t *m;
char *bytes;
int len;
{
    wasm_err err;
    err = wasm_module_load((wasm_module *)m->wm_impl,
                           (const uint8_t *)bytes, (size_t)len);
    return (err == wasm_ok) ? 0 : -1;
}

wr_inst_t *wr_inew()
{
    char *c_calloc();
    wr_inst_t *in;
    in = (wr_inst_t *)calloc(1, sizeof(wr_inst_t));
    if (!in) return C_NULL;
    in->wi_impl = (char *)calloc(1, sizeof(wasm_instance));
    if (!in->wi_impl) {
        free(in);
        return C_NULL;
    }
    return in;
}

int wr_idel(in)
wr_inst_t *in;
{
    if (!in) return 0;
    free(in->wi_impl);
    free(in);
    return 0;
}

int wr_ayld(in, fn)
wr_inst_t *in;
int (*fn)();
{
    in->wi_yld = fn;
    wasm_instance_add_host((wasm_instance *)in->wi_impl,
                           "env", "__ctb_capability_yield",
                           wr_std_yield, -1);
    return 0;
}

int wr_init(in, m)
wr_inst_t *in;
wr_mod_t *m;
{
    wasm_err err;
    in->wi_mod = m;
    err = wasm_instance_init((wasm_instance *)in->wi_impl,
                             (wasm_module *)m->wm_impl);
    return (err == wasm_ok) ? 0 : -1;
}

int wr_ifree(in)
wr_inst_t *in;
{
    wasm_instance_free((wasm_instance *)in->wi_impl);
    return 0;
}

int wr_fexp(m, name, kind)
wr_mod_t *m;
char *name;
int kind;
{
    extern_kind ek;
    ek = (kind == WR_KGLOB) ? ext_global : ext_func;
    return wasm_find_export((wasm_module *)m->wm_impl, name, ek);
}

int wr_call(in, fidx, out_val)
wr_inst_t *in;
int fidx;
int *out_val;
{
    wr_inst_t *saved;
    wasm_val res[1];
    wasm_err err;
    res[0].type = val_i32;
    res[0].val.i32 = 0;
    saved = g_wr_inst;
    g_wr_inst = in;
    err = wasm_instance_call((wasm_instance *)in->wi_impl,
                             fidx, C_NULL, 0, res, 1);
    g_wr_inst = saved;
    if (out_val) *out_val = res[0].val.i32;
    return (err == wasm_ok) ? 0 : -1;
}

int wr_msiz(in)
wr_inst_t *in;
{
    wasm_instance *wi;
    wi = (wasm_instance *)in->wi_impl;
    return (int)wi->mem.size;
}

char *wr_mptr(in)
wr_inst_t *in;
{
    wasm_instance *wi;
    wi = (wasm_instance *)in->wi_impl;
    return (char *)wi->mem.data;
}

int wr_mgrow(in, need)
wr_inst_t *in;
int need;
{
    char *c_mset();
    wasm_instance *wi;
    size_t pages;
    size_t new_size;
    unsigned char *nd;
    wi = (wasm_instance *)in->wi_impl;
    if ((size_t)need <= wi->mem.size) return 0;
    pages = ((size_t)need + WASM_PAGE_SIZE - 1) / WASM_PAGE_SIZE;
    new_size = pages * WASM_PAGE_SIZE;
    if (new_size > WASM_MAX_MEMORY) return -1;
    nd = (unsigned char *)realloc(wi->mem.data, new_size);
    if (!nd) return -1;
    memset(nd + wi->mem.size, 0, new_size - wi->mem.size);
    wi->mem.data = nd;
    wi->mem.size = new_size;
    wi->mem.capacity = new_size;
    return 0;
}

int wr_gget(in, gidx)
wr_inst_t *in;
int gidx;
{
    wasm_instance *wi;
    if (gidx < 0) return 0;
    wi = (wasm_instance *)in->wi_impl;
    return (int)wi->globals[gidx].val.i32;
}

int wr_gset(in, gidx, val)
wr_inst_t *in;
int gidx;
int val;
{
    wasm_instance *wi;
    if (gidx < 0) return 0;
    wi = (wasm_instance *)in->wi_impl;
    wi->globals[gidx].val.i32 = (int32_t)val;
    return 0;
}
