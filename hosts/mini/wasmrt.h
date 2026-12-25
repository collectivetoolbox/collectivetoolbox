#include "wr_val.h"
#define WR_ftyp struct wr_ftyp
#define WR_fdef struct wr_fdef
#define WR_exp struct wr_exp
#define WR_imp struct wr_imp
#define WR_glb struct wr_glb
#define WR_dseg struct wr_dseg
#define WR_eseg struct wr_eseg
#define WR_himp struct wr_himp
#define WR_wmod struct wr_wmod
#define WR_wins struct wr_wins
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
 * wasmrt.h -- Float-free, `vmem_t`-paged, explicit-stack `wasmrt` WebAssembly
 * module & instance structures (`wr_parse.c`, `wr_prs2.c`, `wr_init.c`,
 * `wr_ckpt.c`, `wr_exec.c`, `wr_xfc.c`, `wr_std.c`).
 * Requires `compat.h` and `vmem.h` included before `wasmrt.h`.
 */

/* Function signature from Section 1 (Type). */
struct wr_ftyp {
    char *ft_par;
    int ft_npar;
    char ft_res[WR_MXRES];
    int ft_nres;
};

/* Imported or defined function metadata. */
struct wr_fdef {
    char fd_cof4[4];
    char fd_cln4[4];
    int fd_tidx;
    char *fd_loc;
    int fd_nloc;
    int fd_imp;
};

/* Export entry from Section 7. */
struct wr_exp {
    char *ex_nam;
    int ex_knd;
    int ex_idx;
};

/* Import entry from Section 2. */
struct wr_imp {
    char *im_mod;
    char *im_nam;
    int im_knd;
    int im_idx;
};

/* Global variable definition / live instance slot. */
struct wr_glb {
    int gb_typ;
    int gb_mut;
    char gb_val[16];
};

/* Data segment metadata from Section 11 (`ds_dof4` / `ds_dln4` in `wm_vbyt`). */
struct wr_dseg {
    char ds_dof4[4];
    char ds_dln4[4];
    int ds_pas;
};

/* Element segment metadata from Section 9 (`es_pof4` in `wm_vbyt`). */
struct wr_eseg {
    char es_pof4[4];
    int es_cnt;
    int es_pas;
    int es_exp;
};

/* Host function import binding registered on an instance. */
struct wr_himp {
    char *hi_mod;
    char *hi_nam;
    int (*hi_fn)();
    int hi_tidx;
};

/* Parsed WebAssembly binary module backed by `vmem_t wm_vbyt`. */
struct wr_wmod {
    WR_ftyp *wm_typ;
    int wm_ntyp;

    WR_fdef *wm_fnc;
    int wm_nfnc;
    int wm_cfnc;
    int wm_nif;

    WR_exp *wm_exp;
    int wm_nexp;

    WR_imp *wm_imp;
    int wm_nimp;

    WR_glb *wm_glb;
    int wm_nglb;

    int wm_strt;
    int wm_hstr;

    char wm_min4[4];
    char wm_max4[4];
    int wm_hmax;
    int wm_tmin;
    int wm_tmax;
    int wm_htmx;

    WR_dseg *wm_dseg;
    int wm_ndseg;

    WR_eseg *wm_eseg;
    int wm_neseg;

    vmem_t wm_vbyt;
    int wm_ownv;
};

/* Live WebAssembly module instance with `vmem_t` linear memory and frame stack. */
struct wr_wins {
    WR_wmod *wi_wmod;
    vmem_t wi_mem;
    char wi_mpgs[4];
    WR_glb *wi_glb;
    int wi_nglb;
    WR_himp *wi_himp;
    int wi_nhim;
    int wi_chim;
    char *wi_ddrp;
    char *wi_edrp;
    int *wi_tbl;
    int wi_ntbl;
    WR_frm **wi_frm;
    int wi_nfrm;
    int wi_cfrm;
    int wi_ychn;
};
