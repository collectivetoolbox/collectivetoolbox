#include "compat.h"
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
 * wr_parse.c -- Pure pre-ANSI K&R C WebAssembly binary section decoder and
 * dynamic module loader. Compiles cleanly on both modern GCC and 1973/1974
 * UNIX V4/V5 /bin/cc (zero typedef/enum/const/void/unsigned/long/0x/casts).
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wp_rdu8  - read one unsigned byte
 *   wp_rulb  - read unsigned LEB128 into native int (indices/counts)
 *   wp_rslb  - read signed LEB128 into native int (block types/offsets)
 *   wp_r32l  - read signed LEB128 into exact 4-byte little-endian buffer
 *   wp_r64l  - read signed LEB128 into exact 8-byte little-endian buffer
 *   wp_rf32  - read 4 raw IEEE-754 float bytes
 *   wp_rf64  - read 8 raw IEEE-754 double bytes
 *   wp_rv12  - read 16 raw v128 bytes
 *   wp_rbyt  - slice `n` raw bytes from reader cursor
 *   wp_rnam  - read length-prefixed UTF-8 name into heap string
 *   wp_rvtp  - read one Wasm value-type byte
 *   wp_ptyp  - parse section 1 (type)
 *   wp_pimp  - parse section 2 (import)
 *   wp_pfnc  - parse section 3 (function)
 *   wp_ptbl  - parse section 4 (table)
 *   wp_pmem  - parse section 5 (memory)
 *   wp_pglb  - parse section 6 (global)
 *   wp_pexp  - parse section 7 (export)
 *   wp_pstr  - parse section 8 (start)
 *   wp_pelm  - parse section 9 (element)
 *   wp_pcod  - parse section 10 (code)
 *   wp_pdat  - parse section 11 (data)
 *   wp_ptag  - parse section 13 (tag)
 *   wp_load  - validate header and parse all sections into WR_wmod
 *   wp_free  - release all heap arrays owned by WR_wmod
 *   wp_fexp  - find export index by (name, kind), or -1
 *   wp_ahst  - register host callback import on WR_wins
 */

/* wp_rdu8: read one unsigned byte (0..255) from reader `r` into `*out`. */
int wp_rdu8(r, out)
WR_rdr *r;
int *out;
{
    if (r->rd_p >= r->rd_end) return -1;
    *out = *r->rd_p++ & 0377;
    return 0;
}

/* wp_rulb: decode unsigned LEB128 from `r` into native `int *out`. */
int wp_rulb(r, out)
WR_rdr *r;
int *out;
{
    int res;   /* accumulated value */
    int shift; /* bit shift increment (7 per byte) */
    int b;     /* latest byte (0..255) */
    int maxsh; /* 15 on 16-bit PDP-11, 31 on 32/64-bit hosts */
    maxsh = ((sizeof res) * 8) - 1;
    res = 0;
    shift = 0;
    do {
        if (wp_rdu8(r, &b) != 0) return -1;
        if (shift < maxsh) {
            res = res | ((b & 0177) << shift);
        }
        shift = shift + 7;
    } while (b & 0200);
    *out = res;
    return 0;
}

/* wp_rslb: decode signed LEB128 from `r` into native `int *out`. */
int wp_rslb(r, out)
WR_rdr *r;
int *out;
{
    int res;   /* accumulated value */
    int shift; /* bit shift increment */
    int b;     /* latest byte (0..255) */
    int nbits; /* 16 on 16-bit PDP-11, 32 on 32/64-bit hosts */
    nbits = (sizeof res) * 8;
    res = 0;
    shift = 0;
    do {
        if (wp_rdu8(r, &b) != 0) return -1;
        if (shift < nbits - 1) {
            res = res | ((b & 0177) << shift);
        }
        shift = shift + 7;
    } while (b & 0200);
    if (shift < nbits && (b & 0100)) {
        res = res | (-(1 << shift));
    }
    *out = res;
    return 0;
}

/*
 * wp_r32l: decode signed LEB128 from `r` into exact 4-byte little-endian `out4`.
 * Preserves full 32-bit two's-complement precision even on 16-bit PDP-11.
 */
int wp_r32l(r, out4)
WR_rdr *r;
char *out4;
{
    char tmp[4];  /* byte accumulator */
    char part[4]; /* current 7-bit payload shifted to position */
    int shift;    /* bit shift 0, 7, 14, 21, 28 */
    int b;        /* latest byte */
    int i;        /* byte index */
    int byte_pos; /* starting byte index for shift */
    int bit_pos;  /* intra-byte bit offset */
    int lo;       /* 7-bit payload value */
    wn_zero(tmp, 4);
    shift = 0;
    do {
        if (wp_rdu8(r, &b) != 0) return -1;
        if (shift < 32) {
            wn_zero(part, 4);
            lo = b & 0177;
            byte_pos = shift >> 3;
            bit_pos = shift & 7;
            part[byte_pos] = (lo << bit_pos) & 0377;
            if (byte_pos + 1 < 4 && bit_pos > 1) {
                part[byte_pos + 1] = (lo >> (8 - bit_pos)) & 0377;
            }
            wn_or(tmp, tmp, part, 4);
        }
        shift = shift + 7;
    } while (b & 0200);
    if (shift < 32 && (b & 0100)) {
        byte_pos = shift >> 3;
        bit_pos = shift & 7;
        tmp[byte_pos] = (tmp[byte_pos] | (0377 << bit_pos)) & 0377;
        for (i = byte_pos + 1; i < 4; i++) tmp[i] = 0377;
    }
    return wn_copy(out4, tmp, 4);
}

/*
 * wp_r64l: decode signed LEB128 from `r` into exact 8-byte little-endian `out8`.
 * Preserves full 64-bit two's-complement precision even on 16-bit PDP-11.
 */
int wp_r64l(r, out8)
WR_rdr *r;
char *out8;
{
    char tmp[8];  /* byte accumulator */
    char part[8]; /* current 7-bit payload shifted to position */
    int shift;    /* bit shift 0, 7, ..., 63 */
    int b;        /* latest byte */
    int i;        /* byte index */
    int byte_pos; /* starting byte index */
    int bit_pos;  /* intra-byte bit offset */
    int lo;       /* 7-bit payload value */
    wn_zero(tmp, 8);
    shift = 0;
    do {
        if (wp_rdu8(r, &b) != 0) return -1;
        if (shift < 64) {
            wn_zero(part, 8);
            lo = b & 0177;
            byte_pos = shift >> 3;
            bit_pos = shift & 7;
            part[byte_pos] = (lo << bit_pos) & 0377;
            if (byte_pos + 1 < 8 && bit_pos > 1) {
                part[byte_pos + 1] = (lo >> (8 - bit_pos)) & 0377;
            }
            wn_or(tmp, tmp, part, 8);
        }
        shift = shift + 7;
    } while (b & 0200);
    if (shift < 64 && (b & 0100)) {
        byte_pos = shift >> 3;
        bit_pos = shift & 7;
        tmp[byte_pos] = (tmp[byte_pos] | (0377 << bit_pos)) & 0377;
        for (i = byte_pos + 1; i < 8; i++) tmp[i] = 0377;
    }
    return wn_copy(out8, tmp, 8);
}

/* wp_rf32: read 4 raw IEEE-754 little-endian float bytes into `out4`. */
int wp_rf32(r, out4)
WR_rdr *r;
char *out4;
{
    char *c_mcpy();
    if (r->rd_p + 4 > r->rd_end) return -1;
    c_mcpy(out4, r->rd_p, 4);
    r->rd_p = r->rd_p + 4;
    return 0;
}

/* wp_rf64: read 8 raw IEEE-754 little-endian double bytes into `out8`. */
int wp_rf64(r, out8)
WR_rdr *r;
char *out8;
{
    char *c_mcpy();
    if (r->rd_p + 8 > r->rd_end) return -1;
    c_mcpy(out8, r->rd_p, 8);
    r->rd_p = r->rd_p + 8;
    return 0;
}

/* wp_rv12: read 16 raw SIMD v128 bytes into `out16`. */
int wp_rv12(r, out16)
WR_rdr *r;
char *out16;
{
    char *c_mcpy();
    if (r->rd_p + 16 > r->rd_end) return -1;
    c_mcpy(out16, r->rd_p, 16);
    r->rd_p = r->rd_p + 16;
    return 0;
}

/* wp_rbyt: slice `n` bytes from `r` into `*out` without copying. */
int wp_rbyt(r, n, out)
WR_rdr *r;
int n;
char **out;
{
    if (n < 0 || r->rd_p + n > r->rd_end) return -1;
    *out = r->rd_p;
    r->rd_p = r->rd_p + n;
    return 0;
}

/* wp_rnam: read length-prefixed UTF-8 name into a newly allocated NUL-terminated string. */
int wp_rnam(r, out)
WR_rdr *r;
char **out;
{
    char *c_alloc();
    char *c_mcpy();
    int len;   /* byte length of encoded name */
    char *buf; /* allocated NUL-terminated string */
    if (wp_rulb(r, &len) != 0) return -1;
    if (len < 0 || r->rd_p + len > r->rd_end) return -1;
    buf = c_alloc(len + 1);
    if (!buf) return -1;
    if (len > 0) c_mcpy(buf, r->rd_p, len);
    buf[len] = 0;
    r->rd_p = r->rd_p + len;
    *out = buf;
    return 0;
}

/* wp_rvtp: read one Wasm value-type byte into `*out` (ref types map to WR_TI32). */
int wp_rvtp(r, out)
WR_rdr *r;
int *out;
{
    int b; /* raw value-type encoding byte */
    if (wp_rdu8(r, &b) != 0) return -1;
    if (b == WR_TI32 || b == WR_TI64 || b == WR_TF32 ||
        b == WR_TF64 || b == WR_TV128) {
        *out = b;
        return 0;
    }
    /* reference types stored as i32 in wasm32 */
    if (b == 0160 || b == 0157 || b == 0150 || b == 0147 ||
        b == 0146 || b == 0145 || b == 0144 || b == 0143) {
        *out = WR_TI32;
        return 0;
    }
    return -1;
}

/* wp_ptyp: parse section 1 (function signatures) into `mod->wm_typ`. */
int wp_ptyp(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    char *c_alloc();
    int count; /* number of type entries */
    int i;     /* type index */
    int j;     /* param/result index */
    int tag;   /* must be 0140 (0x60 func type) */
    int pc;    /* param count */
    int rc;    /* result count */
    int vt;    /* decoded value type */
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

/* wp_growf: ensure `mod->wm_fnc` has capacity for at least `need` entries. */
int wp_growf(mod, need)
WR_wmod *mod;
int need;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;      /* new capacity */
    WR_fdef *nbuf; /* new array buffer */
    if (need <= mod->wm_cfnc) return WR_OK;
    ncap = mod->wm_cfnc ? mod->wm_cfnc * 2 : 16;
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

/* wp_pimp: parse section 2 (imports) and allocate imported function slots. */
int wp_pimp(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count; /* number of import descriptors */
    int i;     /* import index */
    int kind;  /* extern kind byte */
    int idx;   /* type or descriptor index */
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
        if (wp_rdu8(r, &kind) != 0) return WR_EINV;
        mod->wm_imp[i].im_knd = kind;
        if (wp_rulb(r, &idx) != 0) return WR_EINV;
        mod->wm_imp[i].im_idx = idx;
        if (kind == WR_EFUNC) {
            if (wp_growf(mod, mod->wm_nfnc + 1) != WR_OK) return WR_EOOM;
            mod->wm_fnc[mod->wm_nif].fd_tidx = idx;
            mod->wm_nif++;
            mod->wm_nfnc++;
        }
    }
    return WR_OK;
}

/* wp_pfnc: parse section 3 (function type indices). */
int wp_pfnc(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int count; /* number of defined functions */
    int i;     /* function loop index */
    int tidx;  /* type index */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (wp_growf(mod, mod->wm_nif + count) != WR_OK) return WR_EOOM;
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &tidx) != 0) return WR_EINV;
        mod->wm_fnc[mod->wm_nif + i].fd_tidx = tidx;
    }
    mod->wm_nfnc = mod->wm_nif + count;
    return WR_OK;
}

/* wp_pexp: parse section 7 (exports). */
int wp_pexp(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count; /* number of export entries */
    int i;     /* export index */
    int kind;  /* extern kind byte */
    int idx;   /* exported entity index */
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

/* wp_pglb: parse section 6 (globals and constant initializer expressions). */
int wp_pglb(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count; /* number of globals */
    int i;     /* global index */
    int vt;    /* global value type */
    int mut;   /* mutability byte */
    int op;    /* init opcode (0101 i32, 0102 i64, 0103 f32, 0104 f64) */
    int endb;  /* terminating 013 end opcode */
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
        if (wp_rdu8(r, &mut) != 0) return WR_EINV;
        mod->wm_glb[i].gb_mut = mut;
        if (wp_rdu8(r, &op) != 0) return WR_EINV;
        if (op == 0101) {
            if (wp_r32l(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0102) {
            if (wp_r64l(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0103) {
            if (wp_rf32(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0104) {
            if (wp_rf64(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else {
            return WR_EINV;
        }
        if (wp_rdu8(r, &endb) != 0 || endb != 013) return WR_EINV;
    }
    return WR_OK;
}

/* wp_pmem: parse section 5 (linear memory limits). */
int wp_pmem(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int count; /* number of memories */
    int i;     /* memory index */
    int flags; /* limits flags (bit 0 has_max, bit 1 shared) */
    int minp;  /* minimum pages */
    int maxp;  /* optional maximum pages (skipped) */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    for (i = 0; i < count; i++) {
        if (wp_rdu8(r, &flags) != 0) return WR_EINV;
        if (wp_rulb(r, &minp) != 0) return WR_EINV;
        if (flags & 3) {
            if (wp_rulb(r, &maxp) != 0) return WR_EINV;
        }
        if (i == 0) mod->wm_minp = minp;
    }
    return WR_OK;
}

/* wp_ptbl: parse section 4 (indirect call table limits). */
int wp_ptbl(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int count; /* number of tables */
    int i;     /* table index */
    int rt;    /* reference type byte */
    int flags; /* limits flags */
    int minl;  /* minimum table size */
    int maxl;  /* optional maximum table size (skipped) */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    for (i = 0; i < count; i++) {
        if (wp_rdu8(r, &rt) != 0) return WR_EINV;
        if (wp_rdu8(r, &flags) != 0) return WR_EINV;
        if (wp_rulb(r, &minl) != 0) return WR_EINV;
        if (flags & 1) {
            if (wp_rulb(r, &maxl) != 0) return WR_EINV;
        }
        if (i == 0) mod->wm_tmin = minl;
    }
    return WR_OK;
}

/* wp_pelm: parse section 9 (element segments; populates table when `inst != C_NULL`). */
int wp_pelm(inst, mod, r)
WR_wins *inst;
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count;   /* number of element segments */
    int i;       /* segment index */
    int j;       /* element index */
    int flags;   /* encoding flags */
    int active;  /* 1 if active */
    int hastbl;  /* 1 if explicit table index present */
    int useexp;  /* 1 if elements are init exprs */
    int tidx;    /* target table index */
    int off;     /* evaluated table offset */
    int op;      /* init opcode */
    int gi;      /* global index */
    int endb;    /* terminating 013 end opcode */
    int tbyte;   /* optional elemkind / reftype byte */
    int nelm;    /* element count */
    int fidx;    /* decoded function index (-1 for null ref) */
    int fi;      /* unsigned function index */
    int ht;      /* ref.null heap type */
    int ti;      /* destination table index */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (!inst && mod && count > 0) {
        mod->wm_eseg = c_calloc(count, sizeof *mod->wm_eseg);
        if (!mod->wm_eseg) return WR_EOOM;
        mod->wm_neseg = count;
        mod->wm_ceseg = count;
    }
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &flags) != 0) return WR_EINV;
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
                if (inst && gi < inst->wi_nglb) {
                    off = wn_g16(inst->wi_glb[gi].gb_val);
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
            mod->wm_eseg[i].es_pay = r->rd_p;
            mod->wm_eseg[i].es_pas = !active;
            mod->wm_eseg[i].es_exp = useexp;
        }
        if (wp_rulb(r, &nelm) != 0) return WR_EINV;
        if (!inst && mod && i < mod->wm_ceseg) {
            mod->wm_eseg[i].es_cnt = nelm;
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
                if (ti >= 0 && ti < inst->wi_ntbl) {
                    inst->wi_tbl[ti] = fidx;
                }
            }
        }
    }
    return WR_OK;
}

/* wp_pstr: parse section 8 (start function index). */
int wp_pstr(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    int idx; /* start function index */
    if (wp_rulb(r, &idx) != 0) return WR_EINV;
    mod->wm_strt = idx;
    mod->wm_hstr = 1;
    return WR_OK;
}

/* wp_ptag: parse section 13 (exception-handling tag type indices). */
int wp_ptag(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    int count; /* number of tags */
    int i;     /* tag index */
    int attr;  /* reserved tag attribute byte */
    int tidx;  /* function type index */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (count > 0) {
        mod->wm_tag = c_calloc(count, sizeof *mod->wm_tag);
        if (!mod->wm_tag) return WR_EOOM;
    }
    mod->wm_ntag = count;
    mod->wm_ctag = count;
    for (i = 0; i < count; i++) {
        if (wp_rdu8(r, &attr) != 0) return WR_EINV;
        if (wp_rulb(r, &tidx) != 0) return WR_EINV;
        mod->wm_tag[i] = tidx;
    }
    return WR_OK;
}

/* wp_pcod: parse section 10 (local declarations and function body pointers). */
int wp_pcod(mod, r)
WR_wmod *mod;
WR_rdr *r;
{
    char *c_alloc();
    int count;    /* number of function bodies */
    int i;        /* body index */
    int bsz;      /* encoded body byte length */
    char *bstart; /* body start pointer */
    int ldcnt;    /* number of local declaration groups */
    int fi;       /* global function index (after imports) */
    WR_ftyp *ft;  /* function signature */
    int lc;       /* running local count */
    int tot;      /* total locals computed in pass 1 */
    char *psave;  /* saved reader cursor for pass 2 */
    int j;        /* local group loop index */
    int k;        /* repeat loop index */
    int n;        /* group repeat count */
    int vt;       /* group value type */
    int hsz;      /* local header byte length */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &bsz) != 0) return WR_EINV;
        bstart = r->rd_p;
        if (wp_rulb(r, &ldcnt) != 0) return WR_EINV;
        fi = mod->wm_nif + i;
        ft = &mod->wm_typ[mod->wm_fnc[fi].fd_tidx];
        psave = r->rd_p;
        tot = ft->ft_npar;
        for (j = 0; j < ldcnt; j++) {
            if (wp_rulb(r, &n) != 0) return WR_EINV;
            if (wp_rvtp(r, &vt) != 0) return WR_EINV;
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
        r->rd_p = psave;
        for (j = 0; j < ldcnt; j++) {
            if (wp_rulb(r, &n) != 0) return WR_EINV;
            if (wp_rvtp(r, &vt) != 0) return WR_EINV;
            for (k = 0; k < n; k++) {
                mod->wm_fnc[fi].fd_loc[lc++] = vt;
            }
        }
        mod->wm_fnc[fi].fd_nloc = lc;
        mod->wm_fnc[fi].fd_code = r->rd_p;
        hsz = r->rd_p - bstart;
        if (bsz < hsz) return WR_EINV;
        mod->wm_fnc[fi].fd_clen = bsz - hsz;
        r->rd_p = bstart + bsz;
        if (r->rd_p > r->rd_end) return WR_EINV;
    }
    return WR_OK;
}

/* wp_pdat: parse section 11 (data segments; copies active data when `inst != C_NULL`). */
int wp_pdat(inst, mod, r)
WR_wins *inst;
WR_wmod *mod;
WR_rdr *r;
{
    char *c_calloc();
    char *c_mcpy();
    int count;   /* number of data segments */
    int i;       /* segment index */
    int flags;   /* 0=active mem0, 1=passive, 2=active explicit mem */
    int passive; /* 1 if passive */
    int mi;      /* explicit memory index */
    int off;     /* linear-memory destination offset */
    int op;      /* offset init opcode */
    int gi;      /* global index */
    int endb;    /* terminating 013 end opcode */
    int dlen;    /* payload byte length */
    char *data;  /* pointer to payload bytes */
    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (!inst && count > 0) {
        mod->wm_dseg = c_calloc(count, sizeof *mod->wm_dseg);
        if (!mod->wm_dseg) return WR_EOOM;
        mod->wm_ndseg = count;
        mod->wm_cdseg = count;
    }
    for (i = 0; i < count; i++) {
        if (wp_rulb(r, &flags) != 0) return WR_EINV;
        passive = (flags == 1);
        if (flags == 2 && wp_rulb(r, &mi) != 0) return WR_EINV;
        off = 0;
        if (!passive) {
            if (wp_rdu8(r, &op) != 0) return WR_EINV;
            if (op == 0101) {
                if (wp_rslb(r, &off) != 0) return WR_EINV;
            } else if (op == 043) {
                if (wp_rulb(r, &gi) != 0) return WR_EINV;
                if (inst && gi < inst->wi_nglb) {
                    off = wn_g16(inst->wi_glb[gi].gb_val);
                }
            } else {
                return WR_EINV;
            }
            if (wp_rdu8(r, &endb) != 0 || endb != 013) return WR_EINV;
        }
        if (wp_rulb(r, &dlen) != 0) return WR_EINV;
        if (wp_rbyt(r, dlen, &data) != 0) return WR_EINV;
        if (!inst) {
            mod->wm_dseg[i].ds_dat = data;
            mod->wm_dseg[i].ds_len = dlen;
            mod->wm_dseg[i].ds_pas = passive;
        } else if (!passive) {
            if (off < 0 || off + dlen > inst->wi_msz) return WR_ETRAP;
            if (dlen > 0) c_mcpy(inst->wi_mem + off, data, dlen);
        }
    }
    return WR_OK;
}

/* wp_load: validate Wasm magic/version and parse all sections into `mod`. */
int wp_load(mod, bytes, len)
WR_wmod *mod;
char *bytes;
int len;
{
    char *c_mset();
    WR_rdr r;    /* top-level module cursor */
    WR_rdr sr;   /* section-bounded sub-reader */
    int id;      /* section id */
    int slen;    /* section byte length */
    char *send;  /* section end pointer */
    int err;     /* parser status code */
    c_mset(mod, 0, sizeof *mod);
    mod->wm_byt = bytes;
    mod->wm_blen = len;
    mod->wm_strt = -1;
    if (len < 8) return WR_EINV;
    if ((bytes[0] & 0377) != 0 || (bytes[1] & 0377) != 0141 ||
        (bytes[2] & 0377) != 0163 || (bytes[3] & 0377) != 0155 ||
        (bytes[4] & 0377) != 1 || bytes[5] != 0 ||
        bytes[6] != 0 || bytes[7] != 0) {
        return WR_EINV;
    }
    r.rd_p = bytes + 8;
    r.rd_end = bytes + len;
    while (r.rd_p < r.rd_end) {
        if (wp_rdu8(&r, &id) != 0 || wp_rulb(&r, &slen) != 0) return WR_EINV;
        send = r.rd_p + slen;
        if (slen < 0 || send > r.rd_end) return WR_EINV;
        sr.rd_p = r.rd_p;
        sr.rd_end = send;
        err = WR_OK;
        if (id == WR_STYPE) err = wp_ptyp(mod, &sr);
        else if (id == WR_SIMP) err = wp_pimp(mod, &sr);
        else if (id == WR_SFUNC) err = wp_pfnc(mod, &sr);
        else if (id == WR_STBL) err = wp_ptbl(mod, &sr);
        else if (id == WR_SELEM) err = wp_pelm(C_NULL, mod, &sr);
        else if (id == WR_STAG) err = wp_ptag(mod, &sr);
        else if (id == WR_SEXP) err = wp_pexp(mod, &sr);
        else if (id == WR_SGLB) err = wp_pglb(mod, &sr);
        else if (id == WR_SMEM) err = wp_pmem(mod, &sr);
        else if (id == WR_SSTRT) err = wp_pstr(mod, &sr);
        else if (id == WR_SCODE) err = wp_pcod(mod, &sr);
        else if (id == WR_SDATA) err = wp_pdat(C_NULL, mod, &sr);
        if (err != WR_OK) return err;
        r.rd_p = send;
    }
    return WR_OK;
}

/* wp_free: free all heap-allocated arrays and strings owned by `mod`. */
int wp_free(mod)
WR_wmod *mod;
{
    int i; /* loop index */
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
    if (mod->wm_tag) c_free(mod->wm_tag);
    return 0;
}

/* wp_fexp: look up export `name` of `kind` (WR_EFUNC..WR_EGLB); returns index or -1. */
int wp_fexp(mod, name, kind)
WR_wmod *mod;
char *name;
int kind;
{
    int i; /* export loop index */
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
    int ncap;      /* new capacity */
    WR_himp *nbuf; /* resized host import array */
    int mlen;      /* module name length */
    int nlen;      /* import name length */
    WR_himp *hi;   /* destination slot */
    if (inst->wi_nhim >= inst->wi_chim) {
        ncap = inst->wi_chim ? inst->wi_chim * 2 : 8;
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
