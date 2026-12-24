#include "compat.h"
#include "dctf.h"
#include "wr_be.h"
#include "host.h"
#define act_ctx_t struct dc_actx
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

/*
 * Dc document execution host built on the portable wr_be.h backend.
 * Pure pre-ANSI K&R C (compiles on both modern GCC and UNIX V4/V5 /bin/cc).
 */

struct dc_actx {
    dc_host_t *ax_host;
    wr_mod_t *ax_mod;
    wr_inst_t *ax_inst;
    int ax_hidx;
    int ax_dend;
    char *ax_lbl;
    int ax_err;
    struct dc_actx *ax_prev;
};

act_ctx_t *g_hctx;

extern int h_mfree();
extern int h_sreq();
extern int wa_asm();
extern int grp_rsrc();
extern int grp_xwm();
extern int grp_gwm();

int h_al8(x)
int x;
{
    return (x + 7) & ~7;
}

int h_r32(p)
char *p;
{
    return (p[0] & 0377) | ((p[1] & 0377) << 8);
}

int h_w32(p, v)
char *p;
int v;
{
    p[0] = v & 0377;
    p[1] = (v >> 8) & 0377;
    p[2] = 0;
    p[3] = 0;
    return 0;
}

int h_wfbt(path, data, len)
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

int h_prep(ctx, reply, reply_len)
act_ctx_t *ctx;
char *reply;
int reply_len;
{
    char *wr_mptr();
    char *c_mcpy();
    char *mem;
    int in_ptr;
    int in_len;
    int out_ptr;
    int out_len;
    int cur_heap;
    int base;
    int new_ptr;

    mem = wr_mptr(ctx->ax_inst);
    in_ptr = h_r32(mem + 0);
    in_len = h_r32(mem + 4);
    out_ptr = h_r32(mem + 8);
    out_len = h_r32(mem + 12);
    cur_heap = wr_gget(ctx->ax_inst, ctx->ax_hidx);

    base = WR_MEM_BASE;
    if (ctx->ax_dend > base) base = ctx->ax_dend;
    if (in_ptr + in_len > base) base = in_ptr + in_len;
    if (out_ptr + out_len > base) base = out_ptr + out_len;
    if (cur_heap > base) base = cur_heap;

    new_ptr = h_al8(base);
    if (wr_mgrow(ctx->ax_inst, new_ptr + reply_len + 8) != 0) {
        return -1;
    }
    mem = wr_mptr(ctx->ax_inst);
    if (reply_len > 0) {
        c_mcpy(mem + new_ptr, reply, reply_len);
    }
    h_w32(mem + 0, new_ptr);
    h_w32(mem + 4, reply_len);
    h_w32(mem + 12, 0);
    wr_gset(ctx->ax_inst, ctx->ax_hidx, h_al8(new_ptr + reply_len));
    return 0;
}

int h_cyld(in)
wr_inst_t *in;
{
    char *wr_mptr();
    act_ctx_t *ctx;
    char *mem;
    int out_ptr;
    int out_len;
    bytebuf_t reply;

    ctx = g_hctx;
    if (!ctx) return 0;

    ctx->ax_host->h_tyld++;
    mem = wr_mptr(ctx->ax_inst);
    out_ptr = h_r32(mem + 8);
    out_len = h_r32(mem + 12);

    if (out_ptr + out_len > wr_msiz(ctx->ax_inst)) {
        c_eputs("host error: yield output out of bounds\n");
        ctx->ax_err = 1;
        return 0;
    }

    bb_init(&reply);
    if (h_sreq(ctx->ax_host, mem + out_ptr, out_len, &reply) != 0) {
        ctx->ax_err = 1;
        bb_free(&reply);
        return 0;
    }
    if (h_prep(ctx, reply.data, reply.len) != 0) {
        ctx->ax_err = 1;
        bb_free(&reply);
        return 0;
    }
    bb_free(&reply);
    return 0;
}

int hst_init(h, g)
dc_host_t *h;
char *g;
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
    h_mfree(h);
    bb_free(&h->h_dans);
    bb_free(&h->h_aqwasm);
    if (h->h_aqmod) {
        wr_mdel(h->h_aqmod);
        h->h_aqmod = C_NULL;
    }
    return 0;
}

int h_rmod(h, label, mod, data_end, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
wr_mod_t *mod;
int data_end;
char *in_bytes;
int in_len;
bytebuf_t *out_bytes;
{
    wr_inst_t *wr_inew();
    char *wr_mptr();
    char *c_mcpy();
    cp_t wm_cp;
    wr_inst_t *inst;
    char *mem;
    int step_fn;
    int heap_idx;
    int in_ptr;
    int out_ptr;
    int reserve;
    int base;
    int hp;
    int steps;
    int rc;
    int sret;
    int cur_op;
    int cur_ol;
    act_ctx_t ctx;
    act_ctx_t *saved;
    bytebuf_t reply;

    if (h->h_depth >= h->h_mdep) {
        c_eputs("host error: max execution depth exceeded\n");
        return -1;
    }

    inst = wr_inew();
    if (!inst) return -1;

    wr_ayld(inst, h_cyld);

    if (wr_init(inst, mod) != 0) {
        c_eputs("host error: wr_init failed for ");
        c_eputs(label);
        c_eputs("\n");
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }

    step_fn = wr_fexp(mod, "step", WR_KFUNC);
    if (step_fn < 0) {
        c_eputs("host error: module does not export step()\n");
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }

    heap_idx = wr_fexp(mod, "__heap_ptr", WR_KGLOB);

    base = WR_MEM_BASE;
    if (data_end > base) base = data_end;
    if (heap_idx >= 0) {
        hp = wr_gget(inst, heap_idx);
        if (hp > base) base = hp;
    }
    in_ptr = h_al8(base);
    out_ptr = h_al8(in_ptr + in_len);
    reserve = in_len * 2;
    if (reserve < 1024) reserve = 1024;

    if (wr_mgrow(inst, out_ptr + reserve) != 0) {
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }
    mem = wr_mptr(inst);
    if (in_len > 0) {
        c_mcpy(mem + in_ptr, in_bytes, in_len);
    }
    h_w32(mem + 0, in_ptr);
    h_w32(mem + 4, in_len);
    h_w32(mem + 8, out_ptr);
    h_w32(mem + 12, 0);
    grp_gwm(h->h_grp, &wm_cp);
    c_mcpy(mem + 16, wm_cp.b, 16);

    if (heap_idx >= 0) {
        wr_gset(inst, heap_idx, out_ptr + reserve);
    }

    ctx.ax_host = h;
    ctx.ax_mod = mod;
    ctx.ax_inst = inst;
    ctx.ax_hidx = heap_idx;
    ctx.ax_dend = data_end;
    ctx.ax_lbl = label;
    ctx.ax_err = 0;
    ctx.ax_prev = g_hctx;
    saved = g_hctx;
    g_hctx = &ctx;
    h->h_depth++;

    bb_clear(out_bytes);
    rc = 0;
    for (steps = 0; steps < h->h_mstp; steps++) {
        sret = 0;
        if (wr_call(inst, step_fn, &sret) != 0 || ctx.ax_err) {
            c_eputs("host error: trap in step()\n");
            rc = -1;
            break;
        }
        h->h_tstep++;
        mem = wr_mptr(inst);
        cur_op = h_r32(mem + 8);
        cur_ol = h_r32(mem + 12);
        if (cur_op + cur_ol > wr_msiz(inst)) {
            c_eputs("host error: output slice out of bounds\n");
            rc = -1;
            break;
        }
        if (sret == 0) {
            if (cur_ol > 0) bb_app(out_bytes, mem + cur_op, cur_ol);
            break;
        } else if (sret == 1) {
            if (cur_ol > 0) bb_app(out_bytes, mem + cur_op, cur_ol);
            h_w32(mem + 12, 0);
        } else if (sret == 2) {
            bb_init(&reply);
            if (h_sreq(h, mem + cur_op, cur_ol, &reply) != 0 ||
                h_prep(&ctx, reply.data, reply.len) != 0) {
                bb_free(&reply);
                rc = -1;
                break;
            }
            bb_free(&reply);
        } else {
            c_eputs("host error: unexpected step() return value\n");
            rc = -1;
            break;
        }
    }
    if (steps >= h->h_mstp) {
        c_eputs("host error: max steps exceeded\n");
        rc = -1;
    }

    h->h_depth--;
    g_hctx = saved;
    wr_ifree(inst);
    wr_idel(inst);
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
    wr_mod_t *wr_mnew();
    wr_mod_t *mod;
    int rc;
    mod = wr_mnew();
    if (!mod) return -1;
    if (wr_load(mod, wasm_bytes, wasm_len) != 0) {
        c_eputs("host error: wr_load failed for ");
        c_eputs(label);
        c_eputs("\n");
        wr_mdel(mod);
        return -1;
    }
    rc = h_rmod(h, label, mod, data_end, in_bytes, in_len, out_bytes);
    wr_mdel(mod);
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
        c_eputs("host error: failed to assemble module\n");
        bb_free(&wasm);
        return -1;
    }

    if (h->h_dkern && c_scmp(label, "kernel-1936") == 0) {
        h_wfbt(h->h_dkern, wasm.data, wasm.len);
    }
    if (h->h_ddoc && c_scmp(label, "document") == 0) {
        h_wfbt(h->h_ddoc, wasm.data, wasm.len);
    }

    rc = hst_rwb(h, label, wasm.data, wasm.len, data_end, in_bytes, in_len, out_bytes);
    bb_free(&wasm);
    return rc;
}

int hst_rdoc(h, doc_bytes, doc_len, din, din_len, doc_output)
dc_host_t *h;
char *doc_bytes;
int doc_len;
char *din;
int din_len;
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
        c_eputs("host error: cannot resolve kernel 1936\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }
    if (grp_xwm(h->h_grp, &kernel_val, C_NULL, &kernel_src) != 0) {
        c_eputs("host error: cannot expand kernel 1936\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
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
        c_eputs("host error: kernel output is not valid DcTF\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    rc = hst_rws(h, "document",
                 doc_wasm_src.cdata, doc_wasm_src.clen,
                 din, din_len,
                 doc_output);

    cb_free(&kernel_src);
    bb_free(&kernel_out);
    cb_free(&doc_wasm_src);
    return rc;
}
