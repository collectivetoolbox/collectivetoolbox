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
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   h_al8    - host_align8()
 *   h_r32    - host_read_le32()   (16-bit safe on PDP-11)
 *   h_w32    - host_write_le32()  (16-bit safe on PDP-11)
 *   h_wfbt   - host_write_file_bytes()
 *   h_prep   - host_prepare_reply()
 *   h_cyld   - host_capability_yield()
 *   hst_init - host_init()
 *   hst_free - host_free()
 *   h_rmod   - host_run_module()
 *   hst_rwb  - host_run_wasm_bytes()
 *   hst_rws  - host_run_wasm_source()
 *   hst_rdoc - host_run_document()
 */

/*
 * struct dc_actx (act_ctx_t):
 * Per-invocation frame pushed onto the global `g_hctx` chain while executing
 * a guest Wasm module, allowing the C yield callback `h_cyld` to locate the
 * active host state and guest instance.
 *   ax_host - owning execution host
 *   ax_mod  - loaded Wasm module being executed
 *   ax_inst - active Wasm instance
 *   ax_hidx - export index of `__heap_ptr` global (-1 if absent)
 *   ax_dend - initial linear-memory data end offset
 *   ax_lbl  - human-readable module label for diagnostics (e.g. "kernel-1936")
 *   ax_err  - set to 1 if a host yield callback encounters a fatal error
 *   ax_prev - saved outer context for nested module calls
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

/* Currently executing module context (used by yield callback h_cyld). */
act_ctx_t *g_hctx;

extern int h_mfree();
extern int h_sreq();
extern int wa_asm();
extern int grp_rsrc();
extern int grp_xwm();
extern int grp_gwm();

/* h_al8 (host_align8): round `x` up to the next 8-byte boundary. */
int h_al8(x)
int x;
{
    return (x + 7) & ~7;
}

/*
 * h_r32 (host_read_le32): read a little-endian integer from `p[0..3]`.
 * Uses low 16 bits on 16-bit PDP-11 `int` and full 32 bits on 32/64-bit hosts.
 */
int h_r32(p)
char *p;
{
    int sz;
    int lo;
    int hi;
    lo = (p[0] & 0377) | ((p[1] & 0377) << 8);
    sz = sizeof sz;
    if (sz >= 4) {
        hi = (p[2] & 0377) | ((p[3] & 0377) << 8);
        return lo | (hi << 16);
    }
    return lo;
}

/*
 * h_w32 (host_write_le32): write non-negative integer `v` as a 4-byte
 * little-endian value at `p[0..3]`.
 */
int h_w32(p, v)
char *p;
int v;
{
    int sz;
    sz = sizeof sz;
    p[0] = v & 0377;
    p[1] = (v >> 8) & 0377;
    if (sz >= 4) {
        p[2] = (v >> 16) & 0377;
        p[3] = (v >> 24) & 0377;
    } else {
        p[2] = 0;
        p[3] = 0;
    }
    return 0;
}

/*
 * h_wfbt (host_write_file_bytes): write `data[0..len-1]` to `path` in binary
 * mode. Returns 0 on success, -1 on open/write failure.
 */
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
 * h_prep (host_prepare_reply): copy `reply[0..reply_len-1]` into guest linear
 * memory above the current data/in/out/heap high-water mark, update ABI slots
 * mem[0..3] (in_ptr), mem[4..7] (in_len), mem[12..15] (out_len = 0), and
 * advance `__heap_ptr`. Returns 0 on success, -1 if memory growth fails.
 */
int h_prep(ctx, reply, reply_len)
act_ctx_t *ctx;
char *reply;
int reply_len;
{
    char *wr_mptr();
    char *c_mcpy();
    char *mem;     /* guest linear memory base pointer */
    int in_ptr;    /* ABI input slice pointer at mem[0..3] */
    int in_len;    /* ABI input slice length at mem[4..7] */
    int out_ptr;   /* ABI output slice pointer at mem[8..11] */
    int out_len;   /* ABI output slice length at mem[12..15] */
    int cur_heap;  /* current __heap_ptr global value */
    int base;      /* highest occupied byte offset in linear memory */
    int new_ptr;   /* 8-byte aligned destination offset for reply */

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

/*
 * h_cyld (host_capability_yield):
 * Backend callback wired to guest import `env.__ctb_capability_yield`.
 * Reads the request slice at ABI mem[8..15], dispatches it via h_sreq(),
 * and writes the reply back into guest linear memory via h_prep().
 * Sets `ctx->ax_err = 1` on any error.
 */
int h_cyld(in)
wr_inst_t *in;
{
    char *wr_mptr();
    act_ctx_t *ctx;  /* active host execution context from g_hctx */
    char *mem;       /* guest linear memory base pointer */
    int out_ptr;     /* guest request slice offset at mem[8..11] */
    int out_len;     /* guest request slice length at mem[12..15] */
    bytebuf_t reply; /* encoded host reply bytes */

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

/*
 * hst_init (host_init):
 * Zero-initialize `h`, attach opaque graph pointer `g`, and set defaults
 * (max recursion depth 16, max steps per module 100000).
 */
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

/*
 * hst_free (host_free):
 * Release memoization table entries, byte buffers, and cached active-query
 * Wasm module owned by `h`.
 */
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

/*
 * h_rmod (host_run_module):
 * Instantiate loaded Wasm module `mod`, populate the ABI header at mem[0..31]
 * (in_ptr, in_len, out_ptr, out_len, watermark codepoint), and drive exported
 * `step()` until it returns 0 (done), handling 1 (flush chunk) and 2 (host
 * capability request via h_sreq/h_prep). Writes collected output to `out_bytes`.
 * Returns 0 on success, -1 on trap/depth/bounds/step-limit error.
 */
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
    cp_t wm_cp;      /* graph watermark codepoint copied to mem[16..31] */
    wr_inst_t *inst; /* live Wasm instance */
    char *mem;       /* guest linear memory base pointer */
    int step_fn;     /* export index of `step()` function */
    int heap_idx;    /* export index of `__heap_ptr` global (-1 if absent) */
    int in_ptr;      /* aligned offset where in_bytes are staged */
    int out_ptr;     /* aligned offset reserved for guest output */
    int reserve;     /* extra headroom bytes reserved past out_ptr */
    int base;        /* high-water mark before placing in_bytes */
    int hp;          /* initial __heap_ptr value read from module */
    int steps;       /* step() iteration counter */
    int rc;          /* return code (0 = ok, -1 = error) */
    int sret;        /* return value from step(): 0=done, 1=flush, 2=request */
    int cur_op;      /* current out_ptr read back from mem[8..11] */
    int cur_ol;      /* current out_len read back from mem[12..15] */
    act_ctx_t ctx;   /* activation context pushed onto g_hctx */
    act_ctx_t *saved;/* previous g_hctx restored on exit */
    bytebuf_t reply; /* encoded reply for step() == 2 request */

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

/*
 * hst_rwb (host_run_wasm_bytes):
 * Load binary Wasm buffer `wasm_bytes[0..wasm_len-1]` into a temporary
 * wr_mod_t, execute it via h_rmod(), and free the module.
 */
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

/*
 * hst_rws (host_run_wasm_source):
 * Assemble Dc Wasm source codepoints `src[0..src_len-1]` with wa_asm(),
 * optionally dump the binary if `--dump-kernel` / `--dump-doc` is set, and
 * execute the assembled module via hst_rwb().
 */
int hst_rws(h, label, src, src_len, in_bytes, in_len, out_bytes)
dc_host_t *h;
char *label;
cp_t *src;
int src_len;
char *in_bytes;
int in_len;
bytebuf_t *out_bytes;
{
    bytebuf_t wasm; /* assembled binary Wasm output */
    int has_yield;  /* set by wa_asm if module imports yield */
    int data_end;   /* initial linear-memory data end offset */
    int rc;         /* return code (0 = ok, -1 = error) */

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

/*
 * hst_rdoc (host_run_document):
 * Top-level document runner: resolves and expands Dc 1936 (execution kernel),
 * runs it on `doc_bytes[0..doc_len-1]` to obtain the document's Dc Wasm
 * source, decodes that DcTF output, and runs it on `din[0..din_len-1]` into
 * `doc_output`. Returns 0 on success, -1 on error.
 */
int hst_rdoc(h, doc_bytes, doc_len, din, din_len, doc_output)
dc_host_t *h;
char *doc_bytes;
int doc_len;
char *din;
int din_len;
bytebuf_t *doc_output;
{
    cp_t kernel_val;     /* resolved graph node ID for Dc 1936 kernel */
    cp_t k1936;          /* short codepoint Dc 1936 */
    cpbuf_t kernel_src;  /* expanded Dc Wasm source for kernel 1936 */
    bytebuf_t kernel_out;/* raw DcTF bytes emitted by kernel 1936 */
    cpbuf_t doc_wasm_src;/* decoded Dc Wasm source for the target document */
    int rc;              /* return code (0 = ok, -1 = error) */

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
