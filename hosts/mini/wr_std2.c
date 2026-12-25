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
 * wr_std2.c -- Portable `wr_be.h` linear-memory and global-variable accessors
 * (`wr_msz4`..`wr_gset`) over `vmem_t`-paged `WR_wins`.
 */

int wr_msz4(in, out4)
wr_inst_t *in;
char *out4;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    wn_copy(out4, wi->wi_mem.vm_sz4, 4);
    return 0;
}

int wr_msiz(in)
wr_inst_t *in;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    return wn_g16(wi->wi_mem.vm_sz4);
}

char *wr_mptr(in)
wr_inst_t *in;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    return wi->wi_mem.vm_pgd ? C_NULL : wi->wi_mem.vm_ram;
}

int wr_mrd(in, off4, dst, len)
wr_inst_t *in;
char *off4;
char *dst;
int len;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    return vm_rd(&wi->wi_mem, off4, dst, len);
}

int wr_mwr(in, off4, src, len)
wr_inst_t *in;
char *off4;
char *src;
int len;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    return vm_wr(&wi->wi_mem, off4, src, len);
}

int wr_mgr4(in, need4)
wr_inst_t *in;
char *need4;
{
    struct wr_wins *wi;
    char pad4[4];
    char sum4[4];
    char npg4[4];

    wi = in->wi_impl;
    if (wn_cmpu(need4, wi->wi_mem.vm_sz4, 4) <= 0) return 0;
    pad4[0] = 0377; pad4[1] = 0377; pad4[2] = 0; pad4[3] = 0;
    wn_add(sum4, need4, pad4, 4);
    if (wn_cmpu(sum4, need4, 4) < 0) return -1;
    wn_shru(npg4, sum4, 16, 4);
    if (wn_cmpu(npg4, wi->wi_mpgs, 4) <= 0) return 0;
    wn_sub(pad4, npg4, wi->wi_mpgs, 4);
    return (we_mgr4(wi, pad4, sum4) == 0) ? 0 : -1;
}

int wr_mgrow(in, need)
wr_inst_t *in;
int need;
{
    char n4[4];
    if (need < 0) return -1;
    wn_u32i(n4, need, 4);
    return wr_mgr4(in, n4);
}

int wr_gg32(in, gidx, out4)
wr_inst_t *in;
int gidx;
char *out4;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    if (gidx < 0 || gidx >= wi->wi_nglb) {
        wn_zero(out4, 4);
        return 0;
    }
    wn_copy(out4, wi->wi_glb[gidx].gb_val, 4);
    return 0;
}

int wr_gs32(in, gidx, in4)
wr_inst_t *in;
int gidx;
char *in4;
{
    struct wr_wins *wi;
    wi = in->wi_impl;
    if (gidx < 0 || gidx >= wi->wi_nglb) return 0;
    wn_copy(wi->wi_glb[gidx].gb_val, in4, 4);
    return 0;
}

int wr_gget(in, gidx)
wr_inst_t *in;
int gidx;
{
    char b4[4];
    wr_gg32(in, gidx, b4);
    return wn_g16(b4);
}

int wr_gset(in, gidx, val)
wr_inst_t *in;
int gidx;
int val;
{
    char b4[4];
    wn_s32i(b4, val, 4);
    return wr_gs32(in, gidx, b4);
}
