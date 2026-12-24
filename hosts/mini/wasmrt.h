#define WR_H 1
#define WR_VER_MAJ 1
#define WR_VER_MIN 0
#define WR_VER_PAT 0
#define WR_TI32 127
#define WR_TI64 126
#define WR_TF32 125
#define WR_TF64 124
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
#define WR_STAG 13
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
#define WR_ETHRW 6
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
 * Pure pre-ANSI K&R C header for the unified wasmrt engine
 * (wr_num.c + wr_parse.c + wr_ext.c + wr_exec.c + wr_simd.c).
 * Requires compat.h to be included before this header.
 *
 * Uses dynamic heap-allocated arrays for module/instance tables so structs
 * stay small enough for 16-bit PDP-11 UNIX V4/V5 /bin/cc while supporting
 * full-size Collective Toolbox Dc modules on modern hosts.
 *
 * All Wasm scalar/SIMD values are stored as little-endian bytes in `v_b[16]`
 * so i32 (4 bytes), i64 (8 bytes), f32 (4 bytes), f64 (8 bytes), and v128
 * (16 bytes) preserve exact bit widths on both 16-bit and 64-bit targets.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wp_*  - wr_parse.c (binary reader, section parsers, module load/free)
 *   wn_*  - wr_num.c   (exact 32-bit/64-bit K&R integer arithmetic)
 *   wx_*  - wr_ext.c   (bytecode scanner helpers, 0xFC & 0xFE handlers)
 *   we_*  - wr_exec.c  (interpreter loop, instance init/free/call)
 *   ws_*  - wr_simd.c  (0xFD SIMD handlers)
 */

/*
 * struct wr_val (WR_val):
 * Tagged Wasm runtime value.
 *   vl_typ - WR_TI32 (127), WR_TI64 (126), WR_TF32 (125), WR_TF64 (124), WR_TV128 (123)
 *   vl_b   - little-endian raw bytes (4 for i32/f32, 8 for i64/f64, 16 for v128)
 */
struct wr_val {
    int vl_typ;
    char vl_b[16];
};

/*
 * struct wr_ftyp (WR_ftyp):
 * Function signature from section 1 (type section).
 *   ft_par  - heap-allocated array of parameter value types
 *   ft_npar - number of parameters
 *   ft_res  - result value types (max WR_MXRES)
 *   ft_nres - number of results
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
 *   fd_code - pointer into module binary bytes (C_NULL for imports)
 *   fd_clen - byte length of function body (excluding locals header)
 *   fd_tidx - index into module's wm_typ[] array
 *   fd_loc  - heap-allocated array of local value types (params + locals)
 *   fd_nloc - total local count
 */
struct wr_fdef {
    char *fd_code;
    int fd_clen;
    int fd_tidx;
    char *fd_loc;
    int fd_nloc;
};

/*
 * struct wr_exp (WR_exp):
 * Export entry from section 7.
 *   ex_nam - heap-allocated NUL-terminated export name
 *   ex_knd - WR_EFUNC (0), WR_ETBL (1), WR_EMEM (2), WR_EGLB (3)
 *   ex_idx - exported entity index
 */
struct wr_exp {
    char *ex_nam;
    int ex_knd;
    int ex_idx;
};

/*
 * struct wr_imp (WR_imp):
 * Import entry from section 2.
 *   im_mod - heap-allocated NUL-terminated module name
 *   im_nam - heap-allocated NUL-terminated import name
 *   im_knd - WR_EFUNC (0), WR_ETBL (1), WR_EMEM (2), WR_EGLB (3)
 *   im_idx - type index (for funcs) or descriptor index
 */
struct wr_imp {
    char *im_mod;
    char *im_nam;
    int im_knd;
    int im_idx;
};

/*
 * struct wr_glb (WR_glb):
 * Global variable definition / runtime slot.
 *   gb_typ - value type (WR_TI32..WR_TV128)
 *   gb_mut - 0 = immutable, 1 = mutable
 *   gb_val - little-endian 16-byte value payload
 */
struct wr_glb {
    int gb_typ;
    int gb_mut;
    char gb_val[16];
};

/*
 * struct wr_dseg (WR_dseg):
 * Data segment metadata from section 11.
 *   ds_dat  - pointer into module binary bytes
 *   ds_len  - byte length of payload
 *   ds_pas  - 1 if passive segment, 0 if active
 *   ds_drop - 1 if already dropped by memory.init/data.drop
 */
struct wr_dseg {
    char *ds_dat;
    int ds_len;
    int ds_pas;
    int ds_drop;
};

/*
 * struct wr_eseg (WR_eseg):
 * Element segment metadata from section 9.
 *   es_pay - pointer to element count LEB128 in module binary bytes
 *   es_cnt - number of elements
 *   es_pas - 1 if passive, 0 if active
 *   es_exp - 1 if elements are init expressions (vs func indices)
 */
struct wr_eseg {
    char *es_pay;
    int es_cnt;
    int es_pas;
    int es_exp;
};

/*
 * struct wr_himp (WR_himp):
 * Host function import binding registered on an instance.
 *   hi_mod  - heap-allocated NUL-terminated module name
 *   hi_nam  - heap-allocated NUL-terminated import name
 *   hi_fn   - C callback `int fn(inst, args, argc, res)`
 *   hi_tidx - optional type index (-1 if unchecked)
 */
struct wr_himp {
    char *hi_mod;
    char *hi_nam;
    int (*hi_fn)();
    int hi_tidx;
};

/*
 * struct wr_wmod (WR_wmod):
 * Parsed WebAssembly binary module (dynamic arrays allocated by wp_load).
 */
struct wr_wmod {
    WR_ftyp *wm_typ;
    int wm_ntyp;
    int wm_ctyp;

    WR_fdef *wm_fnc;
    int wm_nfnc;
    int wm_cfnc;
    int wm_nimpf;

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

    int wm_minp;
    int wm_tmin;

    WR_dseg *wm_dseg;
    int wm_ndseg;
    int wm_cdseg;

    WR_eseg *wm_eseg;
    int wm_neseg;
    int wm_ceseg;

    int *wm_tag;
    int wm_ntag;
    int wm_ctag;

    char *wm_byt;
    int wm_blen;
};

/*
 * struct wr_wins (WR_wins):
 * Live WebAssembly module instance.
 *   wi_mod  - owning WR_wmod*
 *   wi_mem  - heap-allocated linear memory buffer
 *   wi_msz  - current linear memory size in bytes (stored as 4-byte LEB/u32 via wi_msz4)
 *   wi_msz4 - exact 32-bit unsigned byte size of linear memory
 *   wi_glb  - mutable global slots (cloned from wm_glb at init)
 *   wi_nglb - count of globals in wi_glb
 *   wi_himp - registered host function imports
 *   wi_nhim - count of host imports
 *   wi_chim - capacity of wi_himp
 *   wi_ddrp - per-data-segment dropped flags
 *   wi_edrp - per-elem-segment dropped flags
 *   wi_tbl  - indirect call function-index table (-1 = null ref)
 *   wi_ntbl - number of entries in wi_tbl
 *   wi_ttag - thrown exception tag index (-1 = none)
 *   wi_tval - thrown exception payload values
 *   wi_ntvl - number of thrown values
 */
struct wr_wins {
    WR_wmod *wi_mod;
    char *wi_mem;
    int wi_msz;
    char wi_msz4[4];
    WR_glb *wi_glb;
    int wi_nglb;
    WR_himp *wi_himp;
    int wi_nhim;
    int wi_chim;
    char *wi_ddrp;
    char *wi_edrp;
    int *wi_tbl;
    int wi_ntbl;
    int wi_ttag;
    WR_val wi_tval[WR_MXRES];
    int wi_ntvl;
};

/*
 * struct wr_rdr (WR_rdr):
 * Bounds-checked bytecode / binary section reader cursor.
 *   rd_p   - current read pointer
 *   rd_end - one-past-end pointer
 */
struct wr_rdr {
    char *rd_p;
    char *rd_end;
};

/*
 * struct wr_blk (WR_blk):
 * Structured control-flow block stack entry.
 *   bk_typ - opcode (002 block, 003 loop, 004 if, 006 try, 031 catch_all)
 *   bk_sp  - operand stack depth upon entering block
 *   bk_ari - branch arity (params for loop, results for block/if/try)
 *   bk_ear - end arity (results produced when exiting at end)
 *   bk_cnt - bytecode continuation pointer
 */
struct wr_blk {
    int bk_typ;
    int bk_sp;
    int bk_ari;
    int bk_ear;
    char *bk_cnt;
};

/*
 * struct wr_frm (WR_frm):
 * Per-invocation execution frame (heap-allocated & pooled to avoid stack overflow).
 *   fr_stk  - operand stack array (dynamically sized to WR_MXSTK)
 *   fr_sp   - current operand stack pointer
 *   fr_loc  - local variable array (dynamically sized to fn->fd_nloc)
 *   fr_nloc - number of locals in fr_loc
 *   fr_blk  - control-flow block stack (dynamically sized to WR_MXBLK)
 */
struct wr_frm {
    WR_val *fr_stk;
    int fr_sp;
    int fr_cstk;
    WR_val *fr_loc;
    int fr_nloc;
    int fr_cloc;
    WR_blk *fr_blk;
    int fr_cblk;
};

/* wr_num.c: exact 32-bit (n=4) and 64-bit (n=8) K&R integer arithmetic */
extern int wn_zero();
extern int wn_copy();
extern int wn_s32i();
extern int wn_u32i();
extern int wn_g16();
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

/* wr_parse.c: binary reader, section parsers, module load/free, exports */
extern int wp_rdu8();
extern int wp_rulb();
extern int wp_rslb();
extern int wp_r32l();
extern int wp_r64l();
extern int wp_rf32();
extern int wp_rf64();
extern int wp_rv12();
extern int wp_rbyt();
extern int wp_rnam();
extern int wp_rvtp();
extern int wp_ptyp();
extern int wp_pimp();
extern int wp_pfnc();
extern int wp_pexp();
extern int wp_pglb();
extern int wp_pmem();
extern int wp_ptbl();
extern int wp_pelm();
extern int wp_pstr();
extern int wp_ptag();
extern int wp_pcod();
extern int wp_pdat();
extern int wp_load();
extern int wp_free();
extern int wp_fexp();
extern int wp_ahst();

/* wr_ext.c: bytecode scanner helpers, 0xFC & 0xFE handlers */
extern int wx_skip();
extern int wx_send();
extern int wx_snes();
extern int wx_scth();
extern int wx_btin();
extern int wx_xfc();
extern int wx_xfe();

/* wr_exec.c: interpreter loop and instance lifecycle */
extern int we_init();
extern int we_free();
extern int we_call();
extern int we_exec();

/* wr_simd.c: 0xFD SIMD handlers */
extern int ws_simd();
