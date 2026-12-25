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
 * p_wini.c -- `dc-wini`: 16-bit Research UNIX V4/V5 WebAssembly module parser,
 * instance & 32-byte mailbox initializer (`init`), capability-reply stager
 * (`prep`), and swap-shard destructor (`drop`) pass (`< 45 KiB`).
 */

int wi_atoi(s)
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

int wi_al84(in4, out4)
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

int wi_max4(best4, cand4)
char *best4;
char *cand4;
{
    if (wn_cmpu(cand4, best4, 4) > 0) wn_copy(best4, cand4, 4);
    return 0;
}

int wi_sum4(a4, b4, out4)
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

int wi_fsz4(path, out_sz4)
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
        if (wi_sum4(out_sz4, n4, out_sz4) != 0) {
            c_close(fp);
            return -1;
        }
    }
    c_close(fp);
    return 0;
}

int wi_f2mm(mem, dst4, path)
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

int wi_mgro(inst, need4)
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

int wi_prep(mod_f, st_f, meta_f, rep_f, stp_f, mode)
char *mod_f;
char *st_f;
char *meta_f;
char *rep_f;
char *stp_f;
int mode;
{
    C_FILE *c_open();
    char *c_mset();
    char *c_mcpy();
    struct wr_wmod mod;
    struct wr_wins inst;
    struct wr_frm *f;
    C_FILE *fp;
    int step_fn;
    int hidx;
    char dend4[4];
    char b8[8];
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

    fp = c_open(meta_f, "rb");
    if (!fp || c_read(fp, dend4, 4) != 4) {
        if (fp) c_close(fp);
        return 1;
    }
    c_close(fp);

    if (mode == 3) {
        fp = c_open(stp_f, "rb");
        if (!fp || c_read(fp, b8, 8) != 8) {
            if (fp) c_close(fp);
            return 1;
        }
        c_close(fp);
        if (wn_cmpu(b8, b8 + 4, 4) >= 0) {
            c_eputs("dc-wini: max steps exceeded\n");
            return 1;
        }
    }

    if (wi_fsz4(rep_f, rlen4) != 0) return 1;
    c_mset(&mod, 0, sizeof mod);
    c_mset(&inst, 0, sizeof inst);
    if (we_mres(&mod, mod_f) != WR_OK) return 1;
    if (we_ires(&inst, &mod, st_f) != WR_OK) {
        we_mdet(&mod);
        return 1;
    }
    step_fn = wp_fexp(&mod, "step", 0);
    hidx = wp_fexp(&mod, "__heap_ptr", 3);
    if (step_fn < 0) goto pfail;

    wn_zero(z4, 4);
    if (vm_rd(&inst.wi_mem, z4, mb, 16) != 0) goto pfail;

    base4[0] = 0; base4[1] = 4; base4[2] = 0; base4[3] = 0;
    wi_max4(base4, dend4);
    if (wi_sum4(mb + 0, mb + 4, end4) == 0) wi_max4(base4, end4);
    if (wi_sum4(mb + 8, mb + 12, end4) == 0) wi_max4(base4, end4);
    if (hidx >= 0 && hidx < inst.wi_nglb) {
        wi_max4(base4, inst.wi_glb[hidx].gb_val);
    }

    wi_al84(base4, nptr4);
    wn_u32i(pad8, 8, 4);
    if (wi_sum4(nptr4, rlen4, tmp4) != 0 ||
        wi_sum4(tmp4, pad8, need4) != 0 ||
        wi_mgro(&inst, need4) != 0) goto pfail;
    if (!wn_eqz(rlen4, 4) && wi_f2mm(&inst.wi_mem, nptr4, rep_f) != 0) {
        goto pfail;
    }

    wn_copy(mb + 0, nptr4, 4);
    wn_copy(mb + 4, rlen4, 4);
    if (vm_wr(&inst.wi_mem, z4, mb, 8) != 0) goto pfail;
    wn_u32i(o12, 12, 4);
    if (vm_wr(&inst.wi_mem, o12, z4, 4) != 0) goto pfail;

    if (hidx >= 0 && hidx < inst.wi_nglb && inst.wi_glb[hidx].gb_mut) {
        wi_al84(tmp4, need4);
        wn_zero(inst.wi_glb[hidx].gb_val, 16);
        c_mcpy(inst.wi_glb[hidx].gb_val, need4, 4);
    }

    if (mode == 3) {
        if (we_fgro(&inst) != WR_OK ||
            we_fget(&f, mod.wm_fnc[step_fn].fd_nloc) != WR_OK) goto pfail;
        if (we_inif(&mod, f, step_fn, C_NULL, 0) != WR_OK) {
            we_fput(f);
            goto pfail;
        }
        inst.wi_frm[inst.wi_nfrm++] = f;
    }

    if (we_isav(&inst, st_f) != WR_OK) goto pfail;
    inst.wi_mem.vm_pgd = 0;
    inst.wi_mem.vm_ram = C_NULL;
    inst.wi_mem.vm_msh = -1;
    we_free(&inst);
    we_mdet(&mod);
    return 0;

pfail:
    if (inst.wi_mem.vm_id > 0) {
        vm_det(&inst.wi_mem);
        inst.wi_mem.vm_pgd = 0;
        inst.wi_mem.vm_ram = C_NULL;
        inst.wi_mem.vm_msh = -1;
    }
    we_free(&inst);
    we_mdet(&mod);
    return 1;
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    char *c_mset();
    char *c_mcpy();
    char *cmd;
    char *wdir;
    int ram_kb;
    char *wasm_f;
    char *meta_f;
    char *in_f;
    char *pin_f;
    char *mod_f;
    char *st_f;
    char *out_f;
    struct wr_wmod mod;
    struct wr_wins inst;
    struct wr_frm *sfrm;
    struct wr_frm *f;
    int step_fn;
    int hidx;
    C_FILE *fp;
    char dend4[4];
    char base4[4];
    char iptr4[4];
    char ilen4[4];
    char optr4[4];
    char resv4[4];
    char end4[4];
    char z4[4];
    char mb[32];

    if (argc < 6) return c_exit(1);
    cmd = argv[1];
    wdir = argv[2];
    ram_kb = wi_atoi(argv[3]);
    vm_cfg(wdir, ram_kb);

    if (c_scmp(cmd, "drop") == 0) {
        we_mdrp(argv[4], argv[5]);
        return c_exit(0);
    }
    if (c_scmp(cmd, "prep") == 0) {
        if (argc < 10) return c_exit(1);
        return c_exit(wi_prep(argv[4], argv[5], argv[6], argv[7], argv[8],
                              wi_atoi(argv[9])));
    }

    if (c_scmp(cmd, "init") != 0 || argc < 11) return c_exit(1);
    wasm_f = argv[4];
    meta_f = argv[5];
    in_f   = argv[6];
    pin_f  = argv[7];
    mod_f  = argv[8];
    st_f   = argv[9];
    out_f  = argv[10];

    fp = c_open(meta_f, "rb");
    if (!fp || c_read(fp, dend4, 4) != 4) {
        if (fp) c_close(fp);
        return c_exit(1);
    }
    c_close(fp);

    fp = c_open(pin_f, "rb");
    if (!fp || c_read(fp, mb + 16, 16) != 16) {
        if (fp) c_close(fp);
        return c_exit(1);
    }
    c_close(fp);

    if (wi_fsz4(in_f, ilen4) != 0) return c_exit(1);
    fp = c_open(out_f, "wb");
    if (!fp) return c_exit(1);
    c_close(fp);

    c_mset(&mod, 0, sizeof mod);
    c_mset(&inst, 0, sizeof inst);
    if (wp_ldfl(&mod, wasm_f) != WR_OK) return c_exit(1);
    inst.wi_ychn = 1;
    if (we_pini(&inst, &mod) != WR_OK) {
        we_free(&inst);
        wp_free(&mod);
        return c_exit(1);
    }

    step_fn = wp_fexp(&mod, "step", 0);
    if (step_fn < 0 || step_fn < mod.wm_nif || step_fn >= mod.wm_nfnc) {
        we_free(&inst);
        wp_free(&mod);
        return c_exit(1);
    }
    hidx = wp_fexp(&mod, "__heap_ptr", 3);

    base4[0] = 0; base4[1] = 4; base4[2] = 0; base4[3] = 0;
    wi_max4(base4, dend4);
    if (hidx >= 0 && hidx < inst.wi_nglb) {
        wi_max4(base4, inst.wi_glb[hidx].gb_val);
    }
    wi_al84(base4, iptr4);
    if (wi_sum4(iptr4, ilen4, end4) != 0) goto fail;
    wi_al84(end4, optr4);
    wn_u32i(resv4, 1024, 4);
    wi_max4(resv4, ilen4);
    if (wi_sum4(resv4, ilen4, resv4) != 0 ||
        wi_sum4(optr4, resv4, end4) != 0 ||
        wi_mgro(&inst, end4) != 0) goto fail;
    if (!wn_eqz(ilen4, 4) && wi_f2mm(&inst.wi_mem, iptr4, in_f) != 0) goto fail;

    wn_zero(z4, 4);
    wn_copy(mb + 0, iptr4, 4);
    wn_copy(mb + 4, ilen4, 4);
    wn_copy(mb + 8, optr4, 4);
    wn_zero(mb + 12, 4);
    if (vm_wr(&inst.wi_mem, z4, mb, 32) != 0) goto fail;
    if (hidx >= 0 && hidx < inst.wi_nglb && inst.wi_glb[hidx].gb_mut) {
        wn_zero(inst.wi_glb[hidx].gb_val, 16);
        c_mcpy(inst.wi_glb[hidx].gb_val, end4, 4);
    }

    sfrm = (inst.wi_nfrm > 0) ? inst.wi_frm[0] : C_NULL;
    inst.wi_nfrm = 0;
    if (we_fgro(&inst) != WR_OK ||
        we_fget(&f, mod.wm_fnc[step_fn].fd_nloc) != WR_OK) goto fail;
    if (we_inif(&mod, f, step_fn, C_NULL, 0) != WR_OK) {
        we_fput(f);
        goto fail;
    }
    inst.wi_frm[inst.wi_nfrm++] = f;
    if (sfrm) {
        if (we_fgro(&inst) != WR_OK) { we_fput(sfrm); goto fail; }
        inst.wi_frm[inst.wi_nfrm++] = sfrm;
    }

    if (we_msav(&mod, mod_f) != WR_OK ||
        we_isav(&inst, st_f) != WR_OK) {
        we_mdrp(mod_f, st_f);
        we_mdet(&mod);
        we_free(&inst);
        return c_exit(1);
    }
    inst.wi_mem.vm_pgd = 0;
    inst.wi_mem.vm_ram = C_NULL;
    inst.wi_mem.vm_msh = -1;
    we_mdet(&mod);
    we_free(&inst);
    return c_exit(0);

fail:
    we_free(&inst);
    wp_free(&mod);
    return c_exit(1);
}
