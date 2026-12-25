#define WR_H 1
#define WR_VER_MAJ 1
#define WR_VER_MIN 0
#define WR_VER_PAT 0
#define WR_TI32 127
#define WR_TI64 126
#define WR_TV128 123
#define WR_SCUST 0
#define WR_STYPE 1
#define WR_SIMP 2
#define WR_SFUNC 3
#define WR_STBL 4
#define WR_SMEM 5
#define WR_SGLB 6
#define WR_SEXP 7
#define WR_SSTRT 8
#define WR_SELEM 9
#define WR_SCODE 10
#define WR_SDATA 11
#define WR_SDCNT 12
#define WR_EFUNC 0
#define WR_ETBL 1
#define WR_EMEM 2
#define WR_EGLB 3
#define WR_OK 0
#define WR_EINV 1
#define WR_EOOM 2
#define WR_ETRAP 3
#define WR_ENF 4
#define WR_ETYP 5
#define WR_EYLD 7
#define WR_MXLOC 4096
#define WR_MXSTK 4096
#define WR_MXBLK 256
#define WR_MXNAM 64
#define WR_MXRES 8
#define WR_val struct wr_val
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
#define WR_rdr struct wr_rdr
#define WR_frm struct wr_frm
#define WR_blk struct wr_blk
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
 * Pure pre-ANSI K&R C header for the float-free, paged, explicit-stack `wasmrt`
 * deterministic WebAssembly engine (`wr_num.c`, `wr_parse.c`, `wr_init.c`,
 * `wr_exec.c`, `wr_ops.c`, `wr_ext.c`, `wr_simd.c`, `wr_sim2.c`).
 * Requires `compat.h` and `vmem.h` included before `wasmrt.h`.
 *
 * Key Portability & Progressive-Enhancement Properties:
 *   1. Float-Free Determinism: Only `i32`, `i64`, `v128`, and `funcref` (`i32`
 *      table/func index, `-1` = null) exist; all floating-point, GC, atomic,
 *      and exception-handling encodings fail closed with `WR_EINV`.
 *   2. Paged Module & Linear Memory (`vmem_t`): Both the raw `.wasm` binary
 *      (`wm_vbyt`) and guest linear memory (`wi_mem`) live in `vmem_t` arenas
 *      (direct RAM pointers on 32/64-bit hosts; `512`-byte LRU cache over
 *      `512 KiB` disk shards on 16-bit PDP-11 UNIX V4/V5 or `--ram-kb`).
 *   3. Explicit Call-Frame Stack (`wi_frm`): Zero C-stack recursion on Wasm
 *      `call`, true `O(1)` frame reuse on `return_call` / `return_call_indirect`
 *      / `return_call_ref`, and full disk checkpoint/resume (`we_isav`/`we_ires`)
 *      across capability yields on 16-bit multi-pass UNIX V4/V5.
 */

/*
 * struct wr_val (WR_val):
 * Tagged Wasm runtime value (`vl_typ` in `{WR_TI32, WR_TI64, WR_TV128}`).
 * `vl_b` holds little-endian bytes (`4` for i32/ref, `8` for i64, `16` for v128).
 */
struct wr_val {
    int vl_typ;
    char vl_b[16];
};

/*
 * struct wr_ftyp (WR_ftyp):
 * Function signature from Section 1 (Type).
 */
struct wr_ftyp {
    char *ft_par;
    int ft_npar;
    char ft_res[WR_MXRES];
    int ft_nres;
};

/*
 * struct wr_fdef (WR_fdef):
 * Imported or defined function metadata.
 *   fd_cof4 - 32-bit byte offset of bytecode body in `mod->wm_vbyt`
 *   fd_cln4 - 32-bit byte length of bytecode body
 *   fd_tidx - index into `mod->wm_typ[]`
 *   fd_loc  - heap-allocated array of local value types (params + locals)
 *   fd_nloc - total local count
 *   fd_imp  - 1 for imported function, 0 for module-defined function
 */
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

/*
 * struct wr_wmod (WR_wmod):
 * Parsed WebAssembly binary module backed by `vmem_t wm_vbyt`.
 */
struct wr_wmod {
    WR_ftyp *wm_typ;
    int wm_ntyp;
    int wm_ctyp;

    WR_fdef *wm_fnc;
    int wm_nfnc;
    int wm_cfnc;
    int wm_nif;

    WR_exp *wm_exp;
    int wm_nexp;
    int wm_cexp;

    WR_imp *wm_imp;
    int wm_nimp;
    int wm_cimp;

    WR_glb *wm_glb;
    int wm_nglb;
    int wm_cglb;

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
    int wm_cdseg;

    WR_eseg *wm_eseg;
    int wm_neseg;
    int wm_ceseg;

    vmem_t wm_vbyt;
    int wm_ownv;
};

/*
 * struct wr_blk (WR_blk):
 * Structured control-flow block stack entry (`bk_cof4` = 32-bit offset in `wm_vbyt`).
 */
struct wr_blk {
    int bk_typ;
    int bk_sp;
    int bk_ari;
    int bk_ear;
    char bk_cof4[4];
};

/*
 * struct wr_frm (WR_frm):
 * Explicit call-stack activation frame (zero C-stack recursion; serializable).
 */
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

/*
 * struct wr_wins (WR_wins):
 * Live WebAssembly module instance with `vmem_t` linear memory and explicit
 * call stack (`wi_frm[0..wi_nfrm-1]`).
 */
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

/*
 * struct wr_rdr (WR_rdr):
 * Bounds-checked bytecode / section reader cursor over `vmem_t *rd_vm`.
 */
struct wr_rdr {
    vmem_t *rd_vm;
    char rd_pos4[4];
    char rd_end4[4];
};

extern int wn_zero();
extern int wn_copy();
extern int wn_s32i();
extern int wn_u32i();
extern int wn_g16();
extern int wn_fiti();
extern int wn_isneg();
extern int wn_ismin();
extern int wn_eqz();
extern int wn_eq();
extern int wn_ne();
extern int wn_cmpu();
extern int wn_cmps();
extern int wn_add();
extern int wn_sub();
extern int wn_neg();
extern int wn_and();
extern int wn_or();
extern int wn_xor();
extern int wn_mul();
extern int wn_shl();
extern int wn_shru();
extern int wn_shrs();
extern int wn_rotl();
extern int wn_rotr();
extern int wn_clz();
extern int wn_ctz();
extern int wn_popc();
extern int wn_exts();
extern int wn_extu();
extern int wn_drem();
extern int wn_divs();
extern int wn_rems();

extern int wp_eof();
extern int wp_rdu8();
extern int wp_ru32();
extern int wp_rulb();
extern int wp_rslb();
extern int wp_r32l();
extern int wp_r64l();
extern int wp_rv12();
extern int wp_skp();
extern int wp_skp4();
extern int wp_rmem();
extern int wp_rnam();
extern int wp_rvtp();
extern int wp_pelm();
extern int wp_pdat();
extern int wp_load();
extern int wp_ldfl();
extern int wp_free();
extern int wp_fexp();
extern int wp_ahst();

extern int wx_skip();
extern int wx_send();
extern int wx_snes();
extern int wx_btin();
extern int wx_xfc();

extern int wo_i32();
extern int wo_i64();
extern int wo_conv();

extern int ws_sat();
extern int ws_simd();
extern int ws_ext();

extern int we_push();
extern int we_pop();
extern int we_ea();
extern int we_mgr4();
extern int we_mgro();
extern int we_teq();
extern int we_fget();
extern int we_fput();
extern int we_init();
extern int we_free();
extern int we_call();
extern int we_run();
extern int we_isav();
extern int we_ires();
