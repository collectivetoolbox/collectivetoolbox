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

/*
 * struct dc_wmod (wr_mod_t): opaque handle to a parsed/loaded Wasm module.
 *   wm_impl - backend-specific module state (wasm_module* or struct wv_mod*)
 */
struct dc_wmod {
    char *wm_impl;
};

/*
 * struct dc_wins (wr_inst_t): opaque handle to an instantiated Wasm module.
 *   wi_impl - backend-specific instance state (wasm_instance* or struct wv_ins*)
 *   wi_mod  - owning wr_mod_t*
 *   wi_yld  - host callback invoked on `env.__ctb_capability_yield`
 */
struct dc_wins {
    char *wi_impl;
    wr_mod_t *wi_mod;
    int (*wi_yld)();
};

/*
 * Backend API (7-char PDP-11 /bin/ld unique names):
 *   wr_mnew()  - allocate empty wr_mod_t
 *   wr_mdel()  - free wr_mod_t
 *   wr_load()  - parse binary Wasm bytes in RAM into wr_mod_t (0=ok, -1=err)
 *   wr_ldfl()  - stream-parse binary Wasm file on disk into wr_mod_t
 *   wr_inew()  - allocate empty wr_inst_t
 *   wr_idel()  - free wr_inst_t
 *   wr_init()  - instantiate wr_mod_t into wr_inst_t (0=ok, -1=err)
 *   wr_ifree() - release instance linear memory / resources
 *   wr_ayld()  - register yield callback `fn(wr_inst_t*)`
 *   wr_syld()  - enable/disable checkpoint-on-yield mode (`ychn = 1` on V4/V5)
 *   wr_fexp()  - find export index by (name, WR_KFUNC|WR_KGLOB), or -1
 *   wr_call()  - call exported 0-arg function (0=ok, 2=yielded, -1=err)
 *   wr_resm()  - resume yielded instance (0=ok, 2=yielded, -1=err)
 *   wr_isav()  - serialize yielded instance state & detach memory shards
 *   wr_irst()  - restore yielded instance state & re-attach memory shards
 *   wr_msiz()  - current linear memory size (low 16/32 bits)
 *   wr_msz4()  - write exact 4-byte LE u32 linear memory size into `out4`
 *   wr_mptr()  - RAM base pointer when unpaged (or C_NULL when disk-paged)
 *   wr_mrd()   - read `len` bytes from linear memory at 32-bit `off4`
 *   wr_mwr()   - write `len` bytes into linear memory at 32-bit `off4`
 *   wr_mgrow() - grow linear memory to at least `need` (`int`) bytes
 *   wr_mgr4()  - grow linear memory to at least 32-bit `need4` bytes
 *   wr_gget()  - read i32 global (native int)
 *   wr_gset()  - write i32 global (native int)
 *   wr_gg32()  - read exact 4-byte LE i32 global into `out4`
 *   wr_gs32()  - write exact 4-byte LE i32 global from `in4`
 */
extern int wr_mdel();
extern int wr_load();
extern int wr_ldfl();
extern int wr_idel();
extern int wr_init();
extern int wr_ifree();
extern int wr_ayld();
extern int wr_syld();
extern int wr_fexp();
extern int wr_call();
extern int wr_resm();
extern int wr_isav();
extern int wr_irst();
extern int wr_msiz();
extern int wr_msz4();
extern int wr_mrd();
extern int wr_mwr();
extern int wr_mgrow();
extern int wr_mgr4();
extern int wr_gget();
extern int wr_gset();
extern int wr_gg32();
extern int wr_gs32();
