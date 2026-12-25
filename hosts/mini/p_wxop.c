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
 * p_wxop.c -- `dc-wxop`: 16-bit Research UNIX V4/V5 extended WebAssembly
 * opcode (`0xFC` bulk memory/table & `0xFD` 128-bit SIMD) pass (`< 43 KiB`).
 */

int xo_atoi(s)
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

int xo_exit(mod, inst, code)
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
    struct wr_wmod mod;
    struct wr_wins inst;
    struct wr_frm *f;
    struct wr_fdef *fn;
    struct wr_rdr r;
    int op;
    int err;

    if (argc < 5) return c_exit(1);
    vm_cfg(argv[1], xo_atoi(argv[2]));

    c_mset(&mod, 0, sizeof mod);
    c_mset(&inst, 0, sizeof inst);
    if (we_mres(&mod, argv[3]) != WR_OK) return c_exit(1);
    if (we_ires(&inst, &mod, argv[4]) != WR_OK) {
        we_mdet(&mod);
        return c_exit(1);
    }
    if (inst.wi_nfrm <= 0) return xo_exit(&mod, &inst, 1);

    f = inst.wi_frm[inst.wi_nfrm - 1];
    fn = &mod.wm_fnc[f->fr_fidx];
    r.rd_vm = &mod.wm_vbyt;
    wn_copy(r.rd_pos4, f->fr_pc4, 4);
    wn_add(r.rd_end4, fn->fd_cof4, fn->fd_cln4, 4);

    if (wp_rdu8(&r, &op) != 0) return xo_exit(&mod, &inst, 1);
    if (op == 0374) err = wx_xfc(&inst, &r, f);
    else if (op == 0375) err = ws_simd(&inst.wi_mem, &r, f);
    else err = WR_EINV;

    if (err != WR_OK) return xo_exit(&mod, &inst, 1);
    wn_copy(f->fr_pc4, r.rd_pos4, 4);
    if (we_isav(&inst, argv[4]) != WR_OK) return xo_exit(&mod, &inst, 1);
    return xo_exit(&mod, &inst, 0);
}
