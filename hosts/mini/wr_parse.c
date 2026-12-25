#include "compat.h"
#include "vmem.h"
#include "wasmrt.h"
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
 * wr_parse.c -- Float-free, `vmem_t`-backed WebAssembly binary section decoder
 * and module loader (`wp_load` from RAM, `wp_ldfl` streaming from disk).
 *
 * All bytecode and section reads stream through `WR_rdr` over `mod->wm_vbyt`,
 * enabling 16-bit UNIX V4/V5 to parse and execute 300+ KiB `.wasm` compiler
 * modules without holding the `.wasm` binary in PDP-11 RAM.
 */

/* wp_eof: return `1` if reader `r` has reached or passed `r->rd_end4`. */
int wp_eof(r)
WR_rdr *r;
{
    return (wn_cmpu(r->rd_pos4, r->rd_end4, 4) >= 0) ? 1 : 0;
}

/* wp_rdu8: read one unsigned byte (0..255) from `r` into `*out`. */
int wp_rdu8(r, out)
WR_rdr *r;
int *out;
{
    char ch;
    char one4[4];
    if (wn_cmpu(r->rd_pos4, r->rd_end4, 4) >= 0) return -1;
    if (!r->rd_vm->vm_pgd) {
        *out = r->rd_vm->vm_ram[wn_g16(r->rd_pos4)] & 0377;
    } else {
        if (vm_rd(r->rd_vm, r->rd_pos4, &ch, 1) != 0) return -1;
        *out = ch & 0377;
    }
    if ((r->rd_pos4[0] & 0377) != 0377) {
        r->rd_pos4[0] = (r->rd_pos4[0] + 1) & 0377;
    } else {
        one4[0] = 1;
        one4[1] = 0;
        one4[2] = 0;
        one4[3] = 0;
        wn_add(r->rd_pos4, r->rd_pos4, one4, 4);
    }
    return 0;
}

/* wp_skp4: advance `r->rd_pos4` by 32-bit `len4` (bounds-checked in 64 bits). */
int wp_skp4(r, len4)
WR_rdr *r;
char *len4;
{
    char p8[8];
    char l8[8];
    char s8[8];
    char e8[8];
    wn_zero(p8, 8);
    wn_zero(l8, 8);
    wn_zero(e8, 8);
    wn_copy(p8, r->rd_pos4, 4);
    wn_copy(l8, len4, 4);
    wn_copy(e8, r->rd_end4, 4);
    wn_add(s8, p8, l8, 8);
    if (wn_cmpu(s8, e8, 8) > 0) return -1;
    wn_copy(r->rd_pos4, s8, 4);
    return 0;
}

/* wp_skp: advance `r` by non-negative native `int n` bytes. */
int wp_skp(r, n)
WR_rdr *r;
int n;
{
    char n4[4];
    if (n < 0) return -1;
    wn_u32i(n4, n, 4);
    return wp_skp4(r, n4);
}

/*
 * wp_ru32: decode 1..5 byte unsigned LEB128 from `r` into 4-byte `out4`,
 * rejecting >5-byte encodings and bits 32..34 overflow.
 */
int wp_ru32(r, out4)
WR_rdr *r;
char *out4;
{
    char tmp[4];
    char part[4];
    int shift;
    int cnt;
    int b;
    int lo;
    int bp;
    int bt;

    if (wp_rdu8(r, &b) != 0) return -1;
    if ((b & 0200) == 0) {
        out4[0] = b;
        out4[1] = 0;
        out4[2] = 0;
        out4[3] = 0;
        return 0;
    }
    wn_zero(tmp, 4);
    tmp[0] = b & 0177;
    shift = 7;
    cnt = 1;
    do {
        if (cnt >= 5) return -1;
        if (wp_rdu8(r, &b) != 0) return -1;
        lo = b & 0177;
        if (cnt == 4 && (lo & 0160) != 0) return -1;
        wn_zero(part, 4);
        bp = shift >> 3;
        bt = shift & 7;
        part[bp] = (lo << bt) & 0377;
        if (bp + 1 < 4 && bt > 1) {
            part[bp + 1] = (lo >> (8 - bt)) & 0377;
        }
        wn_or(tmp, tmp, part, 4);
        shift = shift + 7;
        cnt++;
    } while (b & 0200);
    return wn_copy(out4, tmp, 4);
}

/* wp_rulb: decode unsigned LEB128 from `r` into validated native `int *out`. */
int wp_rulb(r, out)
WR_rdr *r;
int *out;
{
    char u4[4];
    if (wp_ru32(r, u4) != 0) return -1;
    if (!wn_fiti(u4, out)) return -1;
    return 0;
}

/*
 * wp_r32l: decode 1..5 byte signed LEB128 from `r` into exact 4-byte `out4`.
 */
int wp_r32l(r, out4)
WR_rdr *r;
char *out4;
{
    char tmp[4];
    char part[4];
    int shift;
    int cnt;
    int b;
    int i;
    int bp;
    int bt;
    int lo;
    int sbit;

    if (wp_rdu8(r, &b) != 0) return -1;
    if ((b & 0200) == 0) {
        sbit = (b & 0100) ? 0377 : 0;
        out4[0] = (b | (sbit & 0200)) & 0377;
        out4[1] = sbit;
        out4[2] = sbit;
        out4[3] = sbit;
        return 0;
    }
    wn_zero(tmp, 4);
    tmp[0] = b & 0177;
    shift = 7;
    cnt = 1;
    do {
        if (cnt >= 5) return -1;
        if (wp_rdu8(r, &b) != 0) return -1;
        lo = b & 0177;
        if (cnt == 4) {
            sbit = (lo & 010) ? 0160 : 0;
            if ((lo & 0160) != sbit) return -1;
        }
        wn_zero(part, 4);
        bp = shift >> 3;
        bt = shift & 7;
        part[bp] = (lo << bt) & 0377;
        if (bp + 1 < 4 && bt > 1) {
            part[bp + 1] = (lo >> (8 - bt)) & 0377;
        }
        wn_or(tmp, tmp, part, 4);
        shift = shift + 7;
        cnt++;
    } while (b & 0200);
    if (shift < 32 && (b & 0100)) {
        bp = shift >> 3;
        bt = shift & 7;
        tmp[bp] = (tmp[bp] | (0377 << bt)) & 0377;
        for (i = bp + 1; i < 4; i++) tmp[i] = 0377;
    }
    return wn_copy(out4, tmp, 4);
}

/* wp_rslb: decode signed LEB128 into native `int *out` (checking 16-bit fit). */
int wp_rslb(r, out)
WR_rdr *r;
int *out;
{
    char s4[4];
    int sz;
    int fill;
    if (wp_r32l(r, s4) != 0) return -1;
    sz = sizeof sz;
    if (sz < 4) {
        fill = (s4[1] & 0200) ? 0377 : 0;
        if ((s4[2] & 0377) != fill || (s4[3] & 0377) != fill) return -1;
    }
    *out = wn_g16(s4);
    return 0;
}

/*
 * wp_r64l: decode 1..10 byte signed LEB128 from `r` into exact 8-byte `out8`.
 */
int wp_r64l(r, out8)
WR_rdr *r;
char *out8;
{
    char tmp[8];
    char part[8];
    int shift;
    int cnt;
    int b;
    int i;
    int bp;
    int bt;
    int lo;
    int sbit;

    wn_zero(tmp, 8);
    shift = 0;
    cnt = 0;
    do {
        if (cnt >= 10) return -1;
        if (wp_rdu8(r, &b) != 0) return -1;
        lo = b & 0177;
        if (cnt == 9) {
            sbit = (lo & 1) ? 0176 : 0;
            if ((lo & 0176) != sbit) return -1;
        }
        wn_zero(part, 8);
        bp = shift >> 3;
        bt = shift & 7;
        part[bp] = (lo << bt) & 0377;
        if (bp + 1 < 8 && bt > 1) {
            part[bp + 1] = (lo >> (8 - bt)) & 0377;
        }
        wn_or(tmp, tmp, part, 8);
        shift = shift + 7;
        cnt++;
    } while (b & 0200);
    if (shift < 64 && (b & 0100)) {
        bp = shift >> 3;
        bt = shift & 7;
        tmp[bp] = (tmp[bp] | (0377 << bt)) & 0377;
        for (i = bp + 1; i < 8; i++) tmp[i] = 0377;
    }
    return wn_copy(out8, tmp, 8);
}

/* wp_rv12: read 16 raw SIMD v128 bytes from `r` into `out16`. */
int wp_rv12(r, out16)
WR_rdr *r;
char *out16;
{
    int i;
    int b;
    for (i = 0; i < 16; i++) {
        if (wp_rdu8(r, &b) != 0) return -1;
        out16[i] = b & 0377;
    }
    return 0;
}

/*
 * wp_rmem: decode Wasm `memarg` (`align[|0x40] [memidx] offset_u32`) from `r`.
 * Requires `memidx == 0` and stores 4-byte LE `offset` into `out_off4`.
 */
int wp_rmem(r, out_al, out_off4)
WR_rdr *r;
int *out_al;
char *out_off4;
{
    int al;
    int mi;
    if (wp_rulb(r, &al) != 0) return -1;
    if (al & 0100) {
        if (wp_rulb(r, &mi) != 0 || mi != 0) return -1;
        al = al & 077;
    }
    if (wp_ru32(r, out_off4) != 0) return -1;
    if (out_al) *out_al = al;
    return 0;
}

/* wp_rnam: read length-prefixed UTF-8 name into a newly allocated string. */
int wp_rnam(r, out)
WR_rdr *r;
char **out;
{
    char *c_alloc();
    int len;
    int i;
    int b;
    char *buf;
    if (wp_rulb(r, &len) != 0 || len < 0) return -1;
    buf = c_alloc(len + 1);
    if (!buf) return -1;
    for (i = 0; i < len; i++) {
        if (wp_rdu8(r, &b) != 0) {
            c_free(buf);
            return -1;
        }
        buf[i] = b & 0377;
    }
    buf[len] = 0;
    *out = buf;
    return 0;
}

/*
 * wp_rvtp: read one deterministic Wasm value-type byte (`i32`, `i64`, `v128`,
 * or `funcref`/`externref` -> `WR_TI32`). Rejects `f32`/`f64` (`0175`/`0174`)!
 */
int wp_rvtp(r, out)
WR_rdr *r;
int *out;
{
    int b;
    if (wp_rdu8(r, &b) != 0) return -1;
    if (b == WR_TI32 || b == WR_TI64 || b == WR_TV128) {
        *out = b;
        return 0;
    }
    if (b == 0160 || b == 0157) {
        *out = WR_TI32;
        return 0;
    }
    return -1;
}

/* wp_ptyp: parse Section 1 (function signatures) into `mod->wm_typ`. */
int wp_ptyp(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    char *c_alloc();
    int count;
    int i;
    int j;
    int tag;
    int pc;
    int rc;
    int vt;
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (count > 0) {
        mod->wm_typ = c_calloc(count, sizeof *mod->wm_typ);
        if (!mod->wm_typ) return WR_EOOM;
    }
    mod->wm_ntyp = count;
    mod->wm_ctyp = count;
    for (i = 0; i < count; i++) {
        if (wp_rdu8(r, &tag) != 0 || tag != 0140) return WR_EINV;
        if (wp_rulb(r, &pc) != 0) return WR_EINV;
        mod->wm_typ[i].ft_npar = pc;
        if (pc > 0) {
            mod->wm_typ[i].ft_par = c_alloc(pc);
            if (!mod->wm_typ[i].ft_par) return WR_EOOM;
        }
        for (j = 0; j < pc; j++) {
            if (wp_rvtp(r, &vt) != 0) return WR_EINV;
            mod->wm_typ[i].ft_par[j] = vt;
        }
        if (wp_rulb(r, &rc) != 0 || rc > WR_MXRES) return WR_EINV;
        mod->wm_typ[i].ft_nres = rc;
        for (j = 0; j < rc; j++) {
            if (wp_rvtp(r, &vt) != 0) return WR_EINV;
            mod->wm_typ[i].ft_res[j] = vt;
        }
    }
    return WR_OK;
}

/* wp_grwf: ensure `mod->wm_fnc` has capacity for at least `need` entries. */
int wp_grwf(mod, need)
WR_wmod *mod;
int need;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_fdef *nbuf;
    if (need <= mod->wm_cfnc) return WR_OK;
    ncap = mod->wm_cfnc ? (mod->wm_cfnc * 2) : 16;
    while (ncap < need) ncap = ncap * 2;
    nbuf = c_calloc(ncap, sizeof *nbuf);
    if (!nbuf) return WR_EOOM;
    if (mod->wm_nfnc > 0) {
        c_mcpy(nbuf, mod->wm_fnc, mod->wm_nfnc * (sizeof *nbuf));
        c_free(mod->wm_fnc);
    }
    mod->wm_fnc = nbuf;
    mod->wm_cfnc = ncap;
    return WR_OK;
}

/* wp_pimp: parse Section 2 (imports) and allocate imported function slots. */
int wp_pimp(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count;
    int i;
    int kind;
    int idx;
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (count > 0) {
        mod->wm_imp = c_calloc(count, sizeof *mod->wm_imp);
        if (!mod->wm_imp) return WR_EOOM;
    }
    mod->wm_nimp = count;
    mod->wm_cimp = count;
    for (i = 0; i < count; i++) {
        if (wp_rnam(r, &mod->wm_imp[i].im_mod) != 0) return WR_EINV;
        if (wp_rnam(r, &mod->wm_imp[i].im_nam) != 0) return WR_EINV;
        if (wp_rdu8(r, &kind) != 0 || kind != WR_EFUNC) return WR_EINV;
        mod->wm_imp[i].im_knd = kind;
        if (wp_rulb(r, &idx) != 0 || idx < 0 || idx >= mod->wm_ntyp) {
            return WR_EINV;
        }
        mod->wm_imp[i].im_idx = idx;
        if (wp_grwf(mod, mod->wm_nfnc + 1) != WR_OK) return WR_EOOM;
        mod->wm_fnc[mod->wm_nif].fd_tidx = idx;
        mod->wm_fnc[mod->wm_nif].fd_imp = 1;
        mod->wm_nif++;
        mod->wm_nfnc++;
    }
    return WR_OK;
}

/* wp_pfnc: parse Section 3 (defined function type indices). */
int wp_pfnc(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int count;
    int i;
    int tidx;
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (wp_grwf(mod, mod->wm_nif + count) != WR_OK) return WR_EOOM;
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &tidx) != 0 || tidx < 0 || tidx >= mod->wm_ntyp) {
            return WR_EINV;
        }
        mod->wm_fnc[mod->wm_nif + i].fd_tidx = tidx;
        mod->wm_fnc[mod->wm_nif + i].fd_imp = 0;
    }
    mod->wm_nfnc = mod->wm_nif + count;
    return WR_OK;
}

/* wp_pexp: parse Section 7 (exports). */
int wp_pexp(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count;
    int i;
    int kind;
    int idx;
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (count > 0) {
        mod->wm_exp = c_calloc(count, sizeof *mod->wm_exp);
        if (!mod->wm_exp) return WR_EOOM;
    }
    mod->wm_nexp = count;
    mod->wm_cexp = count;
    for (i = 0; i < count; i++) {
        if (wp_rnam(r, &mod->wm_exp[i].ex_nam) != 0) return WR_EINV;
        if (wp_rdu8(r, &kind) != 0) return WR_EINV;
        mod->wm_exp[i].ex_knd = kind;
        if (wp_rulb(r, &idx) != 0) return WR_EINV;
        mod->wm_exp[i].ex_idx = idx;
    }
    return WR_OK;
}

/* wp_pglb: parse Section 6 (globals; rejects float initializers). */
int wp_pglb(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count;
    int i;
    int vt;
    int mut;
    int op;
    int sub;
    int idx;
    int endb;
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (count > 0) {
        mod->wm_glb = c_calloc(count, sizeof *mod->wm_glb);
        if (!mod->wm_glb) return WR_EOOM;
    }
    mod->wm_nglb = count;
    mod->wm_cglb = count;
    for (i = 0; i < count; i++) {
        if (wp_rvtp(r, &vt) != 0) return WR_EINV;
        mod->wm_glb[i].gb_typ = vt;
        if (wp_rdu8(r, &mut) != 0 || (mut != 0 && mut != 1)) return WR_EINV;
        mod->wm_glb[i].gb_mut = mut;
        if (wp_rdu8(r, &op) != 0) return WR_EINV;
        if (op == 0101) {
            if (wp_r32l(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0102) {
            if (wp_r64l(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0320) {
            if (wp_rdu8(r, &sub) != 0) return WR_EINV;
            wn_s32i(mod->wm_glb[i].gb_val, -1, 4);
        } else if (op == 0322) {
            if (wp_rulb(r, &idx) != 0) return WR_EINV;
            wn_s32i(mod->wm_glb[i].gb_val, idx, 4);
        } else if (op == 043) {
            if (wp_rulb(r, &idx) != 0 || idx < 0 || idx >= i) return WR_EINV;
            wn_copy(mod->wm_glb[i].gb_val, mod->wm_glb[idx].gb_val, 16);
        } else if (op == 0375) {
            if (wp_rulb(r, &sub) != 0 || sub != 014) return WR_EINV;
            if (wp_rv12(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else {
            return WR_EINV;
        }
        if (wp_rdu8(r, &endb) != 0 || endb != 013) return WR_EINV;
    }
    return WR_OK;
}

/* wp_pmem: parse Section 5 (linear memory min/max page limits). */
int wp_pmem(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int count;
    int i;
    int flags;
    char min4[4];
    char max4[4];
    char lim4[4];

    if (wp_rulb(r, &count) != 0 || count > 1) return WR_EINV;
    lim4[0] = 0;
    lim4[1] = 0;
    lim4[2] = 1;
    lim4[3] = 0; /* 65536 pages max in wasm32 */
    for (i = 0; i < count; i++) {
        if (wp_rdu8(r, &flags) != 0 || (flags & ~1) != 0) return WR_EINV;
        if (wp_ru32(r, min4) != 0 || wn_cmpu(min4, lim4, 4) > 0) return WR_EINV;
        wn_copy(mod->wm_min4, min4, 4);
        if (flags & 1) {
            if (wp_ru32(r, max4) != 0 ||
                wn_cmpu(max4, lim4, 4) > 0 ||
                wn_cmpu(max4, min4, 4) < 0) return WR_EINV;
            wn_copy(mod->wm_max4, max4, 4);
            mod->wm_hmax = 1;
        }
    }
    return WR_OK;
}

/* wp_ptbl: parse Section 4 (indirect call table min/max limits). */
int wp_ptbl(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int count;
    int i;
    int rt;
    int flags;
    int minl;
    int maxl;
    if (wp_rulb(r, &count) != 0 || count > 1) return WR_EINV;
    for (i = 0; i < count; i++) {
        if (wp_rdu8(r, &rt) != 0 || (rt != 0160 && rt != 0157)) return WR_EINV;
        if (wp_rdu8(r, &flags) != 0 || (flags & ~1) != 0) return WR_EINV;
        if (wp_rulb(r, &minl) != 0) return WR_EINV;
        mod->wm_tmin = minl;
        if (flags & 1) {
            if (wp_rulb(r, &maxl) != 0 || maxl < minl) return WR_EINV;
            mod->wm_tmax = maxl;
            mod->wm_htmx = 1;
        }
    }
    return WR_OK;
}

/* wp_pelm: parse Section 9 (element segments; populates table when `inst != C_NULL`). */
int wp_pelm(inst, mod, r)
WR_wins *inst;
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count;
    int i;
    int j;
    int flags;
    int active;
    int hastbl;
    int useexp;
    int tidx;
    int off;
    int op;
    int gi;
    int endb;
    int tbyte;
    int nelm;
    int fidx;
    int fi;
    int ht;
    int ti;

    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (!inst && mod && count > 0) {
        mod->wm_eseg = c_calloc(count, sizeof *mod->wm_eseg);
        if (!mod->wm_eseg) return WR_EOOM;
        mod->wm_neseg = count;
        mod->wm_ceseg = count;
    }
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &flags) != 0 || flags > 7) return WR_EINV;
        active = !(flags & 1);
        hastbl = active && (flags & 2);
        useexp = (flags & 4) != 0;
        tidx = 0;
        if (hastbl && wp_rulb(r, &tidx) != 0) return WR_EINV;
        off = 0;
        if (active) {
            if (wp_rdu8(r, &op) != 0) return WR_EINV;
            if (op == 0101) {
                if (wp_rslb(r, &off) != 0) return WR_EINV;
            } else if (op == 043) {
                if (wp_rulb(r, &gi) != 0) return WR_EINV;
                if (inst && gi >= 0 && gi < inst->wi_nglb) {
                    if (!wn_fiti(inst->wi_glb[gi].gb_val, &off)) return WR_ETRAP;
                }
            } else {
                return WR_EINV;
            }
            if (wp_rdu8(r, &endb) != 0 || endb != 013) return WR_EINV;
        }
        if (flags != 0 && flags != 4) {
            if (wp_rdu8(r, &tbyte) != 0) return WR_EINV;
        }
        if (!inst && mod && i < mod->wm_ceseg) {
            wn_copy(mod->wm_eseg[i].es_pof4, r->rd_pos4, 4);
            mod->wm_eseg[i].es_pas = !active;
            mod->wm_eseg[i].es_exp = useexp;
        }
        if (wp_rulb(r, &nelm) != 0) return WR_EINV;
        if (!inst && mod && i < mod->wm_ceseg) {
            mod->wm_eseg[i].es_cnt = nelm;
        }
        if (active && inst) {
            if (tidx != 0 || off < 0 || off + nelm > inst->wi_ntbl) {
                return WR_ETRAP;
            }
        }
        for (j = 0; j < nelm; j++) {
            fidx = -1;
            if (useexp) {
                if (wp_rdu8(r, &op) != 0) return WR_EINV;
                if (op == 0322) {
                    if (wp_rulb(r, &fi) != 0) return WR_EINV;
                    fidx = fi;
                } else if (op == 0320) {
                    if (wp_rdu8(r, &ht) != 0) return WR_EINV;
                } else {
                    return WR_EINV;
                }
                if (wp_rdu8(r, &endb) != 0 || endb != 013) return WR_EINV;
            } else {
                if (wp_rulb(r, &fi) != 0) return WR_EINV;
                fidx = fi;
            }
            if (active && inst && tidx == 0) {
                ti = off + j;
                inst->wi_tbl[ti] = fidx;
            }
        }
        if ((flags & 3) == 3 && inst && inst->wi_edrp && i < mod->wm_neseg) {
            inst->wi_edrp[i] = 1; /* declarative elem segment starts dropped */
        }
    }
    return WR_OK;
}

/* wp_pstr: parse Section 8 (start function index). */
int wp_pstr(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int idx;
    if (wp_rulb(r, &idx) != 0 || idx < 0 || idx >= mod->wm_nfnc) return WR_EINV;
    mod->wm_strt = idx;
    mod->wm_hstr = 1;
    return WR_OK;
}

/* wp_pcod: parse Section 10 (locals and 32-bit function body offsets in `wm_vbyt`). */
int wp_pcod(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_alloc();
    int count;
    int i;
    int ldcnt;
    int fi;
    int lc;
    int tot;
    int j;
    int k;
    int n;
    int vt;
    char bsz4[4];
    char bst4[4];
    char bend[4];
    char psav[4];
    char hsz4[4];
    WR_ftyp *ft;

    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (mod->wm_nif + count != mod->wm_nfnc) return WR_EINV;
    for (i = 0; i < count; i++) {
        if (wp_ru32(r, bsz4) != 0) return WR_EINV;
        wn_copy(bst4, r->rd_pos4, 4);
        wn_add(bend, bst4, bsz4, 4);
        if (wn_cmpu(bend, bst4, 4) < 0 ||
            wn_cmpu(bend, r->rd_end4, 4) > 0) return WR_EINV;
        if (wp_rulb(r, &ldcnt) != 0) return WR_EINV;
        fi = mod->wm_nif + i;
        ft = &mod->wm_typ[mod->wm_fnc[fi].fd_tidx];
        wn_copy(psav, r->rd_pos4, 4);
        tot = ft->ft_npar;
        for (j = 0; j < ldcnt; j++) {
            if (wp_rulb(r, &n) != 0 || wp_rvtp(r, &vt) != 0) return WR_EINV;
            if (n < 0 || tot + n < tot || tot + n > WR_MXLOC) return WR_EINV;
            tot = tot + n;
        }
        if (tot > 0) {
            mod->wm_fnc[fi].fd_loc = c_alloc(tot);
            if (!mod->wm_fnc[fi].fd_loc) return WR_EOOM;
        }
        lc = 0;
        for (k = 0; k < ft->ft_npar; k++) {
            mod->wm_fnc[fi].fd_loc[lc++] = ft->ft_par[k];
        }
        wn_copy(r->rd_pos4, psav, 4);
        for (j = 0; j < ldcnt; j++) {
            if (wp_rulb(r, &n) != 0 || wp_rvtp(r, &vt) != 0) return WR_EINV;
            for (k = 0; k < n; k++) {
                mod->wm_fnc[fi].fd_loc[lc++] = vt;
            }
        }
        mod->wm_fnc[fi].fd_nloc = lc;
        wn_copy(mod->wm_fnc[fi].fd_cof4, r->rd_pos4, 4);
        wn_sub(hsz4, r->rd_pos4, bst4, 4);
        if (wn_cmpu(bsz4, hsz4, 4) < 0) return WR_EINV;
        wn_sub(mod->wm_fnc[fi].fd_cln4, bsz4, hsz4, 4);
        wn_copy(r->rd_pos4, bend, 4);
    }
    return WR_OK;
}

/* wp_pdat: parse Section 11 (data segments; copies via `vm_copy` when `inst != C_NULL`). */
int wp_pdat(inst, mod, r)
WR_wins *inst;
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count;
    int i;
    int flags;
    int passive;
    int mi;
    int op;
    int gi;
    int endb;
    char off4[4];
    char dlen4[4];
    char dof4[4];
    char o8[8];
    char l8[8];
    char e8[8];
    char m8[8];

    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (!inst && count > 0) {
        mod->wm_dseg = c_calloc(count, sizeof *mod->wm_dseg);
        if (!mod->wm_dseg) return WR_EOOM;
        mod->wm_ndseg = count;
        mod->wm_cdseg = count;
    }
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &flags) != 0 || flags > 2) return WR_EINV;
        passive = (flags == 1);
        if (flags == 2) {
            if (wp_rulb(r, &mi) != 0 || mi != 0) return WR_EINV;
        }
        wn_zero(off4, 4);
        if (!passive) {
            if (wp_rdu8(r, &op) != 0) return WR_EINV;
            if (op == 0101) {
                if (wp_r32l(r, off4) != 0) return WR_EINV;
            } else if (op == 043) {
                if (wp_rulb(r, &gi) != 0) return WR_EINV;
                if (inst && gi >= 0 && gi < inst->wi_nglb) {
                    wn_copy(off4, inst->wi_glb[gi].gb_val, 4);
                }
            } else {
                return WR_EINV;
            }
            if (wp_rdu8(r, &endb) != 0 || endb != 013) return WR_EINV;
        }
        if (wp_ru32(r, dlen4) != 0) return WR_EINV;
        wn_copy(dof4, r->rd_pos4, 4);
        if (wp_skp4(r, dlen4) != 0) return WR_EINV;
        if (!inst) {
            wn_copy(mod->wm_dseg[i].ds_dof4, dof4, 4);
            wn_copy(mod->wm_dseg[i].ds_dln4, dlen4, 4);
            mod->wm_dseg[i].ds_pas = passive;
        } else if (!passive) {
            wn_zero(o8, 8); wn_copy(o8, off4, 4);
            wn_zero(l8, 8); wn_copy(l8, dlen4, 4);
            wn_zero(m8, 8); wn_copy(m8, inst->wi_mem.vm_sz4, 4);
            wn_add(e8, o8, l8, 8);
            if (wn_cmpu(e8, m8, 8) > 0) return WR_ETRAP;
            if (!wn_eqz(dlen4, 4)) {
                if (vm_copy(&inst->wi_mem, off4, &mod->wm_vbyt, dof4, dlen4) != 0) {
                    return WR_EOOM;
                }
            }
        }
    }
    return WR_OK;
}

/* wp_pmod: validate Wasm magic/version and parse sections from `mod->wm_vbyt`. */
int wp_pmod(mod)
WR_wmod *mod;
{
    WR_rdr r;
    WR_rdr sr;
    char hdr[8];
    char z4[4];
    char min8[4];
    char slen4[4];
    char send4[4];
    int id;
    int dcnt;
    int err;

    wn_zero(z4, 4);
    wn_u32i(min8, 8, 4);
    if (wn_cmpu(mod->wm_vbyt.vm_sz4, min8, 4) < 0) return WR_EINV;
    if (vm_rd(&mod->wm_vbyt, z4, hdr, 8) != 0) return WR_EINV;
    if ((hdr[0] & 0377) != 0 || (hdr[1] & 0377) != 0141 ||
        (hdr[2] & 0377) != 0163 || (hdr[3] & 0377) != 0155 ||
        (hdr[4] & 0377) != 1 || hdr[5] != 0 || hdr[6] != 0 || hdr[7] != 0) {
        return WR_EINV;
    }

    r.rd_vm = &mod->wm_vbyt;
    wn_copy(r.rd_pos4, min8, 4);
    wn_copy(r.rd_end4, mod->wm_vbyt.vm_sz4, 4);

    while (!wp_eof(&r)) {
        if (wp_rdu8(&r, &id) != 0 || wp_ru32(&r, slen4) != 0) return WR_EINV;
        wn_copy(sr.rd_pos4, r.rd_pos4, 4);
        if (wp_skp4(&r, slen4) != 0) return WR_EINV;
        wn_copy(send4, r.rd_pos4, 4);
        sr.rd_vm = &mod->wm_vbyt;
        wn_copy(sr.rd_end4, send4, 4);

        err = WR_OK;
        if (id == WR_SCUST) {
            /* Custom section ignored per Wasm spec */
        } else if (id == WR_STYPE) err = wp_ptyp(mod, &sr);
        else if (id == WR_SIMP) err = wp_pimp(mod, &sr);
        else if (id == WR_SFUNC) err = wp_pfnc(mod, &sr);
        else if (id == WR_STBL) err = wp_ptbl(mod, &sr);
        else if (id == WR_SMEM) err = wp_pmem(mod, &sr);
        else if (id == WR_SGLB) err = wp_pglb(mod, &sr);
        else if (id == WR_SEXP) err = wp_pexp(mod, &sr);
        else if (id == WR_SSTRT) err = wp_pstr(mod, &sr);
        else if (id == WR_SELEM) err = wp_pelm(C_NULL, mod, &sr);
        else if (id == WR_SCODE) err = wp_pcod(mod, &sr);
        else if (id == WR_SDATA) err = wp_pdat(C_NULL, mod, &sr);
        else if (id == WR_SDCNT) {
            if (wp_rulb(&sr, &dcnt) != 0 || !wp_eof(&sr)) err = WR_EINV;
        } else {
            err = WR_EINV;
        }
        if (err != WR_OK) return err;
        if (id != WR_SCUST && !wp_eof(&sr)) return WR_EINV;
    }
    return WR_OK;
}

/* wp_load: load binary Wasm buffer `bytes[0..len-1]` into `mod`. */
int wp_load(mod, bytes, len)
WR_wmod *mod;
char *bytes;
int len;
{
    char *c_mset();
    char len4[4];
    char z4[4];
    int err;

    c_mset(mod, 0, sizeof *mod);
    mod->wm_strt = -1;
    if (len < 8) return WR_EINV;
    vm_init(&mod->wm_vbyt);
    mod->wm_ownv = 1;
    wn_u32i(len4, len, 4);
    wn_zero(z4, 4);
    if (vm_grow(&mod->wm_vbyt, len4) != 0 ||
        vm_wr(&mod->wm_vbyt, z4, bytes, len) != 0) {
        vm_free(&mod->wm_vbyt);
        return WR_EOOM;
    }
    err = wp_pmod(mod);
    if (err != WR_OK) wp_free(mod);
    return err;
}

/*
 * wp_ldfl: stream-load a `.wasm` file from `path` in 512-byte chunks into
 * `mod->wm_vbyt` (O(1) transient RAM even for 400+ KiB compiler binaries!).
 */
int wp_ldfl(mod, path)
WR_wmod *mod;
char *path;
{
    C_FILE *c_open();
    char *c_mset();
    C_FILE *fp;
    char buf[512];
    char pos4[4];
    char npos[4];
    char nr4[4];
    int nr;
    int err;

    fp = c_open(path, "rb");
    if (!fp) return WR_EINV;
    c_mset(mod, 0, sizeof *mod);
    mod->wm_strt = -1;
    vm_init(&mod->wm_vbyt);
    mod->wm_ownv = 1;
    wn_zero(pos4, 4);
    for (;;) {
        nr = c_read(fp, buf, 512);
        if (nr < 0) {
            c_close(fp);
            vm_free(&mod->wm_vbyt);
            return WR_EINV;
        }
        if (nr == 0) break;
        wn_u32i(nr4, nr, 4);
        wn_add(npos, pos4, nr4, 4);
        if (vm_grow(&mod->wm_vbyt, npos) != 0 ||
            vm_wr(&mod->wm_vbyt, pos4, buf, nr) != 0) {
            c_close(fp);
            vm_free(&mod->wm_vbyt);
            return WR_EOOM;
        }
        wn_copy(pos4, npos, 4);
    }
    c_close(fp);
    err = wp_pmod(mod);
    if (err != WR_OK) wp_free(mod);
    return err;
}

/* wp_free: release all heap arrays and `wm_vbyt` arena owned by `mod`. */
int wp_free(mod)
WR_wmod *mod;
{
    int i;
    for (i = 0; i < mod->wm_ntyp; i++) {
        if (mod->wm_typ[i].ft_par) c_free(mod->wm_typ[i].ft_par);
    }
    if (mod->wm_typ) c_free(mod->wm_typ);
    for (i = 0; i < mod->wm_nfnc; i++) {
        if (mod->wm_fnc[i].fd_loc) c_free(mod->wm_fnc[i].fd_loc);
    }
    if (mod->wm_fnc) c_free(mod->wm_fnc);
    for (i = 0; i < mod->wm_nexp; i++) {
        if (mod->wm_exp[i].ex_nam) c_free(mod->wm_exp[i].ex_nam);
    }
    if (mod->wm_exp) c_free(mod->wm_exp);
    for (i = 0; i < mod->wm_nimp; i++) {
        if (mod->wm_imp[i].im_mod) c_free(mod->wm_imp[i].im_mod);
        if (mod->wm_imp[i].im_nam) c_free(mod->wm_imp[i].im_nam);
    }
    if (mod->wm_imp) c_free(mod->wm_imp);
    if (mod->wm_glb) c_free(mod->wm_glb);
    if (mod->wm_dseg) c_free(mod->wm_dseg);
    if (mod->wm_eseg) c_free(mod->wm_eseg);
    if (mod->wm_ownv) {
        vm_free(&mod->wm_vbyt);
        mod->wm_ownv = 0;
    }
    mod->wm_typ = C_NULL;  mod->wm_ntyp = 0;
    mod->wm_fnc = C_NULL;  mod->wm_nfnc = 0;
    mod->wm_exp = C_NULL;  mod->wm_nexp = 0;
    mod->wm_imp = C_NULL;  mod->wm_nimp = 0;
    mod->wm_glb = C_NULL;  mod->wm_nglb = 0;
    mod->wm_dseg = C_NULL; mod->wm_ndseg = 0;
    mod->wm_eseg = C_NULL; mod->wm_neseg = 0;
    return 0;
}

/* wp_fexp: look up export `name` of `kind` (`WR_EFUNC`..`WR_EGLB`), or `-1`. */
int wp_fexp(mod, name, kind)
WR_wmod *mod;
char *name;
int kind;
{
    int i;
    for (i = 0; i < mod->wm_nexp; i++) {
        if (mod->wm_exp[i].ex_knd == kind &&
            c_scmp(mod->wm_exp[i].ex_nam, name) == 0) {
            return mod->wm_exp[i].ex_idx;
        }
    }
    return -1;
}

/* wp_ahst: register host callback `fn` for import `(module, name)` on `inst`. */
int wp_ahst(inst, module, name, fn, tidx)
WR_wins *inst;
char *module;
char *name;
int (*fn)();
int tidx;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_alloc();
    int ncap;
    WR_himp *nbuf;
    int mlen;
    int nlen;
    WR_himp *hi;
    if (inst->wi_nhim >= inst->wi_chim) {
        ncap = inst->wi_chim ? (inst->wi_chim * 2) : 8;
        nbuf = c_calloc(ncap, sizeof *nbuf);
        if (!nbuf) return WR_EOOM;
        if (inst->wi_nhim > 0) {
            c_mcpy(nbuf, inst->wi_himp, inst->wi_nhim * (sizeof *nbuf));
            c_free(inst->wi_himp);
        }
        inst->wi_himp = nbuf;
        inst->wi_chim = ncap;
    }
    hi = &inst->wi_himp[inst->wi_nhim++];
    mlen = c_slen(module);
    hi->hi_mod = c_alloc(mlen + 1);
    if (!hi->hi_mod) return WR_EOOM;
    c_mcpy(hi->hi_mod, module, mlen + 1);
    nlen = c_slen(name);
    hi->hi_nam = c_alloc(nlen + 1);
    if (!hi->hi_nam) return WR_EOOM;
    c_mcpy(hi->hi_nam, name, nlen + 1);
    hi->hi_fn = fn;
    hi->hi_tidx = tidx;
    return WR_OK;
}
