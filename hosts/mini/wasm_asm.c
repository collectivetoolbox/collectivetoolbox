#include <stdio.h>
/* SPDX-License-Identifier: AGPL-3.0-or-later */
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

#include <stdlib.h>
#include <string.h>
#include "wasm_asm.h"

#define MAX_SYM 128

typedef struct {
    char name[MAX_SYM];
    unsigned char type; /* 0 = none, 0x7f..0x7b */
} asm_param_t;

typedef struct {
    unsigned char params[256];
    int nparams;
    unsigned char results[8];
    int nresults;
} asm_type_t;

typedef struct {
    char name[MAX_SYM];
    unsigned char type;
    int is_mut;
    int is_data_offset;
    unsigned long init_u32_lo;
    cp_t init_mag;
    int init_neg;
} asm_global_t;

typedef struct {
    unsigned long offset;
    unsigned char *bytes;
    size_t len;
} asm_data_t;

typedef struct {
    char name[MAX_SYM];
    unsigned char result_type; /* 0 if none */
    asm_param_t params[256];
    int nparams;
    unsigned char locals[4096];
    int nlocals;
    int type_idx;
    size_t body_start;
    size_t body_end;
    int is_yield;
} asm_func_t;

typedef struct {
    asm_type_t *types;
    int ntypes, cap_types;

    asm_global_t *globals;
    int nglobals, cap_globals;

    asm_data_t *datas;
    int ndatas, cap_datas;
    unsigned long data_cursor;

    asm_func_t *funcs;
    int nfuncs, cap_funcs;

    int yield_func_idx; /* original def index, or -1 */
    int yield_type_idx; /* type index of ()->(), or -1 */
} asm_mod_t;

static int mod_init(m)
asm_mod_t * m;
{
    memset(m, 0, sizeof(*m));
    m->data_cursor = 32UL;
    m->yield_func_idx = -1;
    m->yield_type_idx = -1;
}

static int mod_free(m)
asm_mod_t * m;
{
    int i;
    for (i = 0; i < m->ndatas; i++) free(m->datas[i].bytes);
    free(m->types);
    free(m->globals);
    free(m->datas);
    free(m->funcs);
    mod_init(m);
}

static int parse_valtype(c, out)
cp_t c;
unsigned char * out;
{
    unsigned long n;
    if (!cp_is_fmt(c, &n)) return -1;
    if (n == 208UL) { *out = 0x7f; return 0; } /* i32 */
    if (n == 210UL) { *out = 0x7e; return 0; } /* i64 */
    if (n == 216UL) { *out = 0x7d; return 0; } /* f32 */
    if (n == 217UL) { *out = 0x7c; return 0; } /* f64 */
    if (n == 212UL) { *out = 0x7b; return 0; } /* v128 */
    return -1;
}

static int is_short(src, len, pos, expected)
cp_t * src;
size_t len;
size_t pos;
unsigned long expected;
{
    unsigned long n;
    if (pos >= len) return 0;
    return cp_is_short(src[pos], &n) && n == expected;
}

static int read_name(src, len, pos, out_name, max_name, has_type, out_type)
cp_t * src;
size_t len;
size_t * pos;
char * out_name;
size_t max_name;
int * has_type;
unsigned char * out_type;
{
    size_t p;
    size_t ni;
    unsigned char vt;
    p = *pos;
    if (!is_short(src, len, p, 270UL)) return -1;
    p++;
    if (has_type) *has_type = 0;
    if (p < len && parse_valtype(src[p], &vt) == 0) {
        if (has_type) *has_type = 1;
        if (out_type) *out_type = vt;
        p++;
    }
    ni = 0;
    while (p < len && !is_short(src, len, p, 271UL)) {
        if (cp_fits_ulong(src[p]) && ni + 1 < max_name) {
            out_name[ni++] = (char)(cp_to_ulong(src[p]) & 0x7fUL);
        }
        p++;
    }
    if (!is_short(src, len, p, 271UL)) return -1;
    p++;
    out_name[ni] = '\0';
    *pos = p;
    return 0;
}

static int b64_digit(c)
cp_t c;
{
    unsigned long n;
    if (!cp_is_short(c, &n)) return -1;
    if (n >= 127UL && n <= 190UL) return (int)(n - 127UL);
    if (n == 195UL) return -2; /* padding */
    return -1;
}

static int read_binary_member(src, len, pos, out_bytes, out_len)
cp_t * src;
size_t len;
size_t * pos;
unsigned char ** out_bytes;
size_t * out_len;
{
    size_t p;
    int neg;
    cp_t plen_cp;
    unsigned long plen;
    unsigned char *bytes;
    size_t bi;

    p = *pos;
    if (!is_short(src, len, p, 203UL)) return -1;
    p++;
    /* Skip any metadata before number(payload_len) */
    while (p < len && !is_short(src, len, p, 6UL)) {
        if (is_short(src, len, p, 204UL)) return -1;
        p++;
    }
    if (dc_read_number(src, len, &p, &neg, &plen_cp) != 0) return -1;
    if (neg || !cp_fits_ulong(plen_cp)) return -1;
    plen = cp_to_ulong(plen_cp);

    bytes = (unsigned char *)malloc(plen ? plen : 1);
    if (!bytes) return -1;
    bi = 0;

    while (p < len && !is_short(src, len, p, 204UL)) {
        int d0, d1, d2, d3;
        unsigned long v;
        if (p + 3 >= len) break;
        d0 = b64_digit(src[p]);
        d1 = b64_digit(src[p + 1]);
        d2 = b64_digit(src[p + 2]);
        d3 = b64_digit(src[p + 3]);
        if (d0 < 0 || d1 < 0) {
            free(bytes);
            return -1;
        }
        v = ((unsigned long)d0 << 18) | ((unsigned long)d1 << 12) |
            ((unsigned long)(d2 >= 0 ? d2 : 0) << 6) |
            (unsigned long)(d3 >= 0 ? d3 : 0);
        if (bi < plen) bytes[bi++] = (unsigned char)((v >> 16) & 0xffUL);
        if (d2 >= 0 && bi < plen) bytes[bi++] = (unsigned char)((v >> 8) & 0xffUL);
        if (d3 >= 0 && bi < plen) bytes[bi++] = (unsigned char)(v & 0xffUL);
        p += 4;
    }
    if (!is_short(src, len, p, 204UL)) {
        free(bytes);
        return -1;
    }
    p++;
    *out_bytes = bytes;
    *out_len = (size_t)plen;
    *pos = p;
    return 0;
}

static int add_type(m, params, nparams, results, nresults)
asm_mod_t * m;
unsigned char * params;
int nparams;
unsigned char * results;
int nresults;
{
    int i;
    for (i = 0; i < m->ntypes; i++) {
        asm_type_t *t;
        t = &m->types[i];
        if (t->nparams == nparams && t->nresults == nresults) {
            if ((nparams == 0 || memcmp(t->params, params, (size_t)nparams) == 0) &&
                (nresults == 0 || memcmp(t->results, results, (size_t)nresults) == 0)) {
                return i;
            }
        }
    }
    if (m->ntypes >= m->cap_types) {
        int nc;
        asm_type_t *nt;
        nc = m->cap_types ? m->cap_types * 2 : 32;
        nt = (asm_type_t *)realloc(m->types, (size_t)nc * sizeof(asm_type_t));
        if (!nt) return -1;
        m->types = nt;
        m->cap_types = nc;
    }
    {
        asm_type_t *t;
        t = &m->types[m->ntypes];
        t->nparams = nparams;
        t->nresults = nresults;
        if (nparams > 0) memcpy(t->params, params, (size_t)nparams);
        if (nresults > 0) memcpy(t->results, results, (size_t)nresults);
    }
    return m->ntypes++;
}

static int add_global(m, g)
asm_mod_t * m;
asm_global_t g;
{
    if (m->nglobals >= m->cap_globals) {
        int nc;
        asm_global_t *ng;
        nc = m->cap_globals ? m->cap_globals * 2 : 32;
        ng = (asm_global_t *)realloc(m->globals, (size_t)nc * sizeof(asm_global_t));
        if (!ng) return -1;
        m->globals = ng;
        m->cap_globals = nc;
    }
    m->globals[m->nglobals] = g;
    return m->nglobals++;
}

static int add_data(m, offset, bytes, len)
asm_mod_t * m;
unsigned long offset;
unsigned char * bytes;
size_t len;
{
    if (m->ndatas >= m->cap_datas) {
        int nc;
        asm_data_t *nd;
        nc = m->cap_datas ? m->cap_datas * 2 : 32;
        nd = (asm_data_t *)realloc(m->datas, (size_t)nc * sizeof(asm_data_t));
        if (!nd) return -1;
        m->datas = nd;
        m->cap_datas = nc;
    }
    m->datas[m->ndatas].offset = offset;
    m->datas[m->ndatas].bytes = bytes;
    m->datas[m->ndatas].len = len;
    return m->ndatas++;
}

static int add_func(m, f)
asm_mod_t * m;
asm_func_t f;
{
    if (m->nfuncs >= m->cap_funcs) {
        int nc;
        asm_func_t *nf;
        nc = m->cap_funcs ? m->cap_funcs * 2 : 32;
        nf = (asm_func_t *)realloc(m->funcs, (size_t)nc * sizeof(asm_func_t));
        if (!nf) return -1;
        m->funcs = nf;
        m->cap_funcs = nc;
    }
    m->funcs[m->nfuncs] = f;
    return m->nfuncs++;
}

static int find_global(m, name)
asm_mod_t * m;
char * name;
{
    int i;
    for (i = 0; i < m->nglobals; i++) {
        if (strcmp(m->globals[i].name, name) == 0) return i;
    }
    return -1;
}

static int find_func_wasm_idx(m, name)
asm_mod_t * m;
char * name;
{
    int i;
    int shift;
    shift = (m->yield_func_idx >= 0) ? 1 : 0;
    if (m->yield_func_idx >= 0 && strcmp(name, "__ctb_capability_yield") == 0) {
        return 0;
    }
    for (i = 0; i < m->nfuncs; i++) {
        if (strcmp(m->funcs[i].name, name) == 0) {
            return i + shift;
        }
    }
    return -1;
}

static int map_func_num_idx(m, orig_idx)
asm_mod_t * m;
unsigned long orig_idx;
{
    if (m->yield_func_idx < 0) return (int)orig_idx;
    if ((int)orig_idx == m->yield_func_idx) return 0;
    return (int)orig_idx + 1;
}

static int fits_i32(neg, mag)
int neg;
cp_t mag;
{
    unsigned long v;
    if (!cp_fits_ulong(mag)) return 0;
    v = cp_to_ulong(mag);
    if (!neg) return v <= 0x7fffffffUL;
    return v <= 0x80000000UL;
}

static int write_section(out, id, payload)
bytebuf_t * out;
unsigned char id;
bytebuf_t * payload;
{
    if (bb_push(out, id) != 0) return -1;
    if (bb_append_uleb(out, (unsigned long)payload->len) != 0) return -1;
    return bb_append(out, payload->data, payload->len);
}

static int write_wasm_name(out, s)
bytebuf_t * out;
char * s;
{
    size_t l;
    l = strlen(s);
    if (bb_append_uleb(out, (unsigned long)l) != 0) return -1;
    return bb_append(out, (unsigned char *)s, l);
}

static int emit_num_uleb(src, len, pos, out)
cp_t * src;
size_t len;
size_t * pos;
bytebuf_t * out;
{
    int neg;
    cp_t mag;
    if (dc_read_number(src, len, pos, &neg, &mag) != 0) return -1;
    if (neg || !cp_fits_ulong(mag)) return -1;
    return bb_append_uleb(out, cp_to_ulong(mag));
}

static int emit_num_sleb(src, len, pos, out)
cp_t * src;
size_t len;
size_t * pos;
bytebuf_t * out;
{
    int neg;
    cp_t mag;
    if (dc_read_number(src, len, pos, &neg, &mag) != 0) return -1;
    return bb_append_sleb_cp(out, neg, mag);
}

static int emit_memarg(src, len, pos, out)
cp_t * src;
size_t len;
size_t * pos;
bytebuf_t * out;
{
    int neg;
    cp_t mem_idx, align_exp, offset;
    if (dc_read_number(src, len, pos, &neg, &mem_idx) != 0) return -1;
    if (dc_read_number(src, len, pos, &neg, &align_exp) != 0) return -1;
    if (dc_read_number(src, len, pos, &neg, &offset) != 0) return -1;
    /* Spec: omit mem_idx for memory zero */
    if (!cp_is_zero(mem_idx)) {
        if (bb_append_uleb(out, cp_to_ulong(mem_idx)) != 0) return -1;
    }
    if (bb_append_uleb(out, cp_to_ulong(align_exp)) != 0) return -1;
    return bb_append_uleb(out, cp_to_ulong(offset));
}

static int emit_func_body(m, f, src, len, code)
asm_mod_t * m;
asm_func_t * f;
cp_t * src;
size_t len;
bytebuf_t * code;
{
    size_t p;
    /* locals */
    if (bb_append_uleb(code, (unsigned long)f->nlocals) != 0) return -1;
    {
        int i;
        for (i = 0; i < f->nlocals; i++) {
            if (bb_append_uleb(code, 1UL) != 0) return -1;
            if (bb_push(code, f->locals[i]) != 0) return -1;
        }
    }

    /* instructions */
    p = f->body_start;
    while (p < f->body_end) {
        unsigned long n;
        if (!cp_is_short(src[p], &n)) {
            fprintf(stderr, "asm error: expected opcode at %lu in %s\n",
                    (unsigned long)p, f->name);
            return -1;
        }
        p++;

        if (n >= 647UL && n <= 902UL) {
            unsigned long op;
            op = n - 647UL;
            if (bb_push(code, (unsigned char)op) != 0) return -1;

            switch (op) {
            case 0x02: /* block */
            case 0x03: /* loop */
            case 0x04: /* if */
                if (is_short(src, len, p, 316UL)) {
                    p++;
                    if (bb_push(code, 0x40) != 0) return -1;
                } else {
                    unsigned char vt;
                    if (p < len && parse_valtype(src[p], &vt) == 0) {
                        p++;
                        if (bb_push(code, vt) != 0) return -1;
                    } else if (emit_num_sleb(src, len, &p, code) != 0) {
                        return -1;
                    }
                }
                break;

            case 0x0c: /* br */
            case 0x0d: /* br_if */
            case 0x20: /* local.get */
            case 0x21: /* local.set */
            case 0x22: /* local.tee */
            case 0x25: /* table.get */
            case 0x26: /* table.set */
            case 0x3f: /* memory.size */
            case 0x40: /* memory.grow */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                break;

            case 0x0e: { /* br_table: 310 elemtype nums-sep-by-312 311 default */
                cpbuf_t labels;
                size_t li;
                if (!is_short(src, len, p, 310UL)) return -1;
                p++;
                /* skip element type */
                if (p < len) p++;
                cb_init(&labels);
                while (p < len && !is_short(src, len, p, 311UL)) {
                    int neg;
                    cp_t mag;
                    if (is_short(src, len, p, 312UL)) {
                        p++;
                        continue;
                    }
                    if (dc_read_number(src, len, &p, &neg, &mag) != 0) {
                        cb_free(&labels);
                        return -1;
                    }
                    if (cb_push(&labels, mag) != 0) {
                        cb_free(&labels);
                        return -1;
                    }
                }
                if (!is_short(src, len, p, 311UL)) {
                    cb_free(&labels);
                    return -1;
                }
                p++;
                if (bb_append_uleb(code, (unsigned long)labels.len) != 0) {
                    cb_free(&labels);
                    return -1;
                }
                for (li = 0; li < labels.len; li++) {
                    if (bb_append_uleb(code, cp_to_ulong(labels.data[li])) != 0) {
                        cb_free(&labels);
                        return -1;
                    }
                }
                cb_free(&labels);
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                break;
            }

            case 0x10: /* call */
            case 0x12: /* return_call */
            case 0xd2: /* ref.func */
                if (is_short(src, len, p, 270UL)) {
                    char nm[MAX_SYM];
                    int idx;
                    if (read_name(src, len, &p, nm, sizeof(nm), NULL, NULL) != 0) return -1;
                    idx = find_func_wasm_idx(m, nm);
                    if (idx < 0) {
                        fprintf(stderr, "asm error: unknown func '%s' in %s\n", nm, f->name);
                        return -1;
                    }
                    if (bb_append_uleb(code, (unsigned long)idx) != 0) return -1;
                } else {
                    int neg;
                    cp_t mag;
                    if (dc_read_number(src, len, &p, &neg, &mag) != 0) return -1;
                    if (bb_append_uleb(code, (unsigned long)map_func_num_idx(m, cp_to_ulong(mag))) != 0)
                        return -1;
                }
                break;

            case 0x11: /* call_indirect */
            case 0x13: /* return_call_indirect */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                break;

            case 0x23: /* global.get */
            case 0x24: /* global.set */
                if (is_short(src, len, p, 270UL)) {
                    char nm[MAX_SYM];
                    int idx;
                    if (read_name(src, len, &p, nm, sizeof(nm), NULL, NULL) != 0) return -1;
                    idx = find_global(m, nm);
                    if (idx < 0) {
                        fprintf(stderr, "asm error: unknown global '%s' in %s\n", nm, f->name);
                        return -1;
                    }
                    if (bb_append_uleb(code, (unsigned long)idx) != 0) return -1;
                } else {
                    if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                }
                break;

            case 0x1c: { /* select t* */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                break;
            }

            case 0x41: /* i32.*/
            case 0x42: /* i64.*/
                if (emit_num_sleb(src, len, &p, code) != 0) return -1;
                break;

            case 0x43: { /* f32.(4-byte LE bit pattern) */
                int neg;
                cp_t mag;
                if (dc_read_number(src, len, &p, &neg, &mag) != 0) return -1;
                if (bb_append(code, mag.b, 4) != 0) return -1;
                break;
            }

            case 0x44: { /* f64.(8-byte LE bit pattern) */
                int neg;
                cp_t mag;
                if (dc_read_number(src, len, &p, &neg, &mag) != 0) return -1;
                if (bb_append(code, mag.b, 8) != 0) return -1;
                break;
            }

            case 0xd0: { /* ref.null */
                unsigned char rt;
                if (p < len && parse_valtype(src[p], &rt) == 0) {
                    p++;
                    if (bb_push(code, rt) != 0) return -1;
                } else if (emit_num_uleb(src, len, &p, code) != 0) {
                    return -1;
                }
                break;
            }

            default:
                if (op >= 0x28UL && op <= 0x3eUL) {
                    if (emit_memarg(src, len, &p, code) != 0) return -1;
                }
                break;
            }
        } else if (n >= 903UL && n <= 1158UL) {
            unsigned long sub;
            sub = n - 903UL;
            if (bb_push(code, 0xfb) != 0 || bb_append_uleb(code, sub) != 0) return -1;
        } else if (n >= 1159UL && n <= 1414UL) {
            unsigned long sub;
            sub = n - 1159UL;
            if (bb_push(code, 0xfc) != 0 || bb_append_uleb(code, sub) != 0) return -1;
            if (sub == 8UL) { /* memory.init */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
            } else if (sub == 9UL) { /* data.drop */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
            } else if (sub == 10UL) { /* memory.copy */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
            } else if (sub == 11UL) { /* memory.fill */
                if (emit_num_uleb(src, len, &p, code) != 0) return -1;
            }
        } else if (n >= 1415UL && n <= 1926UL) {
            unsigned long sub;
            sub = n - 1415UL;
            if (bb_push(code, 0xfd) != 0 || bb_append_uleb(code, sub) != 0) return -1;
            if (sub <= 11UL || sub == 92UL || sub == 93UL) {
                if (emit_memarg(src, len, &p, code) != 0) return -1;
            } else if (sub == 12UL || sub == 13UL) {
                /* v128./ i8x16.shuffle: 16 bytes */
                int neg;
                cp_t mag;
                if (dc_read_number(src, len, &p, &neg, &mag) != 0) return -1;
                if (bb_append(code, mag.b, 16) != 0) return -1;
            }
        } else {
            fprintf(stderr, "asm error: unexpected token %lu in %s at %lu\n",
                    n, f->name, (unsigned long)(p - 1));
            return -1;
        }
    }

    /* Append function end (0x0b) */
    return bb_push(code, 0x0b);
}

int dc_assemble_wasm(src, src_len, out, out_has_yield, out_data_end, verbose)
cp_t * src;
size_t src_len;
bytebuf_t * out;
int * out_has_yield;
unsigned long * out_data_end;
int verbose;
{
    asm_mod_t m;
    size_t p;
    int i;
    int shift;
    unsigned long pages;
    bytebuf_t sec;

    mod_init(&m);
    p = 0;

    /* Expect: 1927 559 275 275 member* 560 1928 */
    if (!is_short(src, src_len, p, 1927UL)) {
        fprintf(stderr, "asm error: expected 1927 at start of module\n");
        return -1;
    }
    p++;
    if (!is_short(src, src_len, p, 559UL) ||
        !is_short(src, src_len, p + 1, 275UL) ||
        !is_short(src, src_len, p + 2, 275UL)) {
        fprintf(stderr, "asm error: expected 559 275 275 after 1927\n");
        return -1;
    }
    p += 3;

    /* Pass 1: parse all members */
    while (p < src_len && !is_short(src, src_len, p, 560UL)) {
        char mname[MAX_SYM];
        int has_type;
        unsigned char mtype;

        if (!is_short(src, src_len, p, 514UL)) {
            fprintf(stderr, "asm error: expected 514 member at %lu\n", (unsigned long)p);
            mod_free(&m);
            return -1;
        }
        p++;
        mtype = 0x7f;
        if (read_name(src, src_len, &p, mname, sizeof(mname), &has_type, &mtype) != 0) {
            fprintf(stderr, "asm error: bad member name at %lu\n", (unsigned long)p);
            mod_free(&m);
            return -1;
        }
        if (!is_short(src, src_len, p, 312UL)) {
            fprintf(stderr, "asm error: expected 312 after member '%s'\n", mname);
            mod_free(&m);
            return -1;
        }
        p++;

        if (is_short(src, src_len, p, 6UL)) {
            /* number global */
            asm_global_t g;
            memset(&g, 0, sizeof(g));
            memcpy(g.name, mname, MAX_SYM);
            if (dc_read_number(src, src_len, &p, &g.init_neg, &g.init_mag) != 0) {
                mod_free(&m);
                return -1;
            }
            g.type = has_type ? mtype : (fits_i32(g.init_neg, g.init_mag) ? 0x7f : 0x7e);
            g.is_mut = 1;
            if (add_global(&m, g) < 0) {
                mod_free(&m);
                return -1;
            }
        } else if (is_short(src, src_len, p, 203UL)) {
            /* binary data segment + immutable i32 offset global */
            unsigned char *bytes;
            size_t blen;
            unsigned long off;
            asm_global_t g;
            if (read_binary_member(src, src_len, &p, &bytes, &blen) != 0) {
                fprintf(stderr, "asm error: bad binary member '%s'\n", mname);
                mod_free(&m);
                return -1;
            }
            off = m.data_cursor;
            if (add_data(&m, off, bytes, blen) < 0) {
                free(bytes);
                mod_free(&m);
                return -1;
            }
            m.data_cursor += (unsigned long)blen;
            memset(&g, 0, sizeof(g));
            memcpy(g.name, mname, MAX_SYM);
            g.type = 0x7f;
            g.is_mut = 0;
            g.is_data_offset = 1;
            g.init_u32_lo = off;
            if (add_global(&m, g) < 0) {
                mod_free(&m);
                return -1;
            }
        } else if (is_short(src, src_len, p, 260UL)) {
            /* function: 260 262 280 [type | 316] [params] 263 [locals] instructions 261 */
            asm_func_t f;
            unsigned char ptypes[256];
            unsigned char rtypes[1];
            int nr;
            int depth;
            memset(&f, 0, sizeof(f));
            memcpy(f.name, mname, MAX_SYM);

            if (!is_short(src, src_len, p, 260UL) ||
                !is_short(src, src_len, p + 1, 262UL) ||
                !is_short(src, src_len, p + 2, 280UL)) {
                fprintf(stderr, "asm error: bad function header '%s'\n", mname);
                mod_free(&m);
                return -1;
            }
            p += 3;

            nr = 0;
            if (is_short(src, src_len, p, 316UL)) {
                p++;
            } else {
                unsigned char vt;
                if (p < src_len && parse_valtype(src[p], &vt) == 0) {
                    f.result_type = vt;
                    rtypes[0] = vt;
                    nr = 1;
                    p++;
                }
            }

            if (is_short(src, src_len, p, 310UL)) {
                p++;
                if (is_short(src, src_len, p, 275UL)) p++;
                while (p < src_len && !is_short(src, src_len, p, 311UL)) {
                    int ht;
                    unsigned char pt;
                    if (is_short(src, src_len, p, 312UL)) {
                        p++;
                        continue;
                    }
                    pt = 0x7f;
                    if (f.nparams >= 256) {
                        fprintf(stderr, "asm error: too many params in '%s'\n", mname);
                        mod_free(&m);
                        return -1;
                    }
                    if (read_name(src, src_len, &p, f.params[f.nparams].name,
                                  MAX_SYM, &ht, &pt) != 0) {
                        fprintf(stderr, "asm error: bad param name in '%s'\n", mname);
                        mod_free(&m);
                        return -1;
                    }
                    f.params[f.nparams].type = pt;
                    ptypes[f.nparams] = pt;
                    f.nparams++;
                }
                if (!is_short(src, src_len, p, 311UL)) {
                    fprintf(stderr, "asm error: unclosed params in '%s'\n", mname);
                    mod_free(&m);
                    return -1;
                }
                p++;
            }

            if (!is_short(src, src_len, p, 263UL)) {
                fprintf(stderr, "asm error: expected 263 in func '%s'\n", mname);
                mod_free(&m);
                return -1;
            }
            p++;

            /* optional locals: 310 565 type (312 type)* 311 */
            if (is_short(src, src_len, p, 310UL) && is_short(src, src_len, p + 1, 565UL)) {
                p += 2;
                while (p < src_len && !is_short(src, src_len, p, 311UL)) {
                    unsigned char lt;
                    if (is_short(src, src_len, p, 312UL)) {
                        p++;
                        continue;
                    }
                    if (parse_valtype(src[p], &lt) != 0 || f.nlocals >= 4096) {
                        fprintf(stderr, "asm error: bad local or overflow (%d) in '%s'\n", f.nlocals, mname);
                        mod_free(&m);
                        return -1;
                    }
                    f.locals[f.nlocals++] = lt;
                    p++;
                }
                if (!is_short(src, src_len, p, 311UL)) {
                    fprintf(stderr, "asm error: unclosed locals in '%s'\n", mname);
                    mod_free(&m);
                    return -1;
                }
                p++;
            }

            f.body_start = p;
            depth = 1;
            while (p < src_len && depth > 0) {
                if (is_short(src, src_len, p, 260UL)) depth++;
                else if (is_short(src, src_len, p, 261UL)) {
                    depth--;
                    if (depth == 0) break;
                }
                p++;
            }
            if (depth != 0) {
                fprintf(stderr, "asm error: unclosed func '%s'\n", mname);
                mod_free(&m);
                return -1;
            }
            f.body_end = p;
            p++; /* consume 261 */

            f.type_idx = add_type(&m, ptypes, f.nparams, rtypes, nr);
            if (f.type_idx < 0) {
                mod_free(&m);
                return -1;
            }
            if (strcmp(f.name, "__ctb_capability_yield") == 0) {
                f.is_yield = 1;
                m.yield_func_idx = m.nfuncs;
                m.yield_type_idx = f.type_idx;
            }
            if (add_func(&m, f) < 0) {
                mod_free(&m);
                return -1;
            }
        } else {
            size_t k;
            fprintf(stderr, "asm error: unknown member value for '%s' at %lu:",
                    mname, (unsigned long)p);
            for (k = (p > 4 ? p - 4 : 0); k < src_len && k < p + 12; k++) {
                fprintf(stderr, " ");
                cp_print(src[k], stderr);
            }
            fprintf(stderr, "\n");
            mod_free(&m);
            return -1;
        }

        if (!is_short(src, src_len, p, 515UL)) {
            fprintf(stderr, "asm error: expected 515 after member '%s'\n", mname);
            mod_free(&m);
            return -1;
        }
        p++;
    }

    shift = (m.yield_func_idx >= 0) ? 1 : 0;
    if (out_has_yield) *out_has_yield = (m.yield_func_idx >= 0) ? 1 : 0;
    if (out_data_end) *out_data_end = m.data_cursor;

    /* Emit Wasm binary header */
    bb_clear(out);
    bb_push(out, 0x00); bb_push(out, 0x61); bb_push(out, 0x73); bb_push(out, 0x6d);
    bb_push(out, 0x01); bb_push(out, 0x00); bb_push(out, 0x00); bb_push(out, 0x00);

    bb_init(&sec);

    /* Section 1: Type */
    bb_clear(&sec);
    bb_append_uleb(&sec, (unsigned long)m.ntypes);
    for (i = 0; i < m.ntypes; i++) {
        asm_type_t *t;
        t = &m.types[i];
        bb_push(&sec, 0x60);
        bb_append_uleb(&sec, (unsigned long)t->nparams);
        if (t->nparams > 0) bb_append(&sec, t->params, (size_t)t->nparams);
        bb_append_uleb(&sec, (unsigned long)t->nresults);
        if (t->nresults > 0) bb_append(&sec, t->results, (size_t)t->nresults);
    }
    write_section(out, 1, &sec);

    /* Section 2: Import (if __ctb_capability_yield present) */
    if (m.yield_func_idx >= 0) {
        bb_clear(&sec);
        bb_append_uleb(&sec, 1UL);
        write_wasm_name(&sec, "env");
        write_wasm_name(&sec, "__ctb_capability_yield");
        bb_push(&sec, 0x00); /* func */
        bb_append_uleb(&sec, (unsigned long)m.yield_type_idx);
        write_section(out, 2, &sec);
    }

    /* Section 3: Function */
    bb_clear(&sec);
    bb_append_uleb(&sec, (unsigned long)m.nfuncs);
    for (i = 0; i < m.nfuncs; i++) {
        bb_append_uleb(&sec, (unsigned long)m.funcs[i].type_idx);
    }
    write_section(out, 3, &sec);

    /* Section 5: Memory */
    pages = (m.data_cursor + 65535UL) / 65536UL;
    if (pages < 1UL) pages = 1UL;
    bb_clear(&sec);
    bb_append_uleb(&sec, 1UL);
    bb_push(&sec, 0x00); /* no max */
    bb_append_uleb(&sec, pages);
    write_section(out, 5, &sec);

    /* Section 6: Global */
    if (m.nglobals > 0) {
        bb_clear(&sec);
        bb_append_uleb(&sec, (unsigned long)m.nglobals);
        for (i = 0; i < m.nglobals; i++) {
            asm_global_t *g;
            g = &m.globals[i];
            bb_push(&sec, g->type);
            bb_push(&sec, (unsigned char)(g->is_mut ? 1 : 0));
            if (g->is_data_offset) {
                bb_push(&sec, 0x41); /* i32.*/
                bb_append_sleb(&sec, (long)g->init_u32_lo);
            } else if (g->type == 0x7f) {
                bb_push(&sec, 0x41);
                bb_append_sleb_cp(&sec, g->init_neg, g->init_mag);
            } else if (g->type == 0x7e) {
                bb_push(&sec, 0x42);
                bb_append_sleb_cp(&sec, g->init_neg, g->init_mag);
            } else if (g->type == 0x7d) {
                bb_push(&sec, 0x43);
                bb_append(&sec, g->init_mag.b, 4);
            } else if (g->type == 0x7c) {
                bb_push(&sec, 0x44);
                bb_append(&sec, g->init_mag.b, 8);
            } else {
                bb_push(&sec, 0x41);
                bb_push(&sec, 0x00);
            }
            bb_push(&sec, 0x0b);
        }
        write_section(out, 6, &sec);
    }

    /* Section 7: Export (memory + all globals + all funcs) */
    bb_clear(&sec);
    bb_append_uleb(&sec, (unsigned long)(1 + m.nglobals + m.nfuncs));
    write_wasm_name(&sec, "memory");
    bb_push(&sec, 0x02);
    bb_append_uleb(&sec, 0UL);
    for (i = 0; i < m.nglobals; i++) {
        write_wasm_name(&sec, m.globals[i].name);
        bb_push(&sec, 0x03);
        bb_append_uleb(&sec, (unsigned long)i);
    }
    for (i = 0; i < m.nfuncs; i++) {
        int idx;
        idx = m.funcs[i].is_yield ? 0 : (i + shift);
        write_wasm_name(&sec, m.funcs[i].name);
        bb_push(&sec, 0x00);
        bb_append_uleb(&sec, (unsigned long)idx);
    }
    write_section(out, 7, &sec);

    /* Section 10: Code */
    bb_clear(&sec);
    bb_append_uleb(&sec, (unsigned long)m.nfuncs);
    for (i = 0; i < m.nfuncs; i++) {
        bytebuf_t body;
        bb_init(&body);
        if (m.funcs[i].is_yield) {
            /* Replace stub body with call import 0; end */
            bb_push(&body, 0x00); /* 0 locals */
            bb_push(&body, 0x10); /* call */
            bb_append_uleb(&body, 0UL);
            bb_push(&body, 0x0b); /* end */
        } else {
            if (emit_func_body(&m, &m.funcs[i], src, src_len, &body) != 0) {
                bb_free(&body);
                bb_free(&sec);
                mod_free(&m);
                return -1;
            }
        }
        bb_append_uleb(&sec, (unsigned long)body.len);
        bb_append(&sec, body.data, body.len);
        bb_free(&body);
    }
    write_section(out, 10, &sec);

    /* Section 11: Data */
    if (m.ndatas > 0) {
        bb_clear(&sec);
        bb_append_uleb(&sec, (unsigned long)m.ndatas);
        for (i = 0; i < m.ndatas; i++) {
            bb_push(&sec, 0x00); /* active, mem 0 */
            bb_push(&sec, 0x41); /* i32.offset */
            bb_append_sleb(&sec, (long)m.datas[i].offset);
            bb_push(&sec, 0x0b);
            bb_append_uleb(&sec, (unsigned long)m.datas[i].len);
            if (m.datas[i].len > 0) {
                bb_append(&sec, m.datas[i].bytes, m.datas[i].len);
            }
        }
        write_section(out, 11, &sec);
    }

    bb_free(&sec);

    if (verbose) {
        fprintf(stderr, "[asm] %d funcs, %d globals, %d data segs (end=%lu), %lu bytes wasm%s\n",
                m.nfuncs, m.nglobals, m.ndatas, m.data_cursor,
                (unsigned long)out->len,
                (m.yield_func_idx >= 0) ? ", yield imported" : "");
    }

    mod_free(&m);
    return 0;
}
