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
 * execution & checkpoint/resume pass (`< 48 KiB` unified non-split).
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

int pw_mm2f(mem, ptr4, len4, path, app)
vmem_t *mem;
char *ptr4;
char *len4;
char *path;
int app;
{
    C_FILE *c_open();
    C_FILE *fp;
    char a8[8];
    char b8[8];
    char s8[8];
    char cur4[4];
    char rem4[4];
    char c4[4];
    char buf[256];
    int chunk;

    wn_zero(a8, 8); wn_copy(a8, ptr4, 4);
    wn_zero(b8, 8); wn_copy(b8, len4, 4);
    wn_add(s8, a8, b8, 8);
    if (s8[4] != 0 || s8[5] != 0 || s8[6] != 0 || s8[7] != 0 ||
        wn_cmpu(s8, mem->vm_sz4, 4) > 0) return -1;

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
    return c_exit(code);
}

int main(argc, argv)
int argc;
char **argv;
{
    char *c_mset();
    char *mod_f;
    char *st_f;
    char *req_f;
    char *out_f;
    char *stp_f;
    struct wr_wmod mod;
    struct wr_wins inst;
    struct wr_val res[1];
    int step_fn;
    int err;
    int sret;
    char cur4[4];
    char max4[4];
    char z4[4];
    char o8[4];
    char o12[4];
    char one4[4];
    char mb8[8];

    if (argc < 8) return c_exit(1);
    vm_cfg(argv[1], pw_atoi(argv[2]));
    mod_f = argv[3];
    st_f  = argv[4];
    req_f = argv[5];
    out_f = argv[6];
    stp_f = argv[7];

    if (pw_rstp(stp_f, cur4, max4) != 0) return c_exit(1);
    c_mset(&mod, 0, sizeof mod);
    c_mset(&inst, 0, sizeof inst);
    if (we_mres(&mod, mod_f) != WR_OK) return c_exit(1);
    if (we_ires(&inst, &mod, st_f) != WR_OK) {
        we_mdet(&mod);
        return c_exit(1);
    }
    inst.wi_ychn = 1;
    step_fn = pw_fexp(&mod, "step", 0);
    if (step_fn < 0) return pw_exit(&mod, &inst, 1);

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
