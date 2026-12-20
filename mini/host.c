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

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "host.h"
#include "wasm_asm.h"

#define WASMRT_IMPLEMENTATION
#include "wasmrt.h"

typedef struct active_ctx {
    dc_host_t *host;
    wasm_module *mod;
    wasm_instance *inst;
    int heap_global_idx;
    unsigned long data_end;
    const char *label;
    int error;
    struct active_ctx *prev;
} active_ctx_t;

static active_ctx_t *g_ctx = NULL;

static unsigned long align8(unsigned long x) {
    return (x + 7UL) & ~7UL;
}

static unsigned long read_u32_le(const unsigned char *p) {
    return (unsigned long)p[0] |
           ((unsigned long)p[1] << 8) |
           ((unsigned long)p[2] << 16) |
           ((unsigned long)p[3] << 24);
}

static void write_u32_le(unsigned char *p, unsigned long v) {
    p[0] = (unsigned char)(v & 0xffUL);
    p[1] = (unsigned char)((v >> 8) & 0xffUL);
    p[2] = (unsigned char)((v >> 16) & 0xffUL);
    p[3] = (unsigned char)((v >> 24) & 0xffUL);
}

static int ensure_mem(wasm_instance *inst, unsigned long need) {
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
    memset(nd + inst->mem.size, 0, new_size - inst->mem.size);
    inst->mem.data = nd;
    inst->mem.size = new_size;
    inst->mem.capacity = new_size;
    return 0;
}

static int find_global_export(wasm_module *mod, const char *name) {
    int i;
    for (i = 0; i < mod->export_count; i++) {
        if (mod->exports[i].kind == ext_global &&
            strcmp(mod->exports[i].name, name) == 0) {
            return mod->exports[i].index;
        }
    }
    return -1;
}

static unsigned long get_heap_ptr(active_ctx_t *ctx) {
    if (ctx->heap_global_idx < 0) return 0UL;
    return (unsigned long)(uint32_t)ctx->inst->globals[ctx->heap_global_idx].val.i32;
}

static void set_heap_ptr(active_ctx_t *ctx, unsigned long v) {
    if (ctx->heap_global_idx < 0) return;
    ctx->inst->globals[ctx->heap_global_idx].val.i32 = (int32_t)(uint32_t)v;
}

static int write_file_bytes(const char *path, const unsigned char *data, size_t len) {
    FILE *fp;
    fp = fopen(path, "wb");
    if (!fp) return -1;
    if (len > 0 && fwrite(data, 1, len, fp) != len) {
        fclose(fp);
        return -1;
    }
    fclose(fp);
    return 0;
}

static int parse_hex_line(const char *s, bytebuf_t *out) {
    int hi;
    hi = -1;
    while (*s) {
        int d;
        char c;
        c = *s++;
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n') continue;
        if (c >= '0' && c <= '9') d = c - '0';
        else if (c >= 'a' && c <= 'f') d = 10 + (c - 'a');
        else if (c >= 'A' && c <= 'F') d = 10 + (c - 'A');
        else return -1;
        if (hi < 0) hi = d;
        else {
            if (bb_push(out, (unsigned char)((hi << 4) | d)) != 0) return -1;
            hi = -1;
        }
    }
    return (hi < 0) ? 0 : -1;
}

static int prompt_interactive_answer(const cp_t *req_cps, size_t req_len,
                                     bytebuf_t *reply_bytes) {
    char line[4096];
    fprintf(stderr, "\n[interactive] host request (%lu codepoints):\n  ",
            (unsigned long)req_len);
    if (req_len > 40) {
        cp_print_seq(req_cps, 40, stderr);
        fprintf(stderr, " ...");
    } else {
        cp_print_seq(req_cps, req_len, stderr);
    }
    fprintf(stderr, "\nEnter reply hex bytes (empty line = use auto/default, 'q' = abort): ");
    fflush(stderr);
    if (!fgets(line, sizeof(line), stdin)) return -1;
    if (line[0] == 'q' && (line[1] == '\n' || line[1] == '\0')) return -1;
    if (line[0] == '\n' || line[0] == '\r' || line[0] == '\0') return 1; /* use auto */
    return parse_hex_line(line, reply_bytes);
}

static int is_error_frame(const cp_t *cps, size_t len) {
    unsigned long a, b;
    if (len >= 2 && cp_is_short(cps[0], &a) && a == 552UL &&
        cp_is_short(cps[len - 1], &b) && b == 553UL) {
        return 1;
    }
    return 0;
}

static unsigned long memo_hash(unsigned char kind,
                               const unsigned char *a, size_t a_len,
                               const unsigned char *b, size_t b_len) {
    unsigned long h;
    size_t i;
    h = 2166136261UL;
    h ^= (unsigned long)kind;
    h *= 16777619UL;
    for (i = 0; i < a_len; i++) {
        h ^= (unsigned long)a[i];
        h *= 16777619UL;
    }
    h ^= 0xffUL;
    h *= 16777619UL;
    for (i = 0; i < b_len; i++) {
        h ^= (unsigned long)b[i];
        h *= 16777619UL;
    }
    return h;
}

static void memo_free(dc_host_t *h) {
    size_t i;
    if (!h->memo_buckets) return;
    for (i = 0; i < h->memo_nbuckets; i++) {
        memo_entry_t *e = h->memo_buckets[i];
        while (e) {
            memo_entry_t *next = e->next;
            free(e->a);
            free(e->b);
            free(e->val);
            free(e);
            e = next;
        }
    }
    free(h->memo_buckets);
    h->memo_buckets = NULL;
    h->memo_nbuckets = 0;
}

static int memo_lookup(dc_host_t *h, unsigned char kind,
                       const unsigned char *a, size_t a_len,
                       const unsigned char *b, size_t b_len,
                       bytebuf_t *out) {
    unsigned long hash;
    size_t idx;
    memo_entry_t *e;
    if (!h->memo_buckets || h->memo_nbuckets == 0) return 0;
    hash = memo_hash(kind, a, a_len, b, b_len);
    idx = (size_t)(hash % h->memo_nbuckets);
    for (e = h->memo_buckets[idx]; e; e = e->next) {
        if (e->kind == kind && e->hash == hash &&
            e->a_len == a_len && e->b_len == b_len &&
            (a_len == 0 || memcmp(e->a, a, a_len) == 0) &&
            (b_len == 0 || memcmp(e->b, b, b_len) == 0)) {
            bb_clear(out);
            if (e->val_len > 0 && bb_append(out, e->val, e->val_len) != 0) {
                return -1;
            }
            h->memo_hits++;
            return 1;
        }
    }
    h->memo_misses++;
    return 0;
}

static void memo_insert(dc_host_t *h, unsigned char kind,
                        const unsigned char *a, size_t a_len,
                        const unsigned char *b, size_t b_len,
                        const unsigned char *val, size_t val_len) {
    unsigned long hash;
    size_t idx;
    memo_entry_t *e;
    if (!h->memo_buckets) {
        h->memo_nbuckets = 1024;
        h->memo_buckets = (memo_entry_t **)calloc(h->memo_nbuckets, sizeof(memo_entry_t *));
        if (!h->memo_buckets) {
            h->memo_nbuckets = 0;
            return;
        }
    }
    hash = memo_hash(kind, a, a_len, b, b_len);
    idx = (size_t)(hash % h->memo_nbuckets);
    for (e = h->memo_buckets[idx]; e; e = e->next) {
        if (e->kind == kind && e->hash == hash &&
            e->a_len == a_len && e->b_len == b_len &&
            (a_len == 0 || memcmp(e->a, a, a_len) == 0) &&
            (b_len == 0 || memcmp(e->b, b, b_len) == 0)) {
            return;
        }
    }
    e = (memo_entry_t *)calloc(1, sizeof(memo_entry_t));
    if (!e) return;
    e->kind = kind;
    e->hash = hash;
    e->a_len = a_len;
    e->b_len = b_len;
    e->val_len = val_len;
    if (a_len > 0) {
        e->a = (unsigned char *)malloc(a_len);
        if (!e->a) { free(e); return; }
        memcpy(e->a, a, a_len);
    }
    if (b_len > 0) {
        e->b = (unsigned char *)malloc(b_len);
        if (!e->b) { free(e->a); free(e); return; }
        memcpy(e->b, b, b_len);
    }
    if (val_len > 0) {
        e->val = (unsigned char *)malloc(val_len);
        if (!e->val) { free(e->a); free(e->b); free(e); return; }
        memcpy(e->val, val, val_len);
    }
    e->next = h->memo_buckets[idx];
    h->memo_buckets[idx] = e;
}

static int host_run_wasm_module(dc_host_t *h,
                                const char *label,
                                wasm_module *mod,
                                unsigned long data_end,
                                const unsigned char *in_bytes, size_t in_len,
                                bytebuf_t *out_bytes);

static int service_request(dc_host_t *h,
                           const unsigned char *req_bytes, size_t req_len,
                           bytebuf_t *reply_bytes) {
    cpbuf_t req_cps;
    cpbuf_t resp_cps;
    size_t p;
    unsigned long n;
    int rc;

    cb_init(&req_cps);
    cb_init(&resp_cps);
    bb_clear(reply_bytes);

    if (dctf_decode_all(req_bytes, req_len, &req_cps) != 0) {
        fprintf(stderr, "host error: failed to decode service request (%lu bytes)\n",
                (unsigned long)req_len);
        cb_free(&req_cps);
        cb_free(&resp_cps);
        return -1;
    }

    if (h->verbose) {
        fprintf(stderr, "[req] (depth=%d, %lu bytes, %lu cps): ",
                h->depth, (unsigned long)req_len, (unsigned long)req_cps.len);
        if (req_cps.len > 24) {
            cp_print_seq(req_cps.data, 24, stderr);
            fprintf(stderr, " ...");
        } else {
            cp_print_seq(req_cps.data, req_cps.len, stderr);
        }
        fprintf(stderr, "\n");
    }

    if (is_error_frame(req_cps.data, req_cps.len)) {
        fprintf(stderr, "host error: guest emitted error frame: ");
        cp_print_seq(req_cps.data, req_cps.len, stderr);
        fprintf(stderr, "\n");
        cb_free(&req_cps);
        cb_free(&resp_cps);
        return -1;
    }

    if (h->interactive) {
        int irc;
        irc = prompt_interactive_answer(req_cps.data, req_cps.len, reply_bytes);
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
        /* irc == 1: fall through to automatic handler */
    }

    /* Skip optional 1938 641 P prefix when inspecting service opcode */
    p = 0;
    if (p + 3 <= req_cps.len && cp_is_short(req_cps.data[p], &n) && n == 1938UL) {
        p += 3;
    }

    rc = -1;
    if (p < req_cps.len && cp_is_short(req_cps.data[p], &n) && n == 1961UL) {
        /* Raw graph query */
        rc = graph_handle_raw_query(h->graph, req_cps.data, req_cps.len, &resp_cps);
        if (rc == 0) {
            rc = dctf_encode_all(resp_cps.data, resp_cps.len, reply_bytes);
        }
    } else if (p < req_cps.len && cp_is_short(req_cps.data[p], &n) && n == 1940UL) {
        /* 1940 module string(input) -> string(output) */
        size_t mp;
        size_t mod_end;
        int depth;
        cpbuf_t sub_in;
        bytebuf_t sub_in_bytes;
        bytebuf_t sub_out_bytes;
        cpbuf_t sub_out_cps;

        mp = p + 1;
        if (mp < req_cps.len && cp_is_short(req_cps.data[mp], &n) && n == 1927UL) {
            depth = 1;
            mp++;
            while (mp < req_cps.len && depth > 0) {
                if (cp_is_short(req_cps.data[mp], &n) && n == 1927UL) depth++;
                else if (cp_is_short(req_cps.data[mp], &n) && n == 1928UL) depth--;
                mp++;
            }
        }
        mod_end = mp;
        cb_init(&sub_in);
        bb_init(&sub_in_bytes);
        bb_init(&sub_out_bytes);
        cb_init(&sub_out_cps);

        if (dc_read_string(req_cps.data, req_cps.len, &mp, &sub_in) == 0 &&
            dctf_encode_all(sub_in.data, sub_in.len, &sub_in_bytes) == 0) {
            cpbuf_t sub_expanded;
            bytebuf_t sub_wasm;
            int sub_has_yield = 0;
            unsigned long sub_data_end = 32UL;
            cb_init(&sub_expanded);
            bb_init(&sub_wasm);
            if (graph_expand_wasm_seq(h->graph, req_cps.data + p + 1,
                                      mod_end - (p + 1), NULL,
                                      &sub_expanded) == 0 &&
                dc_assemble_wasm(sub_expanded.data, sub_expanded.len,
                                 &sub_wasm, &sub_has_yield, &sub_data_end,
                                 h->verbose) == 0) {
                int mrc = 0;
                if (!h->interactive) {
                    mrc = memo_lookup(h, 2, sub_wasm.data, sub_wasm.len,
                                      sub_in_bytes.data, sub_in_bytes.len,
                                      &sub_out_bytes);
                }
                if (mrc == 1) {
                    if (h->verbose) {
                        fprintf(stderr, "[memo] hit 1940-sub (%lu wasm, %lu in -> %lu out)\n",
                                (unsigned long)sub_wasm.len,
                                (unsigned long)sub_in_bytes.len,
                                (unsigned long)sub_out_bytes.len);
                    }
                    if (dctf_decode_all(sub_out_bytes.data, sub_out_bytes.len, &sub_out_cps) == 0 &&
                        dc_write_string(sub_out_cps.data, sub_out_cps.len, &resp_cps) == 0 &&
                        dctf_encode_all(resp_cps.data, resp_cps.len, reply_bytes) == 0) {
                        rc = 0;
                    }
                } else if (mrc == 0 &&
                           host_run_wasm_binary(h, "1940-sub",
                                                sub_wasm.data, sub_wasm.len,
                                                sub_data_end,
                                                sub_in_bytes.data, sub_in_bytes.len,
                                                &sub_out_bytes) == 0) {
                    if (!h->interactive) {
                        memo_insert(h, 2, sub_wasm.data, sub_wasm.len,
                                    sub_in_bytes.data, sub_in_bytes.len,
                                    sub_out_bytes.data, sub_out_bytes.len);
                    }
                    if (dctf_decode_all(sub_out_bytes.data, sub_out_bytes.len, &sub_out_cps) == 0 &&
                        dc_write_string(sub_out_cps.data, sub_out_cps.len, &resp_cps) == 0 &&
                        dctf_encode_all(resp_cps.data, resp_cps.len, reply_bytes) == 0) {
                        rc = 0;
                    }
                }
            } else {
                fprintf(stderr, "host error: failed to assemble 1940-sub (%lu cps): ",
                        (unsigned long)(mod_end - (p + 1)));
                cp_print_seq(req_cps.data + p + 1,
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
    } else if (p < req_cps.len && cp_is_short(req_cps.data[p], &n) && n == 1939UL) {
        /* Active graph query */
        if (h->no_active_query) {
            fprintf(stderr, "host error: 1939 requested but --no-active-query set\n");
        } else if (host_ensure_active_query(h) == 0) {
            int mrc = 0;
            if (!h->interactive) {
                mrc = memo_lookup(h, 1, req_bytes, req_len, NULL, 0, reply_bytes);
            }
            if (mrc == 1) {
                rc = 0;
            } else if (mrc == 0) {
                rc = host_run_wasm_module(h, "1939-query",
                                          (wasm_module *)h->active_query_mod,
                                          256UL,
                                          req_bytes, req_len,
                                          reply_bytes);
                if (rc == 0 && !h->interactive) {
                    memo_insert(h, 1, req_bytes, req_len, NULL, 0,
                                reply_bytes->data, reply_bytes->len);
                }
            }
        }
    } else if (h->has_default_answer) {
        rc = bb_append(reply_bytes, h->default_answer.data, h->default_answer.len);
    } else {
        fprintf(stderr, "host error: unhandled service request: ");
        cp_print_seq(req_cps.data, req_cps.len > 16 ? 16 : req_cps.len, stderr);
        fprintf(stderr, "\n");
        rc = -1;
    }

    if (h->verbose && rc == 0) {
        fprintf(stderr, "[resp] (depth=%d, %lu bytes)\n",
                h->depth, (unsigned long)reply_bytes->len);
    }

    cb_free(&req_cps);
    cb_free(&resp_cps);
    return rc;
}

static int place_reply(active_ctx_t *ctx, const unsigned char *reply, size_t reply_len) {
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
        memcpy(ctx->inst->mem.data + new_ptr, reply, reply_len);
    }
    write_u32_le(ctx->inst->mem.data + 0, new_ptr);
    write_u32_le(ctx->inst->mem.data + 4, (unsigned long)reply_len);
    write_u32_le(ctx->inst->mem.data + 12, 0UL);
    set_heap_ptr(ctx, align8(new_ptr + (unsigned long)reply_len));
    return 0;
}

static wasm_val host_capability_yield(wasm_instance *inst, wasm_val *args, int argc) {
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

    ctx->host->total_yields++;
    out_ptr = read_u32_le(ctx->inst->mem.data + 8);
    out_len = read_u32_le(ctx->inst->mem.data + 12);

    if (ctx->host->verbose) {
        fprintf(stderr, "[yield] %s (depth=%d, out_ptr=%lu, out_len=%lu)\n",
                ctx->label, ctx->host->depth, out_ptr, out_len);
    }

    if (out_ptr + out_len > (unsigned long)ctx->inst->mem.size) {
        fprintf(stderr, "host error: yield output out of bounds\n");
        ctx->error = 1;
        return r;
    }

    bb_init(&reply);
    if (service_request(ctx->host, ctx->inst->mem.data + out_ptr, (size_t)out_len, &reply) != 0) {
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

void host_init(dc_host_t *h, const graph_t *g) {
    memset(h, 0, sizeof(*h));
    h->graph = g;
    h->max_depth = 16;
    h->max_steps = 100000;
    bb_init(&h->default_answer);
    bb_init(&h->active_query_wasm);
}

void host_free(dc_host_t *h) {
    if (h->verbose) {
        fprintf(stderr, "[memo] hits=%lu misses=%lu\n",
                h->memo_hits, h->memo_misses);
    }
    memo_free(h);
    bb_free(&h->default_answer);
    bb_free(&h->active_query_wasm);
    free(h->active_query_mod);
    h->active_query_mod = NULL;
}

static int host_run_wasm_module(dc_host_t *h,
                                const char *label,
                                wasm_module *mod,
                                unsigned long data_end,
                                const unsigned char *in_bytes, size_t in_len,
                                bytebuf_t *out_bytes) {
    wasm_instance *inst;
    wasm_err err;
    int step_fn;
    int heap_idx;
    unsigned long in_ptr, out_ptr, reserve, base;
    active_ctx_t ctx;
    active_ctx_t *saved_ctx;
    int steps;
    int rc;

    if (h->depth >= h->max_depth) {
        fprintf(stderr, "host error: max execution depth %d exceeded\n", h->max_depth);
        return -1;
    }

    inst = (wasm_instance *)calloc(1, sizeof(wasm_instance));
    if (!inst) {
        return -1;
    }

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

    /* Memory layout at bytes 0..31 */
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
        memcpy(inst->mem.data + in_ptr, in_bytes, in_len);
    }
    write_u32_le(inst->mem.data + 0, in_ptr);
    write_u32_le(inst->mem.data + 4, (unsigned long)in_len);
    write_u32_le(inst->mem.data + 8, out_ptr);
    write_u32_le(inst->mem.data + 12, 0UL);
    memcpy(inst->mem.data + 16, h->graph->watermark.b, 16);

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
    h->depth++;

    bb_clear(out_bytes);
    rc = 0;
    for (steps = 0; steps < h->max_steps; steps++) {
        wasm_val res[1];
        unsigned long cur_out_ptr, cur_out_len;
        res[0].type = val_i32;
        res[0].val.i32 = 0;

        err = wasm_instance_call(inst, step_fn, NULL, 0, res, 1);
        h->total_steps++;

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

        if (h->verbose) {
            fprintf(stderr, "[step] %s #%d -> %d (out_len=%lu, mem=%lu)\n",
                    label, steps, res[0].val.i32, cur_out_len,
                    (unsigned long)inst->mem.size);
        }

        if (res[0].val.i32 == 0) {
            if (cur_out_len > 0) {
                bb_append(out_bytes, inst->mem.data + cur_out_ptr, (size_t)cur_out_len);
            }
            break;
        } else if (res[0].val.i32 == 1) {
            if (cur_out_len > 0) {
                bb_append(out_bytes, inst->mem.data + cur_out_ptr, (size_t)cur_out_len);
            }
            write_u32_le(inst->mem.data + 12, 0UL);
        } else if (res[0].val.i32 == 2) {
            bytebuf_t reply;
            bb_init(&reply);
            if (service_request(h, inst->mem.data + cur_out_ptr, (size_t)cur_out_len, &reply) != 0 ||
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
    if (steps >= h->max_steps) {
        fprintf(stderr, "host error: max steps (%d) exceeded in %s\n", h->max_steps, label);
        rc = -1;
    }

    h->depth--;
    g_ctx = saved_ctx;
    wasm_instance_free(inst);
    free(inst);
    return rc;
}

int host_run_wasm_binary(dc_host_t *h,
                         const char *label,
                         const unsigned char *wasm_bytes, size_t wasm_len,
                         unsigned long data_end,
                         const unsigned char *in_bytes, size_t in_len,
                         bytebuf_t *out_bytes) {
    wasm_module *mod;
    wasm_err err;
    int rc;

    mod = (wasm_module *)calloc(1, sizeof(wasm_module));
    if (!mod) return -1;

    err = wasm_module_load(mod, wasm_bytes, wasm_len);
    if (err != wasm_ok) {
        fprintf(stderr, "host error: wasm_module_load failed (%d) for %s\n", (int)err, label);
        free(mod);
        return -1;
    }

    rc = host_run_wasm_module(h, label, mod, data_end, in_bytes, in_len, out_bytes);
    free(mod);
    return rc;
}

int host_run_wasm_source(dc_host_t *h,
                         const char *label,
                         const cp_t *src, size_t src_len,
                         const unsigned char *in_bytes, size_t in_len,
                         bytebuf_t *out_bytes) {
    bytebuf_t wasm;
    int has_yield;
    unsigned long data_end;
    int rc;

    bb_init(&wasm);
    has_yield = 0;
    data_end = 32UL;

    if (dc_assemble_wasm(src, src_len, &wasm, &has_yield, &data_end, h->verbose) != 0) {
        fprintf(stderr, "host error: failed to assemble module %s\n", label);
        bb_free(&wasm);
        return -1;
    }

    if (h->dump_kernel_wasm && strcmp(label, "kernel-1936") == 0) {
        write_file_bytes(h->dump_kernel_wasm, wasm.data, wasm.len);
    }
    if (h->dump_doc_wasm && strcmp(label, "document") == 0) {
        write_file_bytes(h->dump_doc_wasm, wasm.data, wasm.len);
    }

    rc = host_run_wasm_binary(h, label, wasm.data, wasm.len, data_end,
                              in_bytes, in_len, out_bytes);
    bb_free(&wasm);
    return rc;
}

static int resolve_and_expand_fmt(dc_host_t *h, unsigned long fmt_num, cpbuf_t *out) {
    cp_t val_id;
    if (graph_resolve_source(h->graph, cp_fmt(fmt_num), NULL, &val_id) != 0) {
        fprintf(stderr, "host error: cannot resolve f%lu\n", fmt_num);
        return -1;
    }
    return graph_expand_wasm(h->graph, val_id, NULL, out);
}

static int build_bundle_wrapper(cp_t r_cp, cpbuf_t *out) {
    /* 2192 316 2203 518 316 2576 f203 270 "step" 271
     * 2205 2576 f203 270 "input" 271 2211 R 2202 316 270 "input" 271
     * 2212 2204 2193
     */
    const char *s_step = "step";
    const char *s_input = "input";
    int i;
    cb_push(out, cp_short(2192)); cb_push(out, cp_short(316));
    cb_push(out, cp_short(2203)); cb_push(out, cp_short(518));
    cb_push(out, cp_short(316));  cb_push(out, cp_short(2576));
    cb_push(out, cp_fmt(203));    cb_push(out, cp_short(270));
    for (i = 0; s_step[i]; i++) cb_push(out, cp_from_ulong((unsigned long)s_step[i]));
    cb_push(out, cp_short(271));  cb_push(out, cp_short(2205));
    cb_push(out, cp_short(2576)); cb_push(out, cp_fmt(203));
    cb_push(out, cp_short(270));
    for (i = 0; s_input[i]; i++) cb_push(out, cp_from_ulong((unsigned long)s_input[i]));
    cb_push(out, cp_short(271));  cb_push(out, cp_short(2211));
    cb_push(out, r_cp);           cb_push(out, cp_short(2202));
    cb_push(out, cp_short(316));  cb_push(out, cp_short(270));
    for (i = 0; s_input[i]; i++) cb_push(out, cp_from_ulong((unsigned long)s_input[i]));
    cb_push(out, cp_short(271));  cb_push(out, cp_short(2212));
    cb_push(out, cp_short(2204)); cb_push(out, cp_short(2193));
    return 0;
}

int host_ensure_active_query(dc_host_t *h) {
    cpbuf_t bundler_src, compiler_src;
    bytebuf_t bundler_wasm, compiler_wasm;
    bytebuf_t stage_in[2];
    unsigned long b_end, c_end;
    unsigned long r_fmts[2];
    int ri;
    int has_yield;
    bytebuf_t cur, next;
    cpbuf_t qsrc;
    int rc;

    if (h->active_query_ready) return 0;
    if (h->active_query_failed) return -1;
    if (h->building_active_query) {
        fprintf(stderr, "host error: recursive active query bootstrap\n");
        return -1;
    }
    h->building_active_query = 1;

    if (h->verbose) {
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
    if (resolve_and_expand_fmt(h, 1683UL, &bundler_src) != 0) goto done;
    if (resolve_and_expand_fmt(h, 1680UL, &compiler_src) != 0) goto done;
    if (dc_assemble_wasm(bundler_src.data, bundler_src.len, &bundler_wasm,
                         &has_yield, &b_end, h->verbose) != 0) goto done;
    if (dc_assemble_wasm(compiler_src.data, compiler_src.len, &compiler_wasm,
                         &has_yield, &c_end, h->verbose) != 0) goto done;

    r_fmts[0] = 1684UL;
    r_fmts[1] = 1681UL;
    for (ri = 0; ri < 2; ri++) {
        cpbuf_t wrap_cps;
        bytebuf_t wrap_bytes, bundled, compiled_bytes;
        cpbuf_t compiled_cps;
        cb_init(&wrap_cps);
        bb_init(&wrap_bytes);
        bb_init(&bundled);
        bb_init(&compiled_bytes);
        cb_init(&compiled_cps);

        build_bundle_wrapper(cp_fmt(r_fmts[ri]), &wrap_cps);
        dctf_encode_all(wrap_cps.data, wrap_cps.len, &wrap_bytes);

        if (host_run_wasm_binary(h, "boot-bundler", bundler_wasm.data, bundler_wasm.len,
                                 b_end, wrap_bytes.data, wrap_bytes.len, &bundled) == 0) {
            if (!h->interactive) {
                memo_insert(h, 2, bundler_wasm.data, bundler_wasm.len,
                            wrap_bytes.data, wrap_bytes.len,
                            bundled.data, bundled.len);
            }
            if (h->verbose) {
                cpbuf_t bdbg;
                cb_init(&bdbg);
                if (dctf_decode_all(bundled.data, bundled.len, &bdbg) == 0) {
                    fprintf(stderr, "[boot] bundler(f%lu) -> %lu bytes (%lu cps): ",
                            r_fmts[ri], (unsigned long)bundled.len, (unsigned long)bdbg.len);
                    cp_print_seq(bdbg.data, bdbg.len > 40 ? 40 : bdbg.len, stderr);
                    fprintf(stderr, "\n");
                }
                cb_free(&bdbg);
            }
            if (host_run_wasm_binary(h, "boot-compiler", compiler_wasm.data, compiler_wasm.len,
                                     c_end, bundled.data, bundled.len, &compiled_bytes) == 0) {
                if (!h->interactive) {
                    memo_insert(h, 2, compiler_wasm.data, compiler_wasm.len,
                                bundled.data, bundled.len,
                                compiled_bytes.data, compiled_bytes.len);
                }
                if (dctf_decode_all(compiled_bytes.data, compiled_bytes.len, &compiled_cps) != 0) {
                    size_t k;
                    fprintf(stderr, "[boot] compiler(f%lu) dctf_decode_all FAILED (len=%lu) head:",
                            r_fmts[ri], (unsigned long)compiled_bytes.len);
                    for (k = 0; k < 32 && k < compiled_bytes.len; k++)
                        fprintf(stderr, " %02x", compiled_bytes.data[k]);
                    fprintf(stderr, "\n");
                } else {
                    if (h->verbose) {
                        fprintf(stderr, "[boot] compiler(f%lu) decoded %lu cps: ",
                                r_fmts[ri], (unsigned long)compiled_cps.len);
                        cp_print_seq(compiled_cps.data,
                                     compiled_cps.len > 20 ? 20 : compiled_cps.len, stderr);
                        fprintf(stderr, "\n");
                    }
                    {
                        unsigned long stage_end = 32UL;
                        dc_assemble_wasm(compiled_cps.data, compiled_cps.len, &stage_in[ri],
                                         &has_yield, &stage_end, h->verbose);
                    }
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

    /* Pass 264 1939 through f1684, f1681, f1683, f1680 */
    {
        cpbuf_t seed;
        cb_init(&seed);
        cb_push(&seed, cp_short(264UL));
        cb_push(&seed, cp_short(1939UL));
        dctf_encode_all(seed.data, seed.len, &cur);
        cb_free(&seed);
    }

    if (host_run_wasm_binary(h, "q-1684", stage_in[0].data, stage_in[0].len,
                             256UL, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_append(&cur, next.data, next.len); bb_clear(&next);
    if (host_run_wasm_binary(h, "q-1681", stage_in[1].data, stage_in[1].len,
                             256UL, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_append(&cur, next.data, next.len); bb_clear(&next);
    if (host_run_wasm_binary(h, "q-1683", bundler_wasm.data, bundler_wasm.len,
                             b_end, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_append(&cur, next.data, next.len); bb_clear(&next);
    if (host_run_wasm_binary(h, "q-1680", compiler_wasm.data, compiler_wasm.len,
                             c_end, cur.data, cur.len, &next) != 0) goto done;

    if (dctf_decode_all(next.data, next.len, &qsrc) != 0) goto done;
    if (dc_assemble_wasm(qsrc.data, qsrc.len, &h->active_query_wasm,
                         &has_yield, &b_end, h->verbose) != 0) goto done;

    {
        wasm_module *aq_mod;
        aq_mod = (wasm_module *)calloc(1, sizeof(wasm_module));
        if (!aq_mod) goto done;
        if (wasm_module_load(aq_mod, h->active_query_wasm.data,
                             h->active_query_wasm.len) != wasm_ok) {
            free(aq_mod);
            goto done;
        }
        free(h->active_query_mod);
        h->active_query_mod = aq_mod;
    }

    h->active_query_ready = 1;
    rc = 0;
    if (h->verbose) {
        fprintf(stderr, "[boot] active query ready (%lu bytes wasm)\n",
                (unsigned long)h->active_query_wasm.len);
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
    h->building_active_query = 0;
    if (rc != 0) h->active_query_failed = 1;
    return rc;
}

int host_run_document(dc_host_t *h,
                      const unsigned char *doc_bytes, size_t doc_len,
                      const unsigned char *doc_input, size_t doc_input_len,
                      bytebuf_t *doc_output) {
    cp_t kernel_val;
    cpbuf_t kernel_src;
    bytebuf_t kernel_out;
    cpbuf_t doc_wasm_src;
    int rc;

    cb_init(&kernel_src);
    bb_init(&kernel_out);
    cb_init(&doc_wasm_src);

    if (graph_resolve_source(h->graph, cp_short(1936UL), NULL, &kernel_val) != 0) {
        fprintf(stderr, "host error: cannot resolve kernel 1936\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }
    if (graph_expand_wasm(h->graph, kernel_val, NULL, &kernel_src) != 0) {
        fprintf(stderr, "host error: cannot expand kernel 1936\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    if (h->verbose) {
        fprintf(stderr, "[kernel] 1936 expanded to %lu codepoints\n",
                (unsigned long)kernel_src.len);
    }

    rc = host_run_wasm_source(h, "kernel-1936",
                              kernel_src.data, kernel_src.len,
                              doc_bytes, doc_len,
                              &kernel_out);
    if (rc != 0) {
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    if (dctf_decode_all(kernel_out.data, kernel_out.len, &doc_wasm_src) != 0) {
        fprintf(stderr, "host error: kernel output is not valid DcTF\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    if (h->verbose) {
        fprintf(stderr, "[doc] kernel returned %lu codepoints of Wasm source\n",
                (unsigned long)doc_wasm_src.len);
    }

    rc = host_run_wasm_source(h, "document",
                              doc_wasm_src.data, doc_wasm_src.len,
                              doc_input, doc_input_len,
                              doc_output);

    cb_free(&kernel_src);
    bb_free(&kernel_out);
    cb_free(&doc_wasm_src);
    return rc;
}
