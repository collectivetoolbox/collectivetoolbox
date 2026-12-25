#include "compat.h"
#include "vmem.h"
#include "wr_be.h"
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
 * p_wrun.c -- `dc-wrun`: 16-bit Research UNIX V4/V5 WebAssembly execution &
 * checkpoint/resume pass.
 *
 * Drives a single guest WebAssembly module over the 32-byte mailbox ABI using
 * `vmem_t`-paged bytecode (`wr_ldfl`) and linear memory (`wi_mem`), streaming
 * arbitrarily large (`> 32 KiB`) mailbox inputs/outputs directly between disk
 * files and linear memory in 256-byte chunks.
 *
 * Exit status contract with `dc-exec` (`p_sup.c`):
 *   0 - `step()` returned `0` (module complete; output accumulated in `out_f`)
 *   2 - guest called `env.__ctb_capability_yield` (`WR_EYLD` checkpoint saved)
 *   3 - `step()` returned `2` (step-level request; checkpoint saved)
 *   1 - guest trapped, exceeded step limit, or encountered an I/O error
 */

extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_cmpu();
extern int wn_add();
extern int wn_sub();

/* pw_atoi: parse non-negative decimal integer string `s`. */
int pw_atoi(s)
char *s;
{
    int v;
    v = 0;
    while (*s >= '0' && *s <= '9') {
        v = v * 10 + (*s - '0');
        s++;
    }
    return v;
}

/* pw_al84: round 32-bit `in4` up to the next 8-byte boundary in `out4`. */
int pw_al84(in4, out4)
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

/* pw_max4: if `cand4 > best4` (unsigned 32-bit), copy `cand4` into `best4`. */
int pw_max4(best4, cand4)
char *best4;
char *cand4;
{
    if (wn_cmpu(cand4, best4, 4) > 0) wn_copy(best4, cand4, 4);
    return 0;
}

/* pw_sum4: `out4 = a4 + b4`, returning `-1` on 32-bit unsigned overflow. */
int pw_sum4(a4, b4, out4)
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

/* pw_fsz4: compute exact 32-bit byte length of file `path` into `out_sz4`. */
int pw_fsz4(path, out_sz4)
char *path;
char *out_sz4;
{
    C_FILE *c_open();
    C_FILE *fp;
    char buf[256];
    char n4[4];
    int nr;
    wn_zero(out_sz4, 4);
    fp = c_open(path, "rb");
    if (!fp) return -1;
    while ((nr = c_read(fp, buf, 256)) > 0) {
        wn_u32i(n4, nr, 4);
        if (pw_sum4(out_sz4, n4, out_sz4) != 0) {
            c_close(fp);
            return -1;
        }
    }
    c_close(fp);
    return 0;
}

/* pw_f2mm: stream file `path` into guest linear memory at `dst4`. */
int pw_f2mm(inst, dst4, path)
wr_inst_t *inst;
char *dst4;
char *path;
{
    C_FILE *c_open();
    C_FILE *fp;
    char buf[256];
    char cur4[4];
    char n4[4];
    int nr;
    fp = c_open(path, "rb");
    if (!fp) return -1;
    wn_copy(cur4, dst4, 4);
    while ((nr = c_read(fp, buf, 256)) > 0) {
        if (wr_mwr(inst, cur4, buf, nr) != 0) {
            c_close(fp);
            return -1;
        }
        wn_u32i(n4, nr, 4);
        wn_add(cur4, cur4, n4, 4);
    }
    c_close(fp);
    return 0;
}

/* pw_mm2f: stream guest slice `[ptr4 .. +len4)` to `path` (`app != 0` appends). */
int pw_mm2f(inst, ptr4, len4, path, app)
wr_inst_t *inst;
char *ptr4;
char *len4;
char *path;
int app;
{
    C_FILE *c_open();
    C_FILE *fp;
    char msz4[4];
    char end4[4];
    char cur4[4];
    char rem4[4];
    char c4[4];
    char buf[256];
    int chunk;

    wr_msz4(inst, msz4);
    if (pw_sum4(ptr4, len4, end4) != 0 || wn_cmpu(end4, msz4, 4) > 0) {
        return -1;
    }
    if (app) {
        fp = c_open(path, "r+");
        if (!fp) fp = c_open(path, "wb");
        else c_seek(fp, 0, C_SEND);
    } else {
        fp = c_open(path, "wb");
    }
    if (!fp) return -1;

    wn_copy(cur4, ptr4, 4);
    wn_copy(rem4, len4, 4);
    while (!wn_eqz(rem4, 4)) {
        if (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0) {
            chunk = rem4[0] & 0377;
        } else {
            chunk = 256;
        }
        if (wr_mrd(inst, cur4, buf, chunk) != 0 ||
            c_write(fp, buf, chunk) != chunk) {
            c_close(fp);
            return -1;
        }
        wn_u32i(c4, chunk, 4);
        wn_add(cur4, cur4, c4, 4);
        wn_sub(rem4, rem4, c4, 4);
    }
    c_close(fp);
    return 0;
}

/* pw_prep: stage reply file `rep_f` into guest mailbox above high-water mark. */
int pw_prep(inst, hidx, dend4, rep_f)
wr_inst_t *inst;
int hidx;
char *dend4;
char *rep_f;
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

    if (pw_fsz4(rep_f, rlen4) != 0) return -1;
    wn_zero(z4, 4);
    if (wr_mrd(inst, z4, mb, 16) != 0) return -1;

    wn_u32i(base4, WR_MEM_BASE, 4);
    pw_max4(base4, dend4);
    if (pw_sum4(mb + 0, mb + 4, end4) == 0) pw_max4(base4, end4);
    if (pw_sum4(mb + 8, mb + 12, end4) == 0) pw_max4(base4, end4);
    if (hidx >= 0) {
        wr_gg32(inst, hidx, heap4);
        pw_max4(base4, heap4);
    }

    pw_al84(base4, nptr4);
    wn_u32i(pad8, 8, 4);
    if (pw_sum4(nptr4, rlen4, tmp4) != 0 ||
        pw_sum4(tmp4, pad8, need4) != 0 ||
        wr_mgr4(inst, need4) != 0) return -1;
    if (!wn_eqz(rlen4, 4) && pw_f2mm(inst, nptr4, rep_f) != 0) return -1;

    wn_copy(mb + 0, nptr4, 4);
    wn_copy(mb + 4, rlen4, 4);
    if (wr_mwr(inst, z4, mb, 8) != 0) return -1;
    wn_u32i(o12, 12, 4);
    if (wr_mwr(inst, o12, z4, 4) != 0) return -1;

    if (hidx >= 0) {
        pw_al84(tmp4, heap4);
        wr_gs32(inst, hidx, heap4);
    }
    return 0;
}

/* pw_rstp / pw_wstp: read/write 8-byte `(cur_stp4, max_stp4)` step state file. */
int pw_rstp(path, cur4, max4)
char *path;
char *cur4;
char *max4;
{
    C_FILE *c_open();
    C_FILE *fp;
    char b8[8];
    fp = c_open(path, "rb");
    if (!fp) return -1;
    if (c_read(fp, b8, 8) != 8) { c_close(fp); return -1; }
    c_close(fp);
    wn_copy(cur4, b8 + 0, 4);
    wn_copy(max4, b8 + 4, 4);
    return 0;
}

int pw_wstp(path, cur4, max4)
char *path;
char *cur4;
char *max4;
{
    C_FILE *c_open();
    C_FILE *fp;
    char b8[8];
    wn_copy(b8 + 0, cur4, 4);
    wn_copy(b8 + 4, max4, 4);
    fp = c_open(path, "wb");
    if (!fp) return -1;
    if (c_write(fp, b8, 8) != 8) { c_close(fp); return -1; }
    c_close(fp);
    return 0;
}

/*
 * pw_loop: drive `step()` (optionally finishing an already-resumed call first
 * when `did_resm != 0`), checkpointing on yield (`2` or `3`) or freeing on `0`/`1`.
 */
int pw_loop(mod, inst, step_fn, did_resm, first_rc, first_sr,
            st_f, req_f, out_f, stp_f, cur4, max4)
wr_mod_t *mod;
wr_inst_t *inst;
int step_fn;
int did_resm;
int first_rc;
int first_sr;
char *st_f;
char *req_f;
char *out_f;
char *stp_f;
char *cur4;
char *max4;
{
    char z4[4];
    char o8[4];
    char o12[4];
    char one4[4];
    char mb8[8];
    int rc;
    int sret;
    int use_first;

    wn_zero(z4, 4);
    wn_u32i(o8, 8, 4);
    wn_u32i(o12, 12, 4);
    wn_u32i(one4, 1, 4);
    use_first = did_resm;

    for (;;) {
        if (!use_first && wn_cmpu(cur4, max4, 4) >= 0) {
            c_eputs("dc-wrun: max steps exceeded\n");
            wr_ifree(inst);
            return 1;
        }
        if (use_first) {
            rc = first_rc;
            sret = first_sr;
            use_first = 0;
        } else {
            sret = 0;
            rc = wr_call(inst, step_fn, &sret);
        }

        if (rc == 2) {
            if (wr_mrd(inst, o8, mb8, 8) != 0 ||
                pw_mm2f(inst, mb8 + 0, mb8 + 4, req_f, 0) != 0 ||
                pw_wstp(stp_f, cur4, max4) != 0 ||
                wr_isav(inst, st_f) != 0) {
                wr_ifree(inst);
                return 1;
            }
            return 2;
        }
        if (rc != 0) {
            c_eputs("dc-wrun: trap in step()\n");
            wr_ifree(inst);
            return 1;
        }

        wn_add(cur4, cur4, one4, 4);
        if (wr_mrd(inst, o8, mb8, 8) != 0) {
            wr_ifree(inst);
            return 1;
        }
        if (sret == 0) {
            if (pw_mm2f(inst, mb8 + 0, mb8 + 4, out_f, 1) != 0 ||
                pw_wstp(stp_f, cur4, max4) != 0) {
                wr_ifree(inst);
                return 1;
            }
            wr_ifree(inst);
            return 0;
        } else if (sret == 1) {
            if (pw_mm2f(inst, mb8 + 0, mb8 + 4, out_f, 1) != 0 ||
                wr_mwr(inst, o12, z4, 4) != 0) {
                wr_ifree(inst);
                return 1;
            }
        } else if (sret == 2) {
            if (pw_mm2f(inst, mb8 + 0, mb8 + 4, req_f, 0) != 0 ||
                pw_wstp(stp_f, cur4, max4) != 0 ||
                wr_isav(inst, st_f) != 0) {
                wr_ifree(inst);
                return 1;
            }
            return 3;
        } else {
            wr_ifree(inst);
            return 1;
        }
    }
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    wr_mod_t *wr_mnew();
    wr_inst_t *wr_inew();
    char *cmd;
    char *wdir;
    int ram_kb;
    char *wasm_f;
    char *meta_f;
    char *in_f;
    char *pin_f;
    char *st_f;
    char *rep_f;
    char *req_f;
    char *out_f;
    char *stp_f;
    int mode;
    int step_fn;
    int hidx;
    int rrc;
    int sret;
    int exit_rc;
    wr_mod_t *mod;
    wr_inst_t *inst;
    C_FILE *fp;
    char dend4[4];
    char cur4[4];
    char max4[4];
    char base4[4];
    char hp4[4];
    char iptr4[4];
    char ilen4[4];
    char optr4[4];
    char resv4[4];
    char end4[4];
    char z4[4];
    char mb[32];

    if (argc < 11) return 1;
    cmd = argv[1];
    wdir = argv[2];
    ram_kb = pw_atoi(argv[3]);
    vm_cfg(wdir, ram_kb);

    if (c_scmp(cmd, "init") == 0) {
        if (argc < 12) return 1;
        wasm_f = argv[4];
        meta_f = argv[5];
        in_f = argv[6];
        pin_f = argv[7];
        st_f = argv[8];
        req_f = argv[9];
        out_f = argv[10];
        stp_f = argv[11];

        fp = c_open(meta_f, "rb");
        if (!fp || c_read(fp, dend4, 4) != 4) {
            if (fp) c_close(fp);
            return 1;
        }
        c_close(fp);

        fp = c_open(pin_f, "rb");
        if (!fp || c_read(fp, mb + 16, 16) != 16) {
            if (fp) c_close(fp);
            return 1;
        }
        c_close(fp);

        if (pw_rstp(stp_f, cur4, max4) != 0 ||
            pw_fsz4(in_f, ilen4) != 0) return 1;

        fp = c_open(out_f, "wb");
        if (!fp) return 1;
        c_close(fp);

        mod = wr_mnew();
        if (!mod) return 1;
        if (wr_ldfl(mod, wasm_f) != 0) { wr_mdel(mod); return 1; }
        inst = wr_inew();
        if (!inst) { wr_mdel(mod); return 1; }
        wr_ayld(inst, C_NULL);
        wr_syld(inst, 1);
        if (wr_init(inst, mod) != 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }
        step_fn = wr_fexp(mod, "step", WR_KFUNC);
        if (step_fn < 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }
        hidx = wr_fexp(mod, "__heap_ptr", WR_KGLOB);

        wn_u32i(base4, WR_MEM_BASE, 4);
        pw_max4(base4, dend4);
        if (hidx >= 0) {
            wr_gg32(inst, hidx, hp4);
            pw_max4(base4, hp4);
        }
        pw_al84(base4, iptr4);
        if (pw_sum4(iptr4, ilen4, end4) != 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }
        pw_al84(end4, optr4);
        wn_u32i(resv4, 1024, 4);
        pw_max4(resv4, ilen4);
        if (pw_sum4(resv4, ilen4, resv4) != 0 ||
            pw_sum4(optr4, resv4, end4) != 0 ||
            wr_mgr4(inst, end4) != 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }
        if (!wn_eqz(ilen4, 4) && pw_f2mm(inst, iptr4, in_f) != 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }

        wn_zero(z4, 4);
        wn_copy(mb + 0, iptr4, 4);
        wn_copy(mb + 4, ilen4, 4);
        wn_copy(mb + 8, optr4, 4);
        wn_zero(mb + 12, 4);
        if (wr_mwr(inst, z4, mb, 32) != 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }
        if (hidx >= 0) wr_gs32(inst, hidx, end4);

        exit_rc = pw_loop(mod, inst, step_fn, 0, 0, 0,
                          st_f, req_f, out_f, stp_f, cur4, max4);
        wr_idel(inst);
        wr_mdel(mod);
        return exit_rc;
    }

    if (c_scmp(cmd, "resm") == 0) {
        if (argc < 12) return 1;
        mode = pw_atoi(argv[4]);
        wasm_f = argv[5];
        meta_f = argv[6];
        st_f = argv[7];
        rep_f = argv[8];
        req_f = argv[9];
        out_f = argv[10];
        stp_f = argv[11];

        fp = c_open(meta_f, "rb");
        if (!fp || c_read(fp, dend4, 4) != 4) {
            if (fp) c_close(fp);
            return 1;
        }
        c_close(fp);
        if (pw_rstp(stp_f, cur4, max4) != 0) return 1;

        mod = wr_mnew();
        if (!mod) return 1;
        if (wr_ldfl(mod, wasm_f) != 0) { wr_mdel(mod); return 1; }
        inst = wr_inew();
        if (!inst) { wr_mdel(mod); return 1; }
        wr_ayld(inst, C_NULL);
        wr_syld(inst, 1);
        if (wr_irst(inst, mod, st_f) != 0) {
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }
        step_fn = wr_fexp(mod, "step", WR_KFUNC);
        hidx = wr_fexp(mod, "__heap_ptr", WR_KGLOB);
        if (step_fn < 0 || pw_prep(inst, hidx, dend4, rep_f) != 0) {
            wr_ifree(inst);
            wr_idel(inst);
            wr_mdel(mod);
            return 1;
        }

        if (mode == 2) {
            sret = 0;
            rrc = wr_resm(inst, &sret);
            exit_rc = pw_loop(mod, inst, step_fn, 1, rrc, sret,
                              st_f, req_f, out_f, stp_f, cur4, max4);
        } else {
            exit_rc = pw_loop(mod, inst, step_fn, 0, 0, 0,
                              st_f, req_f, out_f, stp_f, cur4, max4);
        }
        wr_idel(inst);
        wr_mdel(mod);
        return exit_rc;
    }

    return 1;
}
