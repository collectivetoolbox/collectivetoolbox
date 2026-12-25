#include "compat.h"
#include "vmem.h"
#include "wr_val.h"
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
 * wr_stk.c -- Shared WebAssembly frame operand-stack and structured block-stack
 * helpers (`we_push`, `we_pop`, `we_bgro`).
 */

/* we_push: push `struct wr_val *v` onto frame `f`'s operand stack. */
int we_push(f, v)
struct wr_frm *f;
struct wr_val *v;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    struct wr_val *nbuf;
    if (f->fr_sp >= f->fr_cstk) {
        if (f->fr_cstk >= 4096) return WR_EOOM;
        ncap = f->fr_cstk ? (f->fr_cstk * 2) : 16;
        if (ncap > 4096) ncap = 4096;
        nbuf = c_calloc(ncap, sizeof *nbuf);
        if (!nbuf) return WR_EOOM;
        if (f->fr_sp > 0) {
            c_mcpy(nbuf, f->fr_stk, f->fr_sp * (sizeof *nbuf));
            c_free(f->fr_stk);
        }
        f->fr_stk = nbuf;
        f->fr_cstk = ncap;
    }
    c_mcpy(&f->fr_stk[f->fr_sp], v, sizeof *v);
    f->fr_sp++;
    return WR_OK;
}

/* we_pop: pop top `struct wr_val` from frame `f`'s operand stack into `*out`. */
int we_pop(f, out)
struct wr_frm *f;
struct wr_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

/* we_bgro: grow `f->fr_blk` so block index `bd` is valid. */
int we_bgro(f, bd)
struct wr_frm *f;
int bd;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    struct wr_blk *nbuf;
    if (bd < f->fr_cblk) return WR_OK;
    if (bd >= 256) return WR_EOOM;
    ncap = f->fr_cblk ? (f->fr_cblk * 2) : 8;
    while (ncap <= bd) ncap = ncap * 2;
    nbuf = c_calloc(ncap, sizeof *nbuf);
    if (!nbuf) return WR_EOOM;
    if (f->fr_cblk > 0) {
        c_mcpy(nbuf, f->fr_blk, f->fr_cblk * (sizeof *nbuf));
        c_free(f->fr_blk);
    }
    f->fr_blk = nbuf;
    f->fr_cblk = ncap;
    return WR_OK;
}
