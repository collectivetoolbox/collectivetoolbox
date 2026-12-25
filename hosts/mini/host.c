#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#include "wasm_asm.h"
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
 * host.c -- `Dc 1936 "Dc document execution kernel"` session runner and
 * 32-byte linear-memory mailbox ABI driver (`wr_mrd` / `wr_mwr` / `wr_mgr4`).
 *
 * Never dereferences raw linear-memory C pointers (`wr_mptr`), so identical
 * execution runs over contiguous RAM and sharded `--ram-kb` disk paging.
 */

struct dc_actx {
    dc_host_t *ax_host;
    wr_mod_t *ax_mod;
    wr_inst_t *ax_inst;
    int ax_hidx;
    char ax_dn4[4];
    char *ax_lbl;
    int ax_err;
    struct dc_actx *ax_prev;
};

act_ctx_t *g_hctx;

extern int h_mfree();
extern int h_sreq();
extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_fiti();
extern int wn_cmpu();
extern int wn_add();

/* h_al84: round 32-bit `in4` up to the next 8-byte boundary in `out4`. */
int h_al84(in4, out4)
char *in4;
char *out4;
{
    char s4[4];
    char tmp[4];
    wn_u32i(s4, 7, 4);
    wn_add(tmp, in4, s4, 4);
    tmp[0] = (tmp[0] & 0370) & 0377;
    return wn_copy(out4, tmp, 4);
}

/* h_max4: if `cand4 > best4` (unsigned 32-bit), copy `cand4` into `best4`. */
int h_max4(best4, cand4)
char *best4;
char *cand4;
{
    if (wn_cmpu(cand4, best4, 4) > 0) wn_copy(best4, cand4, 4);
    return 0;
}

/* h_sum4: `out4 = a4 + b4`, returning `-1` on 32-bit unsigned overflow. */
int h_sum4(a4, b4, out4)
char *a4;
char *b4;
char *out4;
{
    char a8[8];
    char b8[8];
    char s8[8];
    wn_zero(a8, 8); wn_copy(a8, a4, 4);
    wn_zero(b8, 8); wn_copy(b8, b4, 4);
    wn_add(s8, a8, b8, 8);
    if (s8[4] != 0 || s8[5] != 0 || s8[6] != 0 || s8[7] != 0) return -1;
    wn_copy(out4, s8, 4);
    return 0;
}

/* h_mslc: read validated slice `[ptr4 .. +len4)` from `inst` into `out_bb`. */
int h_mslc(inst, ptr4, len4, out_bb)
wr_inst_t *inst;
char *ptr4;
char *len4;
bytebuf_t *out_bb;
{
    char msz4[4];
    char end4[4];
    int olen;
    wr_msz4(inst, msz4);
    if (h_sum4(ptr4, len4, end4) != 0 || wn_cmpu(end4, msz4, 4) > 0) {
        return -1;
    }
    if (!wn_fiti(len4, &olen)) return -1;
    if (olen == 0) return 0;
    if (bb_reserve(out_bb, out_bb->len + olen) != 0) return -1;
    if (wr_mrd(inst, ptr4, out_bb->data + out_bb->len, olen) != 0) return -1;
    out_bb->len = out_bb->len + olen;
    return 0;
}

/* h_wfbt: write `data[0..len-1]` to `path` in binary mode. */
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

/*
 * h_prep: stage `reply[0..reply_len-1]` into guest linear memory above the
 * active high-water mark, updating mailbox `mem[0..7]`, zeroing `mem[12..15]`,
 * and advancing `__heap_ptr`.
 */
int h_prep(ctx, reply, reply_len)
act_ctx_t *ctx;
char *reply;
int reply_len;
{
    char z4[4];
    char o12[4];
    char mb[16];
    char base4[4];
    char end4[4];
    char heap4[4];
    char nptr4[4];
    char rlen4[4];
    char pad8[4];
    char tmp4[4];
    char need4[4];

    wn_zero(z4, 4);
    if (wr_mrd(ctx->ax_inst, z4, mb, 16) != 0) return -1;

    wn_u32i(base4, WR_MEM_BASE, 4);
    h_max4(base4, ctx->ax_dn4);
    if (h_sum4(mb + 0, mb + 4, end4) == 0) h_max4(base4, end4);
    if (h_sum4(mb + 8, mb + 12, end4) == 0) h_max4(base4, end4);
    if (ctx->ax_hidx >= 0) {
        wr_gg32(ctx->ax_inst, ctx->ax_hidx, heap4);
        h_max4(base4, heap4);
    }

    h_al84(base4, nptr4);
    wn_u32i(rlen4, reply_len, 4);
    wn_u32i(pad8, 8, 4);
    if (h_sum4(nptr4, rlen4, tmp4) != 0 ||
        h_sum4(tmp4, pad8, need4) != 0) return -1;
    if (wr_mgr4(ctx->ax_inst, need4) != 0) return -1;

    if (reply_len > 0 &&
        wr_mwr(ctx->ax_inst, nptr4, reply, reply_len) != 0) return -1;

    wn_copy(mb + 0, nptr4, 4);
    wn_copy(mb + 4, rlen4, 4);
    if (wr_mwr(ctx->ax_inst, z4, mb, 8) != 0) return -1;
    wn_u32i(o12, 12, 4);
    if (wr_mwr(ctx->ax_inst, o12, z4, 4) != 0) return -1;

    if (ctx->ax_hidx >= 0) {
        h_al84(tmp4, heap4);
        wr_gs32(ctx->ax_inst, ctx->ax_hidx, heap4);
    }
    return 0;
}

/* h_cyld: in-process callback bound to `env.__ctb_capability_yield`. */
int h_cyld(in)
wr_inst_t *in;
{
    act_ctx_t *ctx;
    char o8[4];
    char one4[4];
    char mb8[8];
    bytebuf_t req;
    bytebuf_t reply;

    ctx = g_hctx;
    if (!ctx) return 0;

    wn_u32i(one4, 1, 4);
    wn_add(ctx->ax_host->h_tyld4, ctx->ax_host->h_tyld4, one4, 4);

    wn_u32i(o8, 8, 4);
    if (wr_mrd(ctx->ax_inst, o8, mb8, 8) != 0) {
        ctx->ax_err = 1;
        return 0;
    }
    bb_init(&req);
    if (h_mslc(ctx->ax_inst, mb8 + 0, mb8 + 4, &req) != 0) {
        c_eputs("host error: yield output out of bounds\n");
        bb_free(&req);
        ctx->ax_err = 1;
        return 0;
    }

    bb_init(&reply);
    if (h_sreq(ctx->ax_host, req.data, req.len, &reply) != 0 ||
        h_prep(ctx, reply.data, reply.len) != 0) {
        ctx->ax_err = 1;
    }
    bb_free(&req);
    bb_free(&reply);
    return 0;
}

/* hst_init: zero-initialize `h` with default depth 16 and 32-bit `100,000` steps. */
int hst_init(h, g)
dc_host_t *h;
char *g;
{
    char *c_mset();
    c_mset(h, 0, sizeof *h);
    h->h_grp = g;
    h->h_mdep = 16;
    /* 100,000 = 0x000186A0 -> LE bytes [0240, 0206, 0001, 0000] */
    h->h_mstp4[0] = 0240;
    h->h_mstp4[1] = 0206;
    h->h_mstp4[2] = 1;
    h->h_mstp4[3] = 0;
    bb_init(&h->h_dans);
    bb_init(&h->h_aqwasm);
    return 0;
}

/* hst_free: release memoization entries, byte buffers, and cached `h_aqmod`. */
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

/* h_rmod: instantiate `mod`, stage mailbox `mem[0..31]`, and drive `step()`. */
int h_rmod(h, label, mod, dend4, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
wr_mod_t *mod;
char *dend4;
char *in_bytes;
int in_len;
bytebuf_t *out_bytes;
{
    wr_inst_t *wr_inew();
    char *c_mcpy();
    cp_t wm_cp;
    wr_inst_t *inst;
    int step_fn;
    int heap_idx;
    int rc;
    int sret;
    char z4[4];
    char o8[4];
    char o12[4];
    char one4[4];
    char base4[4];
    char hp4[4];
    char iptr4[4];
    char ilen4[4];
    char optr4[4];
    char resv4[4];
    char end4[4];
    char stp4[4];
    char mb[32];
    char mb8[8];
    act_ctx_t ctx;
    act_ctx_t *saved;
    bytebuf_t req;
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

    wn_u32i(base4, WR_MEM_BASE, 4);
    if (dend4) h_max4(base4, dend4);
    if (heap_idx >= 0) {
        wr_gg32(inst, heap_idx, hp4);
        h_max4(base4, hp4);
    }

    h_al84(base4, iptr4);
    wn_u32i(ilen4, in_len, 4);
    if (h_sum4(iptr4, ilen4, end4) != 0) {
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }
    h_al84(end4, optr4);
    wn_u32i(resv4, (in_len > 512) ? in_len : 1024, 4);
    h_sum4(resv4, ilen4, resv4);
    if (h_sum4(optr4, resv4, end4) != 0 || wr_mgr4(inst, end4) != 0) {
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }

    if (in_len > 0 && wr_mwr(inst, iptr4, in_bytes, in_len) != 0) {
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }

    wn_zero(z4, 4);
    wn_copy(mb + 0, iptr4, 4);
    wn_copy(mb + 4, ilen4, 4);
    wn_copy(mb + 8, optr4, 4);
    wn_zero(mb + 12, 4);
    if (h->h_hpin) {
        c_mcpy(mb + 16, h->h_pin.b, 16);
    } else {
        grp_gwm(h->h_grp, &wm_cp);
        c_mcpy(mb + 16, wm_cp.b, 16);
    }
    if (wr_mwr(inst, z4, mb, 32) != 0) {
        wr_ifree(inst);
        wr_idel(inst);
        return -1;
    }
    if (heap_idx >= 0) wr_gs32(inst, heap_idx, end4);

    ctx.ax_host = h;
    ctx.ax_mod = mod;
    ctx.ax_inst = inst;
    ctx.ax_hidx = heap_idx;
    if (dend4) wn_copy(ctx.ax_dn4, dend4, 4);
    else wn_u32i(ctx.ax_dn4, WR_MEM_BASE, 4);
    ctx.ax_lbl = label;
    ctx.ax_err = 0;
    ctx.ax_prev = g_hctx;
    saved = g_hctx;
    g_hctx = &ctx;
    h->h_depth++;

    bb_clear(out_bytes);
    rc = 0;
    wn_zero(stp4, 4);
    wn_u32i(one4, 1, 4);
    wn_u32i(o8, 8, 4);
    wn_u32i(o12, 12, 4);

    while (wn_cmpu(stp4, h->h_mstp4, 4) < 0) {
        sret = 0;
        if (wr_call(inst, step_fn, &sret) != 0 || ctx.ax_err) {
            c_eputs("host error: trap in step() for ");
            c_eputs(label);
            c_eputs("\n");
            rc = -1;
            break;
        }
        wn_add(stp4, stp4, one4, 4);
        wn_add(h->h_tstp4, h->h_tstp4, one4, 4);
        if (wr_mrd(inst, o8, mb8, 8) != 0) {
            rc = -1;
            break;
        }
        if (sret == 0) {
            if (h_mslc(inst, mb8 + 0, mb8 + 4, out_bytes) != 0) {
                c_eputs("host error: output slice out of bounds\n");
                rc = -1;
            }
            break;
        } else if (sret == 1) {
            if (h_mslc(inst, mb8 + 0, mb8 + 4, out_bytes) != 0 ||
                wr_mwr(inst, o12, z4, 4) != 0) {
                c_eputs("host error: flush slice out of bounds\n");
                rc = -1;
                break;
            }
        } else if (sret == 2) {
            bb_init(&req);
            bb_init(&reply);
            if (h_mslc(inst, mb8 + 0, mb8 + 4, &req) != 0 ||
                h_sreq(h, req.data, req.len, &reply) != 0 ||
                h_prep(&ctx, reply.data, reply.len) != 0) {
                bb_free(&req);
                bb_free(&reply);
                rc = -1;
                break;
            }
            bb_free(&req);
            bb_free(&reply);
        } else {
            c_eputs("host error: unexpected step() return value\n");
            rc = -1;
            break;
        }
    }
    if (rc == 0 && wn_cmpu(stp4, h->h_mstp4, 4) >= 0) {
        c_eputs("host error: max steps exceeded\n");
        rc = -1;
    }

    h->h_depth--;
    g_hctx = saved;
    wr_ifree(inst);
    wr_idel(inst);
    return rc;
}

/* hst_rwb: load binary `.wasm` bytes into a temporary `wr_mod_t` and execute. */
int hst_rwb(h, label, wasm_bytes, wasm_len, dend4, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
char *wasm_bytes;
int wasm_len;
char *dend4;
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
    rc = h_rmod(h, label, mod, dend4, in_bytes, in_len, out_bytes);
    wr_mdel(mod);
    return rc;
}

/* hst_rws: assemble Dc-WASM tokens via `wa_asmg` and execute via `hst_rwb`. */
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
    char dend4[4];
    int rc;

    bb_init(&wasm);
    has_yield = 0;
    wn_u32i(dend4, 32, 4);

    if (wa_asmg(h->h_grp, h->h_hpin ? &h->h_pin : C_NULL,
                src, src_len, &wasm, &has_yield, dend4, h->h_verb) != 0) {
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
    rc = hst_rwb(h, label, wasm.data, wasm.len, dend4,
                 in_bytes, in_len, out_bytes);
    bb_free(&wasm);
    return rc;
}

/*
 * hst_rdoc: compile `doc_bytes[0..doc_len-1]` via `Dc 1936 "Dc document
 * execution kernel"` and run the compiled Dc-WASM program on `din[0..din_len-1]`
 * (or pass through direct `Dc 552` / `Dc 1968` / `Dc 1943` kernel envelopes).
 */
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
    cp_t c0;
    cp_t dpin;
    cp_t wm_cp;
    cp_t saved_pin;
    cpbuf_t kernel_src;
    bytebuf_t kernel_out;
    cpbuf_t doc_wasm_src;
    int has_dpin;
    int saved_hp;
    int sk;
    int p0;
    int sn;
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

    sk = dm_skhd(doc_bytes, doc_len);
    has_dpin = hst_dpn(doc_bytes + sk, doc_len - sk, &dpin);
    if (has_dpin) {
        grp_gwm(h->h_grp, &wm_cp);
        if (!cp_is_zero(&wm_cp) && cp_cmp(&dpin, &wm_cp) > 0) {
            c_eputs("host error: document pin exceeds graph snapshot\n");
            cb_free(&kernel_src);
            bb_free(&kernel_out);
            cb_free(&doc_wasm_src);
            return -1;
        }
    }

    rc = hst_rws(h, "kernel-1936",
                 kernel_src.cdata, kernel_src.clen,
                 doc_bytes + sk, doc_len - sk,
                 &kernel_out);
    if (rc != 0) {
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    p0 = dm_skhd(kernel_out.data, kernel_out.len);
    if (p0 < kernel_out.len &&
        dt_dec1(kernel_out.data, kernel_out.len, &p0, &c0) == 0 &&
        cp_is_short(&c0, &sn) &&
        (sn == 552 || sn == 1968 || sn == 1943)) {
        bb_clear(doc_output);
        rc = bb_app(doc_output, kernel_out.data, kernel_out.len);
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return rc;
    }

    if (!has_dpin) {
        has_dpin = hst_dpn(kernel_out.data, kernel_out.len, &dpin);
    }

    if (dm_deca(kernel_out.data, kernel_out.len, &doc_wasm_src) != 0) {
        c_eputs("host error: kernel output is not valid DcMixed3/DcTF\n");
        cb_free(&kernel_src);
        bb_free(&kernel_out);
        cb_free(&doc_wasm_src);
        return -1;
    }

    saved_hp = h->h_hpin;
    cp_copy(&saved_pin, &h->h_pin);
    if (has_dpin) {
        h->h_hpin = 1;
        cp_copy(&h->h_pin, &dpin);
    }
    rc = hst_rws(h, "document",
                 doc_wasm_src.cdata, doc_wasm_src.clen,
                 din, din_len,
                 doc_output);
    h->h_hpin = saved_hp;
    cp_copy(&h->h_pin, &saved_pin);

    cb_free(&kernel_src);
    bb_free(&kernel_out);
    cb_free(&doc_wasm_src);
    return rc;
}
