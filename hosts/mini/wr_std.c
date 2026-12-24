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

/*
 * Modern C adapter connecting the portable wr_be.h backend interface to the
 * full wasmrt engine (wr_parse.c + wr_exec.c + wr_ext.c + wr_simd.c).
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wr_mnew  - allocate empty wr_mod_t wrapping wasm_module
 *   wr_mdel  - free wr_mod_t and inner wasm_module
 *   wr_load  - parse binary Wasm buffer into wr_mod_t
 *   wr_inew  - allocate empty wr_inst_t wrapping wasm_instance
 *   wr_idel  - free wr_inst_t and inner wasm_instance
 *   wr_ayld  - register env.__ctb_capability_yield callback
 *   wr_init  - instantiate wr_mod_t into wr_inst_t
 *   wr_ifree - release instance linear memory and file descriptors
 *   wr_fexp  - find exported function/global index by name
 *   wr_call  - invoke exported 0-arg function and capture i32 return value
 *   wr_msiz  - return current linear memory size in bytes
 *   wr_mptr  - return base pointer to linear memory
 *   wr_mgrow - grow linear memory to at least `need` bytes
 *   wr_gget  - read i32 global by index
 *   wr_gset  - write i32 global by index
 */

/* Currently active wr_inst_t while executing wasm_instance_call() (used by wr_std_yield). */
static wr_inst_t *g_wr_inst = C_NULL;

/*
 * wr_std_yield: wasmrt host-function trampoline wired to
 * `env.__ctb_capability_yield`. Forwards control to `g_wr_inst->wi_yld`.
 */
static wasm_val wr_std_yield(inst, args, argc)
wasm_instance *inst;
wasm_val *args;
int argc;
{
    wasm_val r; /* dummy i32 return value (yield returns ()) */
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

/* wr_mnew: allocate an opaque wr_mod_t and its backing wasm_module. */
wr_mod_t *wr_mnew()
{
    char *c_calloc();
    wr_mod_t *m; /* allocated wrapper handle */
    m = (wr_mod_t *)calloc(1, sizeof(wr_mod_t));
    if (!m) return C_NULL;
    m->wm_impl = (char *)calloc(1, sizeof(wasm_module));
    if (!m->wm_impl) {
        free(m);
        return C_NULL;
    }
    return m;
}

/* wr_mdel: free a wr_mod_t and its backing wasm_module. */
int wr_mdel(m)
wr_mod_t *m;
{
    if (!m) return 0;
    free(m->wm_impl);
    free(m);
    return 0;
}

/* wr_load: parse `bytes[0..len-1]` as a binary Wasm module into `m`. */
int wr_load(m, bytes, len)
wr_mod_t *m;
char *bytes;
int len;
{
    wasm_err err; /* parse status code */
    err = wasm_module_load((wasm_module *)m->wm_impl,
                           (const uint8_t *)bytes, (size_t)len);
    return (err == wasm_ok) ? 0 : -1;
}

/* wr_inew: allocate an opaque wr_inst_t and its backing wasm_instance. */
wr_inst_t *wr_inew()
{
    char *c_calloc();
    wr_inst_t *in; /* allocated wrapper handle */
    in = (wr_inst_t *)calloc(1, sizeof(wr_inst_t));
    if (!in) return C_NULL;
    in->wi_impl = (char *)calloc(1, sizeof(wasm_instance));
    if (!in->wi_impl) {
        free(in);
        return C_NULL;
    }
    return in;
}

/* wr_idel: free a wr_inst_t and its backing wasm_instance. */
int wr_idel(in)
wr_inst_t *in;
{
    if (!in) return 0;
    free(in->wi_impl);
    free(in);
    return 0;
}

/* wr_ayld: register yield callback `fn(wr_inst_t*)` for env.__ctb_capability_yield. */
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

/* wr_init: instantiate parsed module `m` into instance `in`. */
int wr_init(in, m)
wr_inst_t *in;
wr_mod_t *m;
{
    wasm_err err; /* instantiation status code */
    in->wi_mod = m;
    err = wasm_instance_init((wasm_instance *)in->wi_impl,
                             (wasm_module *)m->wm_impl);
    return (err == wasm_ok) ? 0 : -1;
}

/* wr_ifree: release instance linear memory and open WASI file descriptors. */
int wr_ifree(in)
wr_inst_t *in;
{
    wasm_instance_free((wasm_instance *)in->wi_impl);
    return 0;
}

/* wr_fexp: look up export `name` of `kind` (WR_KFUNC or WR_KGLOB), returning index or -1. */
int wr_fexp(m, name, kind)
wr_mod_t *m;
char *name;
int kind;
{
    extern_kind ek; /* mapped wasmrt extern kind */
    ek = (kind == WR_KGLOB) ? ext_global : ext_func;
    return wasm_find_export((wasm_module *)m->wm_impl, name, ek);
}

/* wr_call: invoke exported 0-arg function `fidx` on `in`, storing i32 result in `*out_val`. */
int wr_call(in, fidx, out_val)
wr_inst_t *in;
int fidx;
int *out_val;
{
    wr_inst_t *saved; /* previous g_wr_inst restored on return */
    wasm_val res[1];  /* result slot for 0-arg call */
    wasm_err err;     /* execution status code */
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

/* wr_msiz: return current linear memory size of `in` in bytes. */
int wr_msiz(in)
wr_inst_t *in;
{
    wasm_instance *wi; /* inner wasmrt instance */
    wi = (wasm_instance *)in->wi_impl;
    return (int)wi->mem.size;
}

/* wr_mptr: return base pointer to linear memory of `in`. */
char *wr_mptr(in)
wr_inst_t *in;
{
    wasm_instance *wi; /* inner wasmrt instance */
    wi = (wasm_instance *)in->wi_impl;
    return (char *)wi->mem.data;
}

/* wr_mgrow: grow linear memory of `in` (in 64 KB pages) to hold at least `need` bytes. */
int wr_mgrow(in, need)
wr_inst_t *in;
int need;
{
    char *c_mset();
    wasm_instance *wi;   /* inner wasmrt instance */
    size_t pages;        /* required Wasm 64 KB page count */
    size_t new_size;     /* new linear memory byte size */
    unsigned char *nd;   /* reallocated memory buffer */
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

/* wr_gget: read i32 global at index `gidx` (returns 0 if gidx < 0). */
int wr_gget(in, gidx)
wr_inst_t *in;
int gidx;
{
    wasm_instance *wi; /* inner wasmrt instance */
    if (gidx < 0) return 0;
    wi = (wasm_instance *)in->wi_impl;
    return (int)wi->globals[gidx].val.i32;
}

/* wr_gset: write i32 `val` into global at index `gidx` (no-op if gidx < 0). */
int wr_gset(in, gidx, val)
wr_inst_t *in;
int gidx;
int val;
{
    wasm_instance *wi; /* inner wasmrt instance */
    if (gidx < 0) return 0;
    wi = (wasm_instance *)in->wi_impl;
    wi->globals[gidx].val.i32 = (int32_t)val;
    return 0;
}
