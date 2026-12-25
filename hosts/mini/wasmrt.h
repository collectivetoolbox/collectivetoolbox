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
 * wasmrt.h -- Float-free, `vmem_t`-paged, explicit-stack `wasmrt` WebAssembly
 * module & instance structures.
 * Requires `compat.h` and `vmem.h` included before `wasmrt.h`.
 */

/* Function signature from Section 1 (Type; max 8 results). */
struct wr_ftyp {
    char *ft_par;
    int ft_npar;
    char ft_res[8];
    int ft_nres;
};

/* Imported or defined function metadata (`fidx < wm_nif` = imported). */
struct wr_fdef {
    char fd_cof4[4];
    char fd_cln4[4];
    int fd_tidx;
    char *fd_loc;
    int fd_nloc;
};

/* Import / export / host-binding symbol entry. */
struct wr_sym {
    char *sy_mod;
    char *sy_nam;
    int sy_knd;
    int sy_idx;
    int (*sy_fn)();
};

/* Global variable definition / live instance slot. */
struct wr_glb {
    int gb_typ;
    int gb_mut;
    char gb_val[16];
};

/* Data / element segment metadata (`sg_off4` in `wm_vbyt`). */
struct wr_seg {
    char sg_off4[4];
    char sg_len4[4];
    int sg_cnt;
    int sg_pas;
    int sg_exp;
};

/* Parsed WebAssembly binary module backed by `vmem_t wm_vbyt`. */
struct wr_wmod {
    struct wr_ftyp *wm_typ;
    int wm_ntyp;

    struct wr_fdef *wm_fnc;
    int wm_nfnc;
    int wm_cfnc;
    int wm_nif;

    struct wr_sym *wm_exp;
    int wm_nexp;

    struct wr_sym *wm_imp;
    int wm_nimp;

    struct wr_glb *wm_glb;
    int wm_nglb;

    int wm_strt; /* -1 when absent */

    char wm_min4[4];
    char wm_max4[4]; /* -1 when absent (wm_max4[3] & 0200) */
    int wm_tmin;
    int wm_tmax; /* -1 when absent */

    struct wr_seg *wm_dseg;
    int wm_ndseg;

    struct wr_seg *wm_eseg;
    int wm_neseg;

    vmem_t wm_vbyt;
};

/* Live WebAssembly module instance with `vmem_t` linear memory and frame stack. */
struct wr_wins {
    struct wr_wmod *wi_wmod;
    vmem_t wi_mem;
    char wi_mpgs[4];
    struct wr_glb *wi_glb;
    int wi_nglb;
    struct wr_sym *wi_himp;
    int wi_nhim;
    char *wi_ddrp;
    char *wi_edrp;
    int *wi_tbl;
    int wi_ntbl;
    struct wr_frm **wi_frm;
    int wi_nfrm;
    int wi_cfrm;
    int wi_ychn;
};
