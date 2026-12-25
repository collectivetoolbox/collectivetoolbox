#include "compat.h"
#include "vmem.h"
#include "wr_val.h"
#include "wasmrt.h"
/* SPDX-License-Identifier: AGPL-3.0-or-later AND Apache-2.0 */
/* SPDX-License-Identifier for parts from wasm-rt: Apache-2.0 */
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
//  Copyright 2026 Abdi Moalim
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
*/

/*
 * wr_disp.c -- Float-free non-control-flow instruction dispatcher (`we_disp`:
 * `table.get`/`set`, `vmem_t` integer loads/stores, `memory.size`/`grow`,
 * `i32`/`i64` const & ALU, `ref.*`, `0xFC` bulk ops, and `0xFD` SIMD).
 */

int we_disp(inst, rp, f, op)
struct wr_wins *inst;
struct wr_rdr *rp;
struct wr_frm *f;
int op;
{
    char *c_mcpy();
    int al;
    int idx;
    int w;
    char off4[4];
    char ea4[4];
    char buf[8];
    struct wr_val a;
    struct wr_val b;
    struct wr_val v;

    if (op == 045) { /* table.get */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(a.vl_b, &idx) || idx >= inst->wi_ntbl) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, inst->wi_tbl[idx], 4);
        return we_push(f, &v);
    }
    if (op == 046) { /* table.set */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(a.vl_b, &idx) || idx >= inst->wi_ntbl) return WR_ETRAP;
        inst->wi_tbl[idx] = wn_isneg(b.vl_b, 4) ? -1 : wn_g16(b.vl_b);
        return WR_OK;
    }
    if (op >= 050 && op <= 065) { /* integer loads (reject 052/053 float) */
        if (op == 052 || op == 053) return WR_EINV;
        if (wp_rmem(rp, &al, off4) != 0) return WR_ETRAP;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 050 || op == 064 || op == 065) w = 4;
        else if (op == 051) w = 8;
        else if (op == 054 || op == 055 || op == 060 || op == 061) w = 1;
        else w = 2;
        if (we_ea(&inst->wi_mem, a.vl_b, off4, w, ea4) != 0 ||
            vm_rd(&inst->wi_mem, ea4, buf, w) != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        if (op == 050 || op == 055 || op == 057) {
            v.vl_typ = WR_TI32;
            c_mcpy(v.vl_b, buf, w);
        } else if (op == 054 || op == 056) {
            v.vl_typ = WR_TI32;
            wn_exts(v.vl_b, buf, w, 4);
        } else if (op == 051 || op == 061 || op == 063 || op == 065) {
            v.vl_typ = WR_TI64;
            c_mcpy(v.vl_b, buf, w);
        } else {
            v.vl_typ = WR_TI64;
            wn_exts(v.vl_b, buf, w, 8);
        }
        return we_push(f, &v);
    }
    if (op >= 066 && op <= 076) { /* integer stores (reject 070/071 float) */
        if (op == 070 || op == 071) return WR_EINV;
        if (wp_rmem(rp, &al, off4) != 0) return WR_ETRAP;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 066 || op == 076) w = 4;
        else if (op == 067) w = 8;
        else if (op == 072 || op == 074) w = 1;
        else w = 2;
        if (we_ea(&inst->wi_mem, a.vl_b, off4, w, ea4) != 0 ||
            vm_wr(&inst->wi_mem, ea4, b.vl_b, w) != 0) return WR_ETRAP;
        return WR_OK;
    }
    if (op == 077) { /* memory.size */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_copy(v.vl_b, inst->wi_mpgs, 4);
        return we_push(f, &v);
    }
    if (op == 0100) { /* memory.grow */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        we_mgr4(inst, a.vl_b, v.vl_b);
        return we_push(f, &v);
    }
    if (op == 0101) { /* i32.const */
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        if (wp_r32l(rp, v.vl_b) != 0) return WR_ETRAP;
        return we_push(f, &v);
    }
    if (op == 0102) { /* i64.const */
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI64;
        if (wp_r64l(rp, v.vl_b) != 0) return WR_ETRAP;
        return we_push(f, &v);
    }
    if ((op >= 0105 && op <= 0117) || (op >= 0147 && op <= 0170) ||
        op == 0300 || op == 0301) {
        return wo_i32(f, op);
    }
    if ((op >= 0120 && op <= 0132) || (op >= 0171 && op <= 0212) ||
        (op >= 0302 && op <= 0304)) {
        return wo_i64(f, op);
    }
    if (op == 0247 || op == 0254 || op == 0255) {
        return wo_conv(f, op);
    }
    if (op == 0320) { /* ref.null */
        if (wp_ru32(rp, off4) != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, -1, 4);
        return we_push(f, &v);
    }
    if (op == 0321) { /* ref.is_null */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, wn_isneg(a.vl_b, 4) ? 1 : 0, 4);
        return we_push(f, &v);
    }
    if (op == 0322) { /* ref.func */
        if (wp_rulb(rp, &idx) != 0 || idx < 0 ||
            idx >= inst->wi_wmod->wm_nfnc) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, idx, 4);
        return we_push(f, &v);
    }
    if (op == 0323) { /* ref.eq */
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, wn_eq(a.vl_b, b.vl_b, 4), 4);
        return we_push(f, &v);
    }
    if (op == 0324) { /* ref.as_non_null */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (wn_isneg(a.vl_b, 4)) return WR_ETRAP;
        return we_push(f, &a);
    }
    if (op == 0374) return wx_xfc(inst, rp, f);
    if (op == 0375) return ws_simd(&inst->wi_mem, rp, f);
    return WR_EINV;
}
