#define DC_WASM_ASM_H 1
#define WA_MSYM 128
#define WA_MPAR 64
#define WA_MRES 8
#define asm_sig_t struct dc_asig
#define asm_glb_t struct dc_aglb
#define asm_dat_t struct dc_adat
#define asm_fnc_t struct dc_afnc
#define asm_mod_t struct dc_amod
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
 * wasm_asm.h -- Deterministic Dc-WASM -> WebAssembly binary (`.wasm`) assembler.
 *
 * Overview:
 *   Translates expanded or graph-referenced Dc-WASM token streams into standard
 *   WebAssembly v1 binary modules, enforcing the frozen `BootstrapKernelVersion::V1`
 *   `@deterministic()` instruction & value-type allowlist (integer + SIMD-integer
 *   + reference/bulk-memory only; zero floating-point, GC, or atomic opcodes).
 *
 *   Supported Dc-WASM document shapes (after optional leading `Dc 1965..1966`
 *   or `Dc 641` pin description and comments):
 *     1. `Dc 1927 Dc 559 [len]? <ktype> <vtype> (Dc 514 <key> Dc 312 <val> Dc 515)* Dc 560 Dc 1928`
 *     2. `[Dc 1927] Dc 260 Dc 262 Dc 280 ... Dc 261 [Dc 1928]` (exported as `"main"`)
 *     3. `Dc 1927 <wasm_instr>* Dc 1928` (exported as `"main"` `() -> ()`)
 *
 *   Host yield interception:
 *     Any routine named `"__ctb_capability_yield"` is replaced with Wasm import
 *     `env.__ctb_capability_yield` at function index `0` (shifting local function
 *     indices by `+1`) so guest yielding executes as a zero-overhead host hook.
 *
 * Requires `compat.h` and `dctf.h` included before `wasm_asm.h`.
 */

/* Function type signature (`(params) -> (results)`). */
struct dc_asig {
    char as_par[WA_MPAR];
    int as_npar;
    char as_res[WA_MRES];
    int as_nres;
};

/* Global definition (mutable numeric global or immutable data-offset global). */
struct dc_aglb {
    char ag_name[WA_MSYM];
    char ag_type;
    int ag_mut;
    int ag_isdo;
    char ag_off4[4];
    cp_t ag_mag;
    int ag_neg;
};

/* Active linear-memory data segment (`offset` stored as 4-byte LE u32). */
struct dc_adat {
    char ad_off4[4];
    char *ad_byt;
    int ad_len;
};

/* Routine definition parsed in Pass 1 and body-encoded in Pass 2. */
struct dc_afnc {
    char af_name[WA_MSYM];
    asm_sig_t af_esig;
    int af_hesg;
    char *af_loc;
    int af_nloc;
    int af_cloc;
    int af_tidx;
    int af_bs;
    int af_be;
    int af_yld;
};

/* Complete module intermediate table across Pass 1 and Pass 2. */
struct dc_amod {
    asm_sig_t *am_typ;
    int am_ntyp;
    int am_ctyp;
    asm_glb_t *am_glb;
    int am_nglb;
    int am_cglb;
    asm_dat_t *am_dat;
    int am_ndat;
    int am_cdat;
    char am_dcur[4];
    asm_fnc_t *am_fnc;
    int am_nfnc;
    int am_cfnc;
    int am_yfnc;
    int am_ytyp;
};

/*
 * Public API (7-char unique external names):
 *   wa_asmg(g, pin, src, slen, out, out_hyld, out_dend4, verb)
 *   wa_asm(src, slen, out, out_hyld, out_dend4, verb)
 */
extern int wa_asmg();
extern int wa_asm();
