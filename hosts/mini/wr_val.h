#define WR_TI32 127
#define WR_TI64 126
#define WR_TV128 123
#define WR_OK 0
#define WR_EINV 1
#define WR_EOOM 2
#define WR_ETRAP 3
#define WR_ENF 4
#define WR_EYLD 7
#define WR_MXSTK 4096
#define WR_MXBLK 256
#define WR_MXRES 8
#define WR_val struct wr_val
#define WR_blk struct wr_blk
#define WR_frm struct wr_frm
#define WR_rdr struct wr_rdr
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
 * wr_val.h -- Core WebAssembly value, structured control-flow block, frame,
 * and `vmem_t`-backed reader definitions shared across all `wr_*.c` units.
 *
 * Kept intentionally compact so leaf instruction units (`wr_ops.c`, `wr_ext.c`,
 * `wr_simd.c`, `wr_sim2.c`) stay far below 1973/1974 Research UNIX V4 & V5
 * `/lib/c0`'s 200-entry `hshtab` symbol limit.
 */

struct wr_val {
    int vl_typ;
    char vl_b[16];
};

struct wr_blk {
    int bk_typ;
    int bk_sp;
    int bk_ari;
    int bk_ear;
    char bk_cof4[4];
};

struct wr_frm {
    int fr_fidx;
    char fr_pc4[4];
    int fr_bd;
    WR_val *fr_stk;
    int fr_sp;
    int fr_cstk;
    WR_val *fr_loc;
    int fr_nloc;
    int fr_cloc;
    WR_blk *fr_blk;
    int fr_cblk;
};

struct wr_rdr {
    vmem_t *rd_vm;
    char rd_pos4[4];
    char rd_end4[4];
};
