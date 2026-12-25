#include "compat.h"
#include "vmem.h"
#include "wr_val.h"
#include "wasmrt.h"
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
 * p_wrun.c -- `dc-wrun`: 16-bit Research UNIX V4/V5 core WebAssembly bytecode
 * execution & checkpoint/resume pass (`< 44 KiB`).
 *
 * Exit status contract with `dc-exec` (`p_sup2.c`):
 *   0 - `step()` returned `0` (complete; output appended to `out_f`)
 *   2 - guest called `env.__ctb_capability_yield` (`WR_EYLD` checkpoint saved)
 *   3 - `step()` returned `2` (step-level request; checkpoint saved)
 *   4 - frame reached `0xFC` or `0xFD` extended opcode (`WR_EXOP` saved for `dc-wxop`)
 *   1 - guest trapped, exceeded `--max-steps`, or encountered an I/O error
 */

int wx_xfc(inst, r, f)
struct wr_wins *inst;
struct wr_rdr *r;
struct wr_frm *f;
{
    return WR_EXOP;
}

int ws_simd(mem, r, f)
vmem_t *mem;
struct wr_rdr *r;
struct wr_frm *f;
{
    return WR_EXOP;
}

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

int pw_fexp(mod, name, kind)
struct wr_wmod *mod;
char *name;
int kind;
{
    int i;
    for (i = 0; i < mod->wm_nexp; i++) {
        if (mod->wm_exp[i].sy_knd == kind &&
            c_scmp(mod->wm_exp[i].sy_nam, name) == 0) {
            return mod->wm_exp[i].sy_idx;
        }
    }
    return -1;
}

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

int pw_max4(best4, cand4)
char *best4;
char *cand4;
{
    if (wn_cmpu(cand4, best4, 4) > 0) wn_copy(best4, cand4, 4);
    return 0;
}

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

int pw_mgro(inst, need4)
struct wr_wins *inst;
char *need4;
{
    char n8[8];
    char p8[8];
    char d4[4];
    char o4[4];
    if (wn_cmpu(need4, inst->wi_mem.vm_sz4, 4) <= 0) return 0;
    wn_zero(n8, 8); wn_copy(n8, need4, 4);
    wn_zero(p8, 8); p8[0] = 0377; p8[1] = 0377;
    wn_add(n8, n8, p8, 8);
    wn_shru(n8, n8, 16, 8);
    if (n8[4] != 0 || n8[5] != 0 || n8[6] != 0 || n8[7] != 0) return -1;
    if (wn_cmpu(n8, inst->wi_mpgs, 4) <= 0) return 0;
    wn_sub(d4, n8, inst->wi_mpgs, 4);
    return we_mgr4(inst, d4, o4);
}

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

int pw_f2mm(mem, dst4, path)
vmem_t *mem;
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
        if (vm_wr(mem, cur4, buf, nr) != 0) {
            c_close(fp);
            return -1;
        }
        wn_u32i(n4, nr, 4);
        wn_add(cur4, cur4, n4, 4);
    }
    c_close(fp);
    return 0;
}

int pw_mm2f(mem, ptr4, len4, path, app)
vmem_t *mem;
char *ptr4;
char *len4;
char *path;
int app;
{
    C_FILE *c_open();
    C_FILE *fp;
    char end4[4];
    char cur4[4];
    char rem4[4];
    char c4[4];
    char buf[256];
    int chunk;

    if (pw_sum4(ptr4, len4, end4) != 0 ||
        wn_cmpu(end4, mem->vm_sz4, 4) > 0) return -1;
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
        if (vm_rd(mem, cur4, buf, chunk) != 0 ||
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

int pw_prep(inst, hidx, dend4, rep_f)
struct wr_wins *inst;
int hidx;
char *dend4;
char *rep_f;
{
    char *c_mcpy();
    char z4[4];
    char o12[4];
    char mb[16];
    char base4[4];
    char end4[4];
    char nptr4[4];
    char rlen4[4];
    char pad8[4];
    char tmp4[4];
    char need4[4];

    if (pw_fsz4(rep_f, rlen4) != 0) return -1;
    wn_zero(z4, 4);
    if (vm_rd(&inst->wi_mem, z4, mb, 16) != 0) return -1;

    base4[0] = 0; base4[1] = 4; base4[2] = 0; base4[3] = 0; /* 1024 */
    pw_max4(base4, dend4);
    if (pw_sum4(mb + 0, mb + 4, end4) == 0) pw_max4(base4, end4);
    if (pw_sum4(mb + 8, mb + 12, end4) == 0) pw_max4(base4, end4);
    if (hidx >= 0 && hidx < inst->wi_nglb) {
        pw_max4(base4, inst->wi_glb[hidx].gb_val);
    }

    pw_al84(base4, nptr4);
    wn_u32i(pad8, 8, 4);
    if (pw_sum4(nptr4, rlen4, tmp4) != 0 ||
        pw_sum4(tmp4, pad8, need4) != 0 ||
        pw_mgro(inst, need4) != 0) return -1;
    if (!wn_eqz(rlen4, 4) && pw_f2mm(&inst->wi_mem, nptr4, rep_f) != 0) {
        return -1;
    }

    wn_copy(mb + 0, nptr4, 4);
    wn_copy(mb + 4, rlen4, 4);
    if (vm_wr(&inst->wi_mem, z4, mb, 8) != 0) return -1;
    wn_u32i(o12, 12, 4);
    if (vm_wr(&inst->wi_mem, o12, z4, 4) != 0) return -1;

    if (hidx >= 0 && hidx < inst->wi_nglb && inst->wi_glb[hidx].gb_mut) {
        pw_al84(tmp4, need4);
        wn_zero(inst->wi_glb[hidx].gb_val, 16);
        c_mcpy(inst->wi_glb[hidx].gb_val, need4, 4);
    }
    return 0;
}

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

int pw_pstp(mod, inst, step_fn)
struct wr_wmod *mod;
struct wr_wins *inst;
int step_fn;
{
    struct wr_frm *f;
    if (we_fgro(inst) != WR_OK ||
        we_fget(&f, mod->wm_fnc[step_fn].fd_nloc) != WR_OK) return -1;
    if (we_inif(mod, f, step_fn, C_NULL, 0) != WR_OK) {
        we_fput(f);
        return -1;
    }
    inst->wi_frm[inst->wi_nfrm++] = f;
    return 0;
}

int pw_exit(mod, inst, code)
struct wr_wmod *mod;
struct wr_wins *inst;
int code;
{
    if (inst->wi_mem.vm_id > 0) {
        vm_det(&inst->wi_mem);
        inst->wi_mem.vm_pgd = 0;
        inst->wi_mem.vm_ram = C_NULL;
        inst->wi_mem.vm_msh = -1;
    }
    we_free(inst);
    we_mdet(mod);
    return code;
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    char *c_mset();
    int mode;
    int ram_kb;
    char *mod_f;
    char *st_f;
    char *meta_f;
    char *rep_f;
    char *req_f;
    char *out_f;
    char *stp_f;
    struct wr_wmod mod;
    struct wr_wins inst;
    struct wr_val res[1];
    int step_fn;
    int hidx;
    int err;
    int sret;
    C_FILE *fp;
    char dend4[4];
    char cur4[4];
    char max4[4];
    char z4[4];
    char o8[4];
    char o12[4];
    char one4[4];
    char mb8[8];

    if (argc < 11) return 1;
    mode   = pw_atoi(argv[1]);
    ram_kb = pw_atoi(argv[3]);
    vm_cfg(argv[2], ram_kb);
    mod_f  = argv[4];
    st_f   = argv[5];
    meta_f = argv[6];
    rep_f  = argv[7];
    req_f  = argv[8];
    out_f  = argv[9];
    stp_f  = argv[10];

    if (pw_rstp(stp_f, cur4, max4) != 0) return 1;
    c_mset(&mod, 0, sizeof mod);
    c_mset(&inst, 0, sizeof inst);
    if (we_mres(&mod, mod_f) != WR_OK) return 1;
    if (we_ires(&inst, &mod, st_f) != WR_OK) {
        we_mdet(&mod);
        return 1;
    }
    inst.wi_ychn = 1;
    step_fn = pw_fexp(&mod, "step", 0);
    hidx = pw_fexp(&mod, "__heap_ptr", 3);
    if (step_fn < 0) return pw_exit(&mod, &inst, 1);

    if (mode == 2 || mode == 3) {
        fp = c_open(meta_f, "rb");
        if (!fp || c_read(fp, dend4, 4) != 4) {
            if (fp) c_close(fp);
            return pw_exit(&mod, &inst, 1);
        }
        c_close(fp);
        if (pw_prep(&inst, hidx, dend4, rep_f) != 0) {
            return pw_exit(&mod, &inst, 1);
        }
    }
    if (mode == 3) {
        if (wn_cmpu(cur4, max4, 4) >= 0) {
            c_eputs("dc-wrun: max steps exceeded\n");
            return pw_exit(&mod, &inst, 1);
        }
        if (pw_pstp(&mod, &inst, step_fn) != 0) {
            return pw_exit(&mod, &inst, 1);
        }
    }

    wn_zero(z4, 4);
    wn_u32i(o8, 8, 4);
    wn_u32i(o12, 12, 4);
    wn_u32i(one4, 1, 4);

    for (;;) {
        wn_zero(res[0].vl_b, 16);
        res[0].vl_typ = WR_TI32;
        err = we_run(&inst, res, 1);
        if (err == WR_EXOP) {
            if (pw_wstp(stp_f, cur4, max4) != 0 ||
                we_isav(&inst, st_f) != WR_OK) {
                return pw_exit(&mod, &inst, 1);
            }
            return pw_exit(&mod, &inst, 4);
        }
        if (err == WR_EYLD) {
            if (vm_rd(&inst.wi_mem, o8, mb8, 8) != 0 ||
                pw_mm2f(&inst.wi_mem, mb8 + 0, mb8 + 4, req_f, 0) != 0 ||
                pw_wstp(stp_f, cur4, max4) != 0 ||
                we_isav(&inst, st_f) != WR_OK) {
                return pw_exit(&mod, &inst, 1);
            }
            return pw_exit(&mod, &inst, 2);
        }
        if (err != WR_OK) {
            c_eputs("dc-wrun: trap in step()\n");
            return pw_exit(&mod, &inst, 1);
        }

        sret = wn_g16(res[0].vl_b);
        wn_add(cur4, cur4, one4, 4);
        if (vm_rd(&inst.wi_mem, o8, mb8, 8) != 0) {
            return pw_exit(&mod, &inst, 1);
        }
        if (sret == 0) {
            if (pw_mm2f(&inst.wi_mem, mb8 + 0, mb8 + 4, out_f, 1) != 0 ||
                pw_wstp(stp_f, cur4, max4) != 0 ||
                we_isav(&inst, st_f) != WR_OK) {
                return pw_exit(&mod, &inst, 1);
            }
            return pw_exit(&mod, &inst, 0);
        } else if (sret == 1) {
            if (pw_mm2f(&inst.wi_mem, mb8 + 0, mb8 + 4, out_f, 1) != 0 ||
                vm_wr(&inst.wi_mem, o12, z4, 4) != 0) {
                return pw_exit(&mod, &inst, 1);
            }
            if (wn_cmpu(cur4, max4, 4) >= 0) {
                c_eputs("dc-wrun: max steps exceeded\n");
                return pw_exit(&mod, &inst, 1);
            }
            if (pw_pstp(&mod, &inst, step_fn) != 0) {
                return pw_exit(&mod, &inst, 1);
            }
        } else if (sret == 2) {
            if (pw_mm2f(&inst.wi_mem, mb8 + 0, mb8 + 4, req_f, 0) != 0 ||
                pw_wstp(stp_f, cur4, max4) != 0 ||
                we_isav(&inst, st_f) != WR_OK) {
                return pw_exit(&mod, &inst, 1);
            }
            return pw_exit(&mod, &inst, 3);
        } else {
            return pw_exit(&mod, &inst, 1);
        }
    }
}
