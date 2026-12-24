#define DC_WR_BE_H 1
#define WR_KFUNC 0
#define WR_KGLOB 3
#define WR_MEM_BASE 256
#define wr_mod_t struct dc_wmod
#define wr_inst_t struct dc_wins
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
 * Minimal portable K&R C backend interface for host.c.
 *
 * Link one of:
 *   - wr_std.c + wr_parse.c + wr_exec.c + wr_simd.c  (modern GCC, full Wasm)
 *   - wr_v5.c                                         (1974 UNIX V4/V5 K&R C)
 *
 * Pure pre-ANSI K&R C (requires compat.h included first).
 * All pointer-returning functions are noted for function-scope declaration on V4:
 *   wr_mod_t *wr_mnew();
 *   wr_inst_t *wr_inew();
 *   char *wr_mptr();
 */

struct dc_wmod {
    char *wm_impl;
};

struct dc_wins {
    char *wi_impl;
    wr_mod_t *wi_mod;
    int (*wi_yld)();
};

extern int wr_mdel();
extern int wr_load();
extern int wr_idel();
extern int wr_init();
extern int wr_ifree();
extern int wr_ayld();
extern int wr_fexp();
extern int wr_call();
extern int wr_msiz();
extern int wr_mgrow();
extern int wr_gget();
extern int wr_gset();
