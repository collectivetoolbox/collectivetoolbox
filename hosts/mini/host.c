#define WASMRT_IMPLEMENTATION
#include "wasmrt.h"
#include "compat.h"
#include "dctf.h"
#include "graph.h"
#include "wasm_asm.h"
#include "host.h"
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

/* Dc document execution host built on vendored wasmrt. */

typedef struct active_ctx {
    dc_host_t *host;
    wasm_module *mod;
    wasm_instance *inst;
    int heap_global_idx;
    unsigned long data_end;
    char *label;
    int error;
    struct active_ctx *prev;
} active_ctx_t;

static active_ctx_t *g_ctx = C_NULL;

static unsigned long align8(x)
unsigned long x;
{
    return (x + 7UL) & ~7UL;
}

static unsigned long read_u32_le(p)
unsigned char *p;
{
    return (unsigned long)p[0] |
           ((unsigned long)p[1] << 8) |
           ((unsigned long)p[2] << 16) |
           ((unsigned long)p[3] << 24);
}

static int write_u32_le(p, v)
unsigned char *p;
unsigned long v;
{
    p[0] = (unsigned char)(v & 0xffUL);
    p[1] = (unsigned char)((v >> 8) & 0xffUL);
    p[2] = (unsigned char)((v >> 16) & 0xffUL);
    p[3] = (unsigned char)((v >> 24) & 0xffUL);
    return 0;
}

static int ensure_mem(inst, need)
wasm_instance *inst;
unsigned long need;
{
    char *c_mset();
    size_t pages;
    size_t new_size;
    unsigned char *nd;
    if ((size_t)need <= inst->mem.size) return 0;
    pages = ((size_t)need + WASM_PAGE_SIZE - 1) / WASM_PAGE_SIZE;
    new_size = pages * WASM_PAGE_SIZE;
    if (new_size > WASM_MAX_MEMORY) {
        fprintf(stderr, "host error: memory limit exceeded (need %lu)\n", need);
        return -1;
    }
    nd = (unsigned char *)realloc(inst->mem.data, new_size);
    if (!nd) return -1;
    c_mset(nd + inst->mem.size, 0, (int)(new_size - inst->mem.size));
    inst->mem.data = nd;
    inst->mem.size = new_size;
    inst->mem.capacity = new_size;
    return 0;
}

static int find_global_export(mod, name)
wasm_module *mod;
char *name;
{
    int i;
    for (i = 0; i < mod->export_count; i++) {
        if (mod->exports[i].kind == ext_global &&
            c_scmp(mod->exports[i].name, name) == 0) {
            return mod->exports[i].index;
        }
    }
    return -1;
}

static unsigned long get_heap_ptr(ctx)
active_ctx_t *ctx;
{
    if (ctx->heap_global_idx < 0) return 0UL;
    return (unsigned long)(uint32_t)ctx->inst->globals[ctx->heap_global_idx].val.i32;
}

static int set_heap_ptr(ctx, v)
active_ctx_t *ctx;
unsigned long v;
{
    if (ctx->heap_global_idx < 0) return 0;
    ctx->inst->globals[ctx->heap_global_idx].val.i32 = (int32_t)(uint32_t)v;
    return 0;
}

static int write_file_bytes(path, data, len)
char *path;
char *data;
int len;
{
    C_FILE *c_open();
    C_FILE *fp;
    fp = c_open(path, "wb");
    if (!fp) return -1;
    if (len > 0 && c_write(fp, data, len) != len) {
        c_close(fp);
        return -1;
    }
    c_close(fp);
    return 0;
}

static int parse_hex_line(s, out)
char *s;
bytebuf_t *out;
{
    int hi;
    int d;
    int c;
    hi = -1;
    while (*s) {
        c = *s++ & 0377;
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n') continue;
        if (c >= '0' && c <= '9') d = c - '0';
        else if (c >= 'a' && c <= 'f') d = 10 + (c - 'a');
        else if (c >= 'A' && c <= 'F') d = 10 + (c - 'A');
        else return -1;
        if (hi < 0) hi = d;
        else {
            if (bb_push(out, ((hi << 4) | d) & 0377) != 0) return -1;
            hi = -1;
        }
    }
    return (hi < 0) ? 0 : -1;
}

static int prompt_interactive_answer(req_cps, req_len, reply_bytes)
cp_t *req_cps;
int req_len;
bytebuf_t *reply_bytes;
{
    char line[4096];
    fprintf(stderr, "\n[interactive] host request (%d codepoints):\n  ", req_len);
    if (req_len > 40) {
        cp_pseq(req_cps, 40, stderr);
        fprintf(stderr, " ...");
    } else {
        cp_pseq(req_cps, req_len, stderr);
    }
    fprintf(stderr, "\nEnter reply hex bytes (empty line = use auto/default, 'q' = abort): ");
    fflush(stderr);
    if (!fgets(line, sizeof(line), stdin)) return -1;
    if (line[0] == 'q' && (line[1] == '\n' || line[1] == '\0')) return -1;
    if (line[0] == '\n' || line[0] == '\r' || line[0] == '\0') return 1;
    return parse_hex_line(line, reply_bytes);
}

static int is_error_frame(cps, len)
cp_t *cps;
int len;
{
    int a;
    int b;
    if (len >= 2 && cp_is_short(&cps[0], &a) && a == 552 &&
        cp_is_short(&cps[len - 1], &b) && b == 553) {
        return 1;
    }
    return 0;
}

static int memo_hash(kind, a, a_len, b, b_len)
int kind;
char *a;
int a_len;
char *b;
int b_len;
{
    unsigned int h;
    int i;
    h = 2166136261U;
    h ^= (unsigned int)(kind & 0377);
    h *= 16777619U;
    for (i = 0; i < a_len; i++) {
        h ^= (unsigned int)(a[i] & 0377);
        h *= 16777619U;
    }
    h ^= 255U;
    h *= 16777619U;
    for (i = 0; i < b_len; i++) {
        h ^= (unsigned int)(b[i] & 0377);
        h *= 16777619U;
    }
    return (int)(h & 0x7fffffffU);
}

static int memo_free(h)
dc_host_t *h;
{
    int i;
    memo_entry_t *e;
    memo_entry_t *nxt;
    if (!h->h_mbuck) return 0;
    for (i = 0; i < h->h_mnbuck; i++) {
        e = h->h_mbuck[i];
        while (e) {
            nxt = e->mk_next;
            if (e->mk_a) c_free(e->mk_a);
            if (e->mk_b) c_free(e->mk_b);
            if (e->mk_val) c_free(e->mk_val);
            c_free(e);
            e = nxt;
        }
    }
    c_free(h->h_mbuck);
    h->h_mbuck = C_NULL;
    h->h_mnbuck = 0;
    return 0;
}

static int memo_lookup(h, kind, a, a_len, b, b_len, out)
dc_host_t *h;
int kind;
char *a;
int a_len;
char *b;
int b_len;
bytebuf_t *out;
{
    int hash;
    int idx;
    memo_entry_t *e;
    if (!h->h_mbuck || h->h_mnbuck == 0) return 0;
    hash = memo_hash(kind, a, a_len, b, b_len);
    idx = hash % h->h_mnbuck;
    for (e = h->h_mbuck[idx]; e; e = e->mk_next) {
        if ((e->mk_kind & 0377) == kind && e->mk_hash == hash &&
            e->mk_alen == a_len && e->mk_blen == b_len &&
            (a_len == 0 || c_mcmp(e->mk_a, a, a_len) == 0) &&
            (b_len == 0 || c_mcmp(e->mk_b, b, b_len) == 0)) {
            bb_clear(out);
            if (e->mk_vlen > 0 && bb_app(out, e->mk_val, e->mk_vlen) != 0) {
                return -1;
            }
            h->h_mhit++;
            return 1;
        }
    }
    h->h_mmiss++;
    return 0;
}

static int memo_insert(h, kind, a, a_len, b, b_len, val, val_len)
dc_host_t *h;
int kind;
char *a;
int a_len;
char *b;
int b_len;
char *val;
int val_len;
{
    char *c_calloc();
    char *c_alloc();
    char *c_mcpy();
    int hash;
    int idx;
    memo_entry_t *e;
    if (!h->h_mbuck) {
        h->h_mnbuck = 1024;
        h->h_mbuck = c_calloc(h->h_mnbuck, sizeof *h->h_mbuck);
        if (!h->h_mbuck) {
            h->h_mnbuck = 0;
            return 0;
        }
    }
    hash = memo_hash(kind, a, a_len, b, b_len);
    idx = hash % h->h_mnbuck;
    for (e = h->h_mbuck[idx]; e; e = e->mk_next) {
        if ((e->mk_kind & 0377) == kind && e->mk_hash == hash &&
            e->mk_alen == a_len && e->mk_blen == b_len &&
            (a_len == 0 || c_mcmp(e->mk_a, a, a_len) == 0) &&
            (b_len == 0 || c_mcmp(e->mk_b, b, b_len) == 0)) {
            return 0;
        }
    }
    e = c_calloc(1, sizeof *e);
    if (!e) return 0;
    e->mk_kind = kind;
    e->mk_hash = hash;
    e->mk_alen = a_len;
    e->mk_blen = b_len;
    e->mk_vlen = val_len;
    if (a_len > 0) {
        e->mk_a = c_alloc(a_len);
        if (!e->mk_a) { c_free(e); return 0; }
        c_mcpy(e->mk_a, a, a_len);
    }
    if (b_len > 0) {
        e->mk_b = c_alloc(b_len);
        if (!e->mk_b) { c_free(e->mk_a); c_free(e); return 0; }
        c_mcpy(e->mk_b, b, b_len);
    }
    if (val_len > 0) {
        e->mk_val = c_alloc(val_len);
        if (!e->mk_val) { c_free(e->mk_a); c_free(e->mk_b); c_free(e); return 0; }
        c_mcpy(e->mk_val, val, val_len);
    }
    e->mk_next = h->h_mbuck[idx];
    h->h_mbuck[idx] = e;
    return 0;
}

static int host_run_wasm_module();

static int service_request(h, req_bytes, req_len, reply_bytes)
dc_host_t *h;
char *req_bytes;
int req_len;
bytebuf_t *reply_bytes;
{
    cpbuf_t req_cps;
    cpbuf_t resp_cps;
    int p;
    int n;
    int rc;

    cb_init(&req_cps);
    cb_init(&resp_cps);
    bb_clear(reply_bytes);

    if (dt_deca(req_bytes, req_len, &req_cps) != 0) {
        fprintf(stderr, "host error: failed to decode service request (%d bytes)\n", req_len);
        cb_free(&req_cps);
        cb_free(&resp_cps);
        return -1;
    }

    if (h->h_verb) {
        fprintf(stderr, "[req] (depth=%d, %d bytes, %d cps): ",
                h->h_depth, req_len, req_cps.clen);
        if (req_cps.clen > 24) {
            cp_pseq(req_cps.cdata, 24, stderr);
            fprintf(stderr, " ...");
        } else {
            cp_pseq(req_cps.cdata, req_cps.clen, stderr);
        }
        fprintf(stderr, "\n");
    }

    if (is_error_frame(req_cps.cdata, req_cps.clen)) {
        fprintf(stderr, "host error: guest emitted error frame: ");
        cp_pseq(req_cps.cdata, req_cps.clen, stderr);
        fprintf(stderr, "\n");
        cb_free(&req_cps);
        cb_free(&resp_cps);
        return -1;
    }

    if (h->h_inter) {
        int irc;
        irc = prompt_interactive_answer(req_cps.cdata, req_cps.clen, reply_bytes);
        if (irc == 0) {
            cb_free(&req_cps);
            cb_free(&resp_cps);
            return 0;
        }
        if (irc < 0) {
            cb_free(&req_cps);
            cb_free(&resp_cps);
            return -1;
        }
    }

    p = 0;
    if (p + 3 <= req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1938) {
        p = p + 3;
    }

    rc = -1;
    if (p < req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1961) {
        rc = grp_qry(h->h_grp, req_cps.cdata, req_cps.clen, &resp_cps);
        if (rc == 0) {
            rc = dt_enca(resp_cps.cdata, resp_cps.clen, reply_bytes);
        }
    } else if (p < req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1940) {
        int mp;
        int mod_end;
        int depth;
        cpbuf_t sub_in;
        bytebuf_t sub_in_bytes;
        bytebuf_t sub_out_bytes;
        cpbuf_t sub_out_cps;

        mp = p + 1;
        if (mp < req_cps.clen && cp_is_short(&req_cps.cdata[mp], &n) && n == 1927) {
            depth = 1;
            mp++;
            while (mp < req_cps.clen && depth > 0) {
                if (cp_is_short(&req_cps.cdata[mp], &n) && n == 1927) depth++;
                else if (cp_is_short(&req_cps.cdata[mp], &n) && n == 1928) depth--;
                mp++;
            }
        }
        mod_end = mp;
        cb_init(&sub_in);
        bb_init(&sub_in_bytes);
        bb_init(&sub_out_bytes);
        cb_init(&sub_out_cps);

        if (dc_rstr(req_cps.cdata, req_cps.clen, &mp, &sub_in) == 0 &&
            dt_enca(sub_in.cdata, sub_in.clen, &sub_in_bytes) == 0) {
            cpbuf_t sub_expanded;
            bytebuf_t sub_wasm;
            int sub_has_yield;
            int sub_data_end;
            sub_has_yield = 0;
            sub_data_end = 32;
            cb_init(&sub_expanded);
            bb_init(&sub_wasm);
            if (grp_exws(h->h_grp, req_cps.cdata + p + 1,
                         mod_end - (p + 1), C_NULL,
                         &sub_expanded) == 0 &&
                wa_asm(sub_expanded.cdata, sub_expanded.clen,
                       &sub_wasm, &sub_has_yield, &sub_data_end,
                       h->h_verb) == 0) {
                int mrc;
                mrc = 0;
                if (!h->h_inter) {
                    mrc = memo_lookup(h, 2, sub_wasm.data, sub_wasm.len,
                                      sub_in_bytes.data, sub_in_bytes.len,
                                      &sub_out_bytes);
                }
                if (mrc == 1) {
                    if (h->h_verb) {
                        fprintf(stderr, "[memo] hit 1940-sub (%d wasm, %d in -> %d out)\n",
                                sub_wasm.len, sub_in_bytes.len, sub_out_bytes.len);
                    }
                    if (dt_deca(sub_out_bytes.data, sub_out_bytes.len, &sub_out_cps) == 0 &&
                        dc_wstr(sub_out_cps.cdata, sub_out_cps.clen, &resp_cps) == 0 &&
                        dt_enca(resp_cps.cdata, resp_cps.clen, reply_bytes) == 0) {
                        rc = 0;
                    }
                } else if (mrc == 0 &&
                           hst_rwb(h, "1940-sub",
                                   sub_wasm.data, sub_wasm.len,
                                   sub_data_end,
                                   sub_in_bytes.data, sub_in_bytes.len,
                                   &sub_out_bytes) == 0) {
                    if (!h->h_inter) {
                        memo_insert(h, 2, sub_wasm.data, sub_wasm.len,
                                    sub_in_bytes.data, sub_in_bytes.len,
                                    sub_out_bytes.data, sub_out_bytes.len);
                    }
                    if (dt_deca(sub_out_bytes.data, sub_out_bytes.len, &sub_out_cps) == 0 &&
                        dc_wstr(sub_out_cps.cdata, sub_out_cps.clen, &resp_cps) == 0 &&
                        dt_enca(resp_cps.cdata, resp_cps.clen, reply_bytes) == 0) {
                        rc = 0;
                    }
                }
            } else {
                fprintf(stderr, "host error: failed to assemble 1940-sub (%d cps): ",
                        mod_end - (p + 1));
                cp_pseq(req_cps.cdata + p + 1,
                        (mod_end - (p + 1)) > 24 ? 24 : (mod_end - (p + 1)),
                        stderr);
                fprintf(stderr, "\n");
            }
            cb_free(&sub_expanded);
            bb_free(&sub_wasm);
        }
        cb_free(&sub_in);
        bb_free(&sub_in_bytes);
        bb_free(&sub_out_bytes);
        cb_free(&sub_out_cps);
    } else if (p < req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1939) {
        if (h->h_noaq) {
            fprintf(stderr, "host error: 1939 requested but --no-active-query set\n");
        } else if (hst_eaq(h) == 0) {
            int mrc;
            mrc = 0;
            if (!h->h_inter) {
                mrc = memo_lookup(h, 1, req_bytes, req_len, C_NULL, 0, reply_bytes);
            }
            if (mrc == 1) {
                rc = 0;
            } else if (mrc == 0) {
                rc = host_run_wasm_module(h, "1939-query",
                                          (wasm_module *)h->h_aqmod,
                                          256UL,
                                          req_bytes, req_len,
                                          reply_bytes);
                if (rc == 0 && !h->h_inter) {
                    memo_insert(h, 1, req_bytes, req_len, C_NULL, 0,
                                reply_bytes->data, reply_bytes->len);
                }
            }
        }
    } else if (h->h_hasda) {
        rc = bb_app(reply_bytes, h->h_dans.data, h->h_dans.len);
    } else {
        fprintf(stderr, "host error: unhandled service request: ");
        cp_pseq(req_cps.cdata, req_cps.clen > 16 ? 16 : req_cps.clen, stderr);
        fprintf(stderr, "\n");
        rc = -1;
    }

    if (h->h_verb && rc == 0) {
        fprintf(stderr, "[resp] (depth=%d, %d bytes)\n", h->h_depth, reply_bytes->len);
    }

    cb_free(&req_cps);
    cb_free(&resp_cps);
    return rc;
}

static int place_reply(ctx, reply, reply_len)
active_ctx_t *ctx;
char *reply;
int reply_len;
{
    char *c_mcpy();
    unsigned long in_ptr, in_len, out_ptr, out_len;
    unsigned long cur_heap, base, new_ptr;

    in_ptr = read_u32_le(ctx->inst->mem.data + 0);
    in_len = read_u32_le(ctx->inst->mem.data + 4);
    out_ptr = read_u32_le(ctx->inst->mem.data + 8);
    out_len = read_u32_le(ctx->inst->mem.data + 12);
    cur_heap = get_heap_ptr(ctx);

    base = 256UL;
    if (ctx->data_end > base) base = ctx->data_end;
    if (in_ptr + in_len > base) base = in_ptr + in_len;
    if (out_ptr + out_len > base) base = out_ptr + out_len;
    if (cur_heap > base) base = cur_heap;

    new_ptr = align8(base);
    if (ensure_mem(ctx->inst, new_ptr + (unsigned long)reply_len + 8UL) != 0) {
        return -1;
    }
    if (reply_len > 0) {
        c_mcpy(ctx->inst->mem.data + new_ptr, reply, reply_len);
    }
    write_u32_le(ctx->inst->mem.data + 0, new_ptr);
    write_u32_le(ctx->inst->mem.data + 4, (unsigned long)reply_len);
    write_u32_le(ctx->inst->mem.data + 12, 0UL);
    set_heap_ptr(ctx, align8(new_ptr + (unsigned long)reply_len));
    return 0;
}

static wasm_val host_capability_yield(inst, args, argc)
wasm_instance *inst;
wasm_val *args;
int argc;
{
    active_ctx_t *ctx;
    unsigned long out_ptr, out_len;
    bytebuf_t reply;
    wasm_val r;

    (void)inst;
    (void)args;
    (void)argc;
    r.type = val_i32;
    r.val.i32 = 0;

    ctx = g_ctx;
    if (!ctx) return r;

    ctx->host->h_tyld++;
    out_ptr = read_u32_le(ctx->inst->mem.data + 8);
    out_len = read_u32_le(ctx->inst->mem.data + 12);

    if (ctx->host->h_verb) {
        fprintf(stderr, "[yield] %s (depth=%d, out_ptr=%lu, out_len=%lu)\n",
                ctx->label, ctx->host->h_depth, out_ptr, out_len);
    }

    if (out_ptr + out_len > (unsigned long)ctx->inst->mem.size) {
        fprintf(stderr, "host error: yield output out of bounds\n");
        ctx->error = 1;
        return r;
    }

    bb_init(&reply);
    if (service_request(ctx->host, (char *)(ctx->inst->mem.data + out_ptr), (int)out_len, &reply) != 0) {
        ctx->error = 1;
        bb_free(&reply);
        return r;
    }
    if (place_reply(ctx, reply.data, reply.len) != 0) {
        ctx->error = 1;
        bb_free(&reply);
        return r;
    }
    bb_free(&reply);
    return r;
}

int hst_init(h, g)
dc_host_t *h;
graph_t *g;
{
    char *c_mset();
    c_mset(h, 0, sizeof *h);
    h->h_grp = g;
    h->h_mdep = 16;
    h->h_mstp = 100000;
    bb_init(&h->h_dans);
    bb_init(&h->h_aqwasm);
    return 0;
}

int hst_free(h)
dc_host_t *h;
{
    if (h->h_verb) {
        fprintf(stderr, "[memo] hits=%d misses=%d\n", h->h_mhit, h->h_mmiss);
    }
    memo_free(h);
    bb_free(&h->h_dans);
    bb_free(&h->h_aqwasm);
    free(h->h_aqmod);
    h->h_aqmod = C_NULL;
    return 0;
}

static int host_run_wasm_module(h, label, mod, data_end, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
wasm_module *mod;
unsigned long data_end;
char *in_bytes;
int in_len;
bytebuf_t *out_bytes;
{
    char *c_calloc();
    char *c_mcpy();
    wasm_instance *inst;
    wasm_err err;
    int step_fn;
    int heap_idx;
    unsigned long in_ptr, out_ptr, reserve, base;
    active_ctx_t ctx;
    active_ctx_t *saved_ctx;
    int steps;
    int rc;

    if (h->h_depth >= h->h_mdep) {
        fprintf(stderr, "host error: max execution depth %d exceeded\n", h->h_mdep);
        return -1;
    }

    inst = (wasm_instance *)calloc(1, sizeof(wasm_instance));
    if (!inst) return -1;

    wasm_instance_add_host(inst, "env", "__ctb_capability_yield", host_capability_yield, -1);

    err = wasm_instance_init(inst, mod);
    if (err != wasm_ok) {
        fprintf(stderr, "host error: wasm_instance_init failed (%d) for %s\n", (int)err, label);
        wasm_instance_free(inst);
        free(inst);
        return -1;
    }

    step_fn = wasm_find_export(mod, "step", ext_func);
    if (step_fn < 0) {
        fprintf(stderr, "host error: module %s does not export step()\n", label);
        wasm_instance_free(inst);
        free(inst);
        return -1;
    }

    heap_idx = find_global_export(mod, "__heap_ptr");

    base = 256UL;
    if (data_end > base) base = data_end;
    if (heap_idx >= 0) {
        unsigned long hp;
        hp = (unsigned long)(uint32_t)inst->globals[heap_idx].val.i32;
        if (hp > base) base = hp;
    }
    in_ptr = align8(base);
    out_ptr = align8(in_ptr + (unsigned long)in_len);
    reserve = (unsigned long)in_len * 2UL;
    if (reserve < 4096UL) reserve = 4096UL;

    if (ensure_mem(inst, out_ptr + reserve) != 0) {
        wasm_instance_free(inst);
        free(inst);
        return -1;
    }
    if (in_len > 0) {
        c_mcpy(inst->mem.data + in_ptr, in_bytes, in_len);
    }
    write_u32_le(inst->mem.data + 0, in_ptr);
    write_u32_le(inst->mem.data + 4, (unsigned long)in_len);
    write_u32_le(inst->mem.data + 8, out_ptr);
    write_u32_le(inst->mem.data + 12, 0UL);
    c_mcpy(inst->mem.data + 16, h->h_grp->wm.b, 16);

    if (heap_idx >= 0) {
        inst->globals[heap_idx].val.i32 = (int32_t)(uint32_t)(out_ptr + reserve);
    }

    ctx.host = h;
    ctx.mod = mod;
    ctx.inst = inst;
    ctx.heap_global_idx = heap_idx;
    ctx.data_end = data_end;
    ctx.label = label;
    ctx.error = 0;
    ctx.prev = g_ctx;
    saved_ctx = g_ctx;
    g_ctx = &ctx;
    h->h_depth++;

    bb_clear(out_bytes);
    rc = 0;
    for (steps = 0; steps < h->h_mstp; steps++) {
        wasm_val res[1];
        unsigned long cur_out_ptr, cur_out_len;
        res[0].type = val_i32;
        res[0].val.i32 = 0;

        err = wasm_instance_call(inst, step_fn, C_NULL, 0, res, 1);
        h->h_tstep++;

        if (ctx.error) {
            rc = -1;
            break;
        }
        if (err != wasm_ok) {
            fprintf(stderr, "host error: trap in %s step() (err=%d, step=%d)\n",
                    label, (int)err, steps);
            rc = -1;
            break;
        }

        cur_out_ptr = read_u32_le(inst->mem.data + 8);
        cur_out_len = read_u32_le(inst->mem.data + 12);
        if (cur_out_ptr + cur_out_len > (unsigned long)inst->mem.size) {
            fprintf(stderr, "host error: output slice out of bounds in %s\n", label);
            rc = -1;
            break;
        }

        if (h->h_verb) {
            fprintf(stderr, "[step] %s #%d -> %d (out_len=%lu, mem=%lu)\n",
                    label, steps, res[0].val.i32, cur_out_len,
                    (unsigned long)inst->mem.size);
        }

        if (res[0].val.i32 == 0) {
            if (cur_out_len > 0) {
                bb_app(out_bytes, (char *)(inst->mem.data + cur_out_ptr), (int)cur_out_len);
            }
            break;
        } else if (res[0].val.i32 == 1) {
            if (cur_out_len > 0) {
                bb_app(out_bytes, (char *)(inst->mem.data + cur_out_ptr), (int)cur_out_len);
            }
            write_u32_le(inst->mem.data + 12, 0UL);
        } else if (res[0].val.i32 == 2) {
            bytebuf_t reply;
            bb_init(&reply);
            if (service_request(h, (char *)(inst->mem.data + cur_out_ptr), (int)cur_out_len, &reply) != 0 ||
                place_reply(&ctx, reply.data, reply.len) != 0) {
                bb_free(&reply);
                rc = -1;
                break;
            }
            bb_free(&reply);
        } else {
            fprintf(stderr, "host error: unexpected step() return value %d in %s\n",
                    res[0].val.i32, label);
            rc = -1;
            break;
        }
    }
    if (steps >= h->h_mstp) {
        fprintf(stderr, "host error: max steps (%d) exceeded in %s\n", h->h_mstp, label);
        rc = -1;
    }

    h->h_depth--;
    g_ctx = saved_ctx;
    wasm_instance_free(inst);
    free(inst);
    return rc;
}

int hst_rwb(h, label, wasm_bytes, wasm_len, data_end, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
char *wasm_bytes;
int wasm_len;
int data_end;
char *in_bytes;
int in_len;
bytebuf_t *out_bytes;
{
    char *c_calloc();
    wasm_module *mod;
    wasm_err err;
    int rc;

    mod = (wasm_module *)calloc(1, sizeof(wasm_module));
    if (!mod) return -1;

    err = wasm_module_load(mod, (const uint8_t *)wasm_bytes, (size_t)wasm_len);
    if (err != wasm_ok) {
        fprintf(stderr, "host error: wasm_module_load failed (%d) for %s\n", (int)err, label);
        free(mod);
        return -1;
    }

    rc = host_run_wasm_module(h, label, mod, (unsigned long)data_end, in_bytes, in_len, out_bytes);
    free(mod);
    return rc;
}

int hst_rws(h, label, src, src_len, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
cp_t *src;
int src_len;
char *in_bytes;
int in_len;
bytebuf_t *out_bytes;
{
    bytebuf_t wasm;
    int has_yield;
    int data_end;
    int rc;

    bb_init(&wasm);
    has_yield = 0;
    data_end = 32;

    if (wa_asm(src, src_len, &wasm, &has_yield, &data_end, h->h_verb) != 0) {
        fprintf(stderr, "host error: failed to assemble module %s\n", label);
        bb_free(&wasm);
        return -1;
    }

    if (h->h_dkern && c_scmp(label, "kernel-1936") == 0) {
        write_file_bytes(h->h_dkern, wasm.data, wasm.len);
    }
    if (h->h_ddoc && c_scmp(label, "document") == 0) {
        write_file_bytes(h->h_ddoc, wasm.data, wasm.len);
    }

    rc = hst_rwb(h, label, wasm.data, wasm.len, data_end, in_bytes, in_len, out_bytes);
    bb_free(&wasm);
    return rc;
}

static int resolve_and_expand_fmt(h, fmt_num, out)
dc_host_t *h;
int fmt_num;
cpbuf_t *out;
{
    cp_t val_id;
    cp_t fmt_cp;
    cp_fmt(fmt_num, &fmt_cp);
    if (grp_rsrc(h->h_grp, &fmt_cp, C_NULL, &val_id) != 0) {
        fprintf(stderr, "host error: cannot resolve f%d\n", fmt_num);
        return -1;
    }
    return grp_exwm(h->h_grp, &val_id, C_NULL, out);
}

static int build_bundle_wrapper(r_cp, out)
cp_t *r_cp;
cpbuf_t *out;
{
    char *s_step;
    char *s_input;
    int i;
    cp_t t;
    s_step = "step";
    s_input = "input";
    cp_short(2192, &t); cb_push(out, &t); cp_short(316, &t);  cb_push(out, &t);
    cp_short(2203, &t); cb_push(out, &t); cp_short(518, &t);  cb_push(out, &t);
    cp_short(316, &t);  cb_push(out, &t); cp_short(2576, &t); cb_push(out, &t);
    cp_fmt(203, &t);    cb_push(out, &t); cp_short(270, &t);  cb_push(out, &t);
    for (i = 0; s_step[i]; i++) { cp_from_int(s_step[i] & 0377, &t); cb_push(out, &t); }
    cp_short(271, &t);  cb_push(out, &t); cp_short(2205, &t); cb_push(out, &t);
    cp_short(2576, &t); cb_push(out, &t); cp_fmt(203, &t);    cb_push(out, &t);
    cp_short(270, &t);  cb_push(out, &t);
    for (i = 0; s_input[i]; i++) { cp_from_int(s_input[i] & 0377, &t); cb_push(out, &t); }
    cp_short(271, &t);  cb_push(out, &t); cp_short(2211, &t); cb_push(out, &t);
    cb_push(out, r_cp);
    cp_short(2202, &t); cb_push(out, &t); cp_short(316, &t);  cb_push(out, &t);
    cp_short(270, &t);  cb_push(out, &t);
    for (i = 0; s_input[i]; i++) { cp_from_int(s_input[i] & 0377, &t); cb_push(out, &t); }
    cp_short(271, &t);  cb_push(out, &t); cp_short(2212, &t); cb_push(out, &t);
    cp_short(2204, &t); cb_push(out, &t); cp_short(2193, &t); cb_push(out, &t);
    return 0;
}

int hst_eaq(h)
dc_host_t *h;
{
    char *c_calloc();
    cpbuf_t bundler_src, compiler_src;
    bytebuf_t bundler_wasm, compiler_wasm;
    bytebuf_t stage_in[2];
    int b_end, c_end;
    int r_fmts[2];
    int ri;
    int has_yield;
    bytebuf_t cur, next;
    cpbuf_t qsrc;
    int rc;

    if (h->h_aqok) return 0;
    if (h->h_aqfail) return -1;
    if (h->h_aqbld) {
        fprintf(stderr, "host error: recursive active query bootstrap\n");
        return -1;
    }
    h->h_aqbld = 1;

    if (h->h_verb) {
        fprintf(stderr, "[boot] building 1939 active query program...\n");
    }

    cb_init(&bundler_src);
    cb_init(&compiler_src);
    bb_init(&bundler_wasm);
    bb_init(&compiler_wasm);
    bb_init(&stage_in[0]);
    bb_init(&stage_in[1]);
    bb_init(&cur);
    bb_init(&next);
    cb_init(&qsrc);

    rc = -1;
    if (resolve_and_expand_fmt(h, 1683, &bundler_src) != 0) goto done;
    if (resolve_and_expand_fmt(h, 1680, &compiler_src) != 0) goto done;
    if (wa_asm(bundler_src.cdata, bundler_src.clen, &bundler_wasm,
               &has_yield, &b_end, h->h_verb) != 0) goto done;
    if (wa_asm(compiler_src.cdata, compiler_src.clen, &compiler_wasm,
               &has_yield, &c_end, h->h_verb) != 0) goto done;

    r_fmts[0] = 1684;
    r_fmts[1] = 1681;
    for (ri = 0; ri < 2; ri++) {
        cpbuf_t wrap_cps;
        bytebuf_t wrap_bytes, bundled, compiled_bytes;
        cpbuf_t compiled_cps;
        cp_t rcp;
        cb_init(&wrap_cps);
        bb_init(&wrap_bytes);
        bb_init(&bundled);
        bb_init(&compiled_bytes);
        cb_init(&compiled_cps);

        cp_fmt(r_fmts[ri], &rcp);
        build_bundle_wrapper(&rcp, &wrap_cps);
        dt_enca(wrap_cps.cdata, wrap_cps.clen, &wrap_bytes);

        if (hst_rwb(h, "boot-bundler", bundler_wasm.data, bundler_wasm.len,
                    b_end, wrap_bytes.data, wrap_bytes.len, &bundled) == 0) {
            if (!h->h_inter) {
                memo_insert(h, 2, bundler_wasm.data, bundler_wasm.len,
                            wrap_bytes.data, wrap_bytes.len,
                            bundled.data, bundled.len);
            }
            if (hst_rwb(h, "boot-compiler", compiler_wasm.data, compiler_wasm.len,
                        c_end, bundled.data, bundled.len, &compiled_bytes) == 0) {
                if (!h->h_inter) {
                    memo_insert(h, 2, compiler_wasm.data, compiler_wasm.len,
                                bundled.data, bundled.len,
                                compiled_bytes.data, compiled_bytes.len);
                }
                if (dt_deca(compiled_bytes.data, compiled_bytes.len, &compiled_cps) == 0) {
                    int stage_end;
                    stage_end = 32;
                    wa_asm(compiled_cps.cdata, compiled_cps.clen, &stage_in[ri],
                           &has_yield, &stage_end, h->h_verb);
                }
            }
        }

        cb_free(&wrap_cps);
        bb_free(&wrap_bytes);
        bb_free(&bundled);
        bb_free(&compiled_bytes);
        cb_free(&compiled_cps);
    }

    if (stage_in[0].len == 0 || stage_in[1].len == 0) goto done;

    {
        cpbuf_t seed;
        cp_t t;
        cb_init(&seed);
        cp_short(264, &t);  cb_push(&seed, &t);
        cp_short(1939, &t); cb_push(&seed, &t);
        dt_enca(seed.cdata, seed.clen, &cur);
        cb_free(&seed);
    }

    if (hst_rwb(h, "q-1684", stage_in[0].data, stage_in[0].len,
                256, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1681", stage_in[1].data, stage_in[1].len,
                256, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1683", bundler_wasm.data, bundler_wasm.len,
                b_end, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1680", compiler_wasm.data, compiler_wasm.len,
                c_end, cur.data, cur.len, &next) != 0) goto done;

    if (dt_deca(next.data, next.len, &qsrc) != 0) goto done;
    if (wa_asm(qsrc.cdata, qsrc.clen, &h->h_aqwasm,
               &has_yield, &b_end, h->h_verb) != 0) goto done;

    {
        wasm_module *aq_mod;
        aq_mod = (wasm_module *)calloc(1, sizeof(wasm_module));
        if (!aq_mod) goto done;
        if (wasm_module_load(aq_mod, (const uint8_t *)h->h_aqwasm.data,
                             (size_t)h->h_aqwasm.len) != wasm_ok) {
            free(aq_mod);
            goto done;
        }
        free(h->h_aqmod);
        h->h_aqmod = (char *)aq_mod;
    }

    h->h_aqok = 1;
    rc = 0;
    if (h->h_verb) {
        fprintf(stderr, "[boot] active query ready (%d bytes wasm)\n", h->h_aqwasm.len);
    }

done:
    cb_free(&bundler_src);
    cb_free(&compiler_src);
    bb_free(&bundler_wasm);
    bb_free(&compiler_wasm);
    bb_free(&stage_in[0]);
    bb_free(&stage_in[1]);
    bb_free(&cur);
    bb_free(&next);
    cb_free(&qsrc);
    h->h_aqbld = 0;
    if (rc != 0) h->h_aqfail = 1;
    return rc;
}

int hst_rdoc(h, doc_bytes, doc_len, doc_input, doc_input_len, doc_output)
dc_host_t *h;
char *doc_bytes;
int doc_len;
char *doc_input;
int doc_input_len;
bytebuf_t *doc_output;
{
    cp_t kernel_val;
    cp_t k1936;
    cpbuf_t kernel_src;
    bytebuf_t kernel_out;
    cpbuf_t doc_wasm_src;
    int rc;

    cb_init(&kernel_src);
    bb_init(&kernel_out);
    cb_init(&doc_wasm_src);

    cp_short(1936, &k1936);
    if (grp_rsrc(h->h_grp, &k1936, C_NULL, &kernel_val) != 0) {
        fprintf(stderr, "host error: cannot resolve kernel 1936\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }
    if (grp_exwm(h->h_grp, &kernel_val, C_NULL, &kernel_src) != 0) {
        fprintf(stderr, "host error: cannot expand kernel 1936\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    if (h->h_verb) {
        fprintf(stderr, "[kernel] 1936 expanded to %d codepoints\n", kernel_src.clen);
    }

    rc = hst_rws(h, "kernel-1936",
                 kernel_src.cdata, kernel_src.clen,
                 doc_bytes, doc_len,
                 &kernel_out);
    if (rc != 0) {
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    if (dt_deca(kernel_out.data, kernel_out.len, &doc_wasm_src) != 0) {
        fprintf(stderr, "host error: kernel output is not valid DcTF\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    if (h->h_verb) {
        fprintf(stderr, "[doc] kernel returned %d codepoints of Wasm source\n", doc_wasm_src.clen);
    }

    rc = hst_rws(h, "document",
                 doc_wasm_src.cdata, doc_wasm_src.clen,
                 doc_input, doc_input_len,
                 doc_output);

    cb_free(&kernel_src);
    bb_free(&kernel_out);
    cb_free(&doc_wasm_src);
    return rc;
}
