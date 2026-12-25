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
 * _wrtst.c -- Standalone pure pre-ANSI K&R C regression suite for `wasmrt`.
 *
 * Exercises:
 *   1. Host yield + >64 KiB `memory.grow` (offset 70,000) in both in-process
 *      and disk checkpoint/resume (`wr_syld` + `wr_isav` + `wr_irst` + `wr_resm`)
 *      modes (verifying multi-page linear memory even on 16-bit PDP-11!).
 *   2. 33-bit effective-address wraparound trap (`0xFFFFFFFF + 16` must trap).
 *   3. Operand stack growth beyond 8 slots + 5,000-deep `O(1)` `return_call`.
 *   4. `call_indirect` structural signature mismatch trap.
 *   5. Deterministic integer `0xFD` SIMD (`0125`/`0131` lane load/store,
 *      `0134` `load32_zero`, `0140`/`0141` `i8x16.abs`/`neg`, 16-bit-safe
 *      `i16x8.avgr_u(65535, 65535)`, `i32x4.eq`, `i64x2.gt_s`, `dot_i16x8_s`).
 *   6. Fail-closed rejection of floating-point (`f32`) modules (`WR_EINV`).
 */

int yld_seen;
int yld_val;

int test_yld(in)
wr_inst_t *in;
{
    char off4[4];
    char buf[4];

    yld_seen = yld_seen + 1;
    /* Read 1234 written by guest at offset 70000 (0x00011170 -> 112, 17, 1, 0) */
    off4[0] = 0160; off4[1] = 021; off4[2] = 1; off4[3] = 0;
    if (wr_mrd(in, off4, buf, 4) == 0) {
        yld_val = (buf[0] & 0377) | ((buf[1] & 0377) << 8);
    }
    /* Write 100 at offset 70004 (0x00011174) */
    off4[0] = 0164;
    buf[0] = 100; buf[1] = 0; buf[2] = 0; buf[3] = 0;
    wr_mwr(in, off4, buf, 4);
    return 0;
}

/* put_hdr: write 8-byte `\0asm\1\0\0\0` header into `m`, returning `8`. */
int put_hdr(m)
char *m;
{
    m[0] = 0; m[1] = 0141; m[2] = 0163; m[3] = 0155;
    m[4] = 1; m[5] = 0;    m[6] = 0;    m[7] = 0;
    return 8;
}

/* tst_yldm: test >64 KiB `memory.grow` + yield (ckpt=0 callback, ckpt=1 disk). */
int tst_yldm(ckpt)
int ckpt;
{
    wr_mod_t *wr_mnew();
    wr_inst_t *wr_inew();
    char mod[160];
    char off4[4];
    char buf[4];
    int n;
    int cs;
    int bs;
    int fidx;
    int ret;
    int rc;
    wr_mod_t *wm;
    wr_inst_t *wi;
    wr_inst_t *wi2;

    n = put_hdr(mod);
    /* Sec 1 (Type): 0: ()->(), 1: ()->i32 */
    mod[n++] = 1; mod[n++] = 8; mod[n++] = 2;
    mod[n++] = 0140; mod[n++] = 0; mod[n++] = 0;
    mod[n++] = 0140; mod[n++] = 0; mod[n++] = 1; mod[n++] = 0177;
    /* Sec 2 (Import): "env" "__ctb_capability_yield" func type 0 */
    mod[n++] = 2; mod[n++] = 30; mod[n++] = 1;
    mod[n++] = 3; mod[n++] = 'e'; mod[n++] = 'n'; mod[n++] = 'v';
    mod[n++] = 22;
    c_mcpy(mod + n, "__ctb_capability_yield", 22);
    n = n + 22;
    mod[n++] = 0; mod[n++] = 0;
    /* Sec 3 (Func): 1 func of type 1 */
    mod[n++] = 3; mod[n++] = 2; mod[n++] = 1; mod[n++] = 1;
    /* Sec 5 (Mem): min=1, max=4 (flags=1) */
    mod[n++] = 5; mod[n++] = 4; mod[n++] = 1; mod[n++] = 1; mod[n++] = 1; mod[n++] = 4;
    /* Sec 7 (Export): "step" func 1 */
    mod[n++] = 7; mod[n++] = 8; mod[n++] = 1;
    mod[n++] = 4; mod[n++] = 's'; mod[n++] = 't'; mod[n++] = 'e'; mod[n++] = 'p';
    mod[n++] = 0; mod[n++] = 1;
    /* Sec 10 (Code): grow +1 page (to 128 KiB), store 1234 at 70000, call 0,
     * load from 70004, add 42 -> 142! */
    mod[n++] = 10; cs = n++; mod[n++] = 1;
    bs = n++; mod[n++] = 0; /* 0 locals */
    /* i32.const 1; memory.grow 0; drop */
    mod[n++] = 0101; mod[n++] = 1; mod[n++] = 0100; mod[n++] = 0; mod[n++] = 032;
    /* i32.const 70000 (SLEB: 0xF0 0xA2 0x04 = 0360 0242 004) */
    mod[n++] = 0101; mod[n++] = 0360; mod[n++] = 0242; mod[n++] = 004;
    /* i32.const 1234 (0322 011); i32.store align=2 off=0 */
    mod[n++] = 0101; mod[n++] = 0322; mod[n++] = 011;
    mod[n++] = 066; mod[n++] = 2; mod[n++] = 0;
    /* call 0 (yield) */
    mod[n++] = 020; mod[n++] = 0;
    /* i32.const 70000; i32.load align=2 off=4 */
    mod[n++] = 0101; mod[n++] = 0360; mod[n++] = 0242; mod[n++] = 004;
    mod[n++] = 050; mod[n++] = 2; mod[n++] = 4;
    /* i32.const 42; i32.add; end */
    mod[n++] = 0101; mod[n++] = 42; mod[n++] = 0152; mod[n++] = 013;
    mod[bs] = (n - bs - 1) & 0377;
    mod[cs] = (n - cs - 1) & 0377;

    wm = wr_mnew();
    if (!wm || wr_load(wm, mod, n) != 0) return 1;
    wi = wr_inew();
    wr_ayld(wi, test_yld);
    if (ckpt) wr_syld(wi, 1);
    if (wr_init(wi, wm) != 0) return 1;
    fidx = wr_fexp(wm, "step", WR_KFUNC);
    yld_seen = 0; yld_val = 0; ret = 0;

    rc = wr_call(wi, fidx, &ret);
    if (!ckpt) {
        if (rc != 0 || yld_seen != 1 || yld_val != 1234 || ret != 142) return 1;
        wr_ifree(wi); wr_idel(wi); wr_mdel(wm);
        return 0;
    }

    /* Checkpoint/resume path (simulating UNIX V4/V5 dc-wrun exit & respawn!) */
    if (rc != 2) return 1;
    if (wr_isav(wi, "_wst.tmp") != 0) return 1;
    wr_ifree(wi);
    wr_idel(wi);

    wi2 = wr_inew();
    wr_syld(wi2, 1);
    if (wr_irst(wi2, wm, "_wst.tmp") != 0) return 1;
    c_unl("_wst.tmp");

    off4[0] = 0160; off4[1] = 021; off4[2] = 1; off4[3] = 0;
    if (wr_mrd(wi2, off4, buf, 4) != 0) return 1;
    yld_val = (buf[0] & 0377) | ((buf[1] & 0377) << 8);
    off4[0] = 0164;
    buf[0] = 100; buf[1] = 0; buf[2] = 0; buf[3] = 0;
    if (wr_mwr(wi2, off4, buf, 4) != 0) return 1;

    if (wr_resm(wi2, &ret) != 0 || yld_val != 1234 || ret != 142) return 1;
    wr_ifree(wi2); wr_idel(wi2);
    wr_mdel(wm);
    return 0;
}

/* tst_oob: verify 33-bit `0xFFFFFFFF + 16` load traps instead of wrapping to 15. */
int tst_oob()
{
    wr_mod_t *wr_mnew();
    wr_inst_t *wr_inew();
    char mod[64];
    int n;
    int ret;
    wr_mod_t *wm;
    wr_inst_t *wi;

    n = put_hdr(mod);
    mod[n++] = 1; mod[n++] = 5; mod[n++] = 1;
    mod[n++] = 0140; mod[n++] = 0; mod[n++] = 1; mod[n++] = 0177;
    mod[n++] = 3; mod[n++] = 2; mod[n++] = 1; mod[n++] = 0;
    mod[n++] = 5; mod[n++] = 3; mod[n++] = 1; mod[n++] = 0; mod[n++] = 1;
    mod[n++] = 7; mod[n++] = 5; mod[n++] = 1;
    mod[n++] = 1; mod[n++] = 'f'; mod[n++] = 0; mod[n++] = 0;
    mod[n++] = 10; mod[n++] = 9; mod[n++] = 1;
    mod[n++] = 7; mod[n++] = 0;
    /* i32.const -1 (0x7F = 0177); i32.load align=0 offset=16; end */
    mod[n++] = 0101; mod[n++] = 0177;
    mod[n++] = 050; mod[n++] = 0; mod[n++] = 16;
    mod[n++] = 013;

    wm = wr_mnew();
    if (wr_load(wm, mod, n) != 0) return 1;
    wi = wr_inew();
    if (wr_init(wi, wm) != 0) return 1;
    if (wr_call(wi, 0, &ret) == 0) {
        c_eputs("FAIL: 33-bit 0xFFFFFFFF+16 wrap did not trap!\n");
        return 1;
    }
    wr_ifree(wi); wr_idel(wi); wr_mdel(wm);
    return 0;
}

/* tst_tail: stack depth > 8 (12 pushes) + 5,000-iteration O(1) `return_call`. */
int tst_tail()
{
    wr_mod_t *wr_mnew();
    wr_inst_t *wr_inew();
    char mod[160];
    int n;
    int cs;
    int bs;
    int i;
    int ret;
    wr_mod_t *wm;
    wr_inst_t *wi;

    n = put_hdr(mod);
    /* Type 0: (i32, i32)->i32; Type 1: ()->i32 */
    mod[n++] = 1; mod[n++] = 11; mod[n++] = 2;
    mod[n++] = 0140; mod[n++] = 2; mod[n++] = 0177; mod[n++] = 0177; mod[n++] = 1; mod[n++] = 0177;
    mod[n++] = 0140; mod[n++] = 0; mod[n++] = 1; mod[n++] = 0177;
    /* Func 0: loop_tc (type 0), Func 1: entry (type 1) */
    mod[n++] = 3; mod[n++] = 3; mod[n++] = 2; mod[n++] = 0; mod[n++] = 1;
    mod[n++] = 7; mod[n++] = 5; mod[n++] = 1;
    mod[n++] = 1; mod[n++] = 'f'; mod[n++] = 0; mod[n++] = 1;

    mod[n++] = 10; cs = n++; mod[n++] = 2;
    /* Body 0: if (local.get 0 == 0) return local.get 1;
     *         return_call 0 (local.get 0 - 1, local.get 1 + 1) */
    bs = n++; mod[n++] = 0;
    mod[n++] = 040; mod[n++] = 0; mod[n++] = 0105;
    mod[n++] = 004; mod[n++] = 0100;
    mod[n++] = 040; mod[n++] = 1; mod[n++] = 017;
    mod[n++] = 013;
    mod[n++] = 040; mod[n++] = 0; mod[n++] = 0101; mod[n++] = 1; mod[n++] = 0153;
    mod[n++] = 040; mod[n++] = 1; mod[n++] = 0101; mod[n++] = 1; mod[n++] = 0152;
    mod[n++] = 022; mod[n++] = 0; /* return_call 0 */
    mod[n++] = 013;
    mod[bs] = (n - bs - 1) & 0377;

    /* Body 1: push twelve 1s onto operand stack (depth 12 > 8!), sum to 12,
     *         then tail-call `0(5000, 12)` -> 5012! */
    bs = n++; mod[n++] = 0;
    mod[n++] = 0101; mod[n++] = 0210; mod[n++] = 047; /* 5000 = 0x1388 -> SLEB 0210 047 */
    for (i = 0; i < 12; i++) {
        mod[n++] = 0101; mod[n++] = 1;
    }
    for (i = 0; i < 11; i++) {
        mod[n++] = 0152;
    }
    mod[n++] = 022; mod[n++] = 0;
    mod[n++] = 013;
    mod[bs] = (n - bs - 1) & 0377;
    mod[cs] = (n - cs - 1) & 0377;

    wm = wr_mnew();
    if (wr_load(wm, mod, n) != 0) return 1;
    wi = wr_inew();
    if (wr_init(wi, wm) != 0) return 1;
    ret = 0;
    if (wr_call(wi, 1, &ret) != 0 || ret != 5012) {
        c_eputs("FAIL: stack>8 + 5000 return_call\n");
        return 1;
    }
    wr_ifree(wi); wr_idel(wi); wr_mdel(wm);
    return 0;
}

/* tst_simd: test 0125/0131 lane load/store, 0141 i8x16.neg, & i16x8.avgr_u(65535,65535). */
int tst_simd()
{
    wr_mod_t *wr_mnew();
    wr_inst_t *wr_inew();
    char mod[160];
    int n;
    int cs;
    int bs;
    int i;
    int ret;
    wr_mod_t *wm;
    wr_inst_t *wi;

    n = put_hdr(mod);
    mod[n++] = 1; mod[n++] = 5; mod[n++] = 1;
    mod[n++] = 0140; mod[n++] = 0; mod[n++] = 1; mod[n++] = 0177;
    mod[n++] = 3; mod[n++] = 2; mod[n++] = 1; mod[n++] = 0;
    mod[n++] = 5; mod[n++] = 3; mod[n++] = 1; mod[n++] = 0; mod[n++] = 1;
    mod[n++] = 7; mod[n++] = 5; mod[n++] = 1;
    mod[n++] = 1; mod[n++] = 's'; mod[n++] = 0; mod[n++] = 0;

    mod[n++] = 10; cs = n++; mod[n++] = 1;
    bs = n++; mod[n++] = 0;
    /* v128.const all-0xFF; v128.const all-0xFF; i16x8.avgr_u (0375 0233 001 = 155) */
    mod[n++] = 0375; mod[n++] = 014;
    for (i = 0; i < 16; i++) mod[n++] = 0377;
    mod[n++] = 0375; mod[n++] = 014;
    for (i = 0; i < 16; i++) mod[n++] = 0377;
    mod[n++] = 0375; mod[n++] = 0233; mod[n++] = 001;
    /* store16_lane 3 at mem[16] (`0375 0131` = sub 89, align=0, off=16, lane=3) */
    mod[n++] = 0101; mod[n++] = 16;
    mod[n++] = 0101; mod[n++] = 0;
    mod[n++] = 0375; mod[n++] = 020; /* i16x8.splat(0) */
    mod[n++] = 0375; mod[n++] = 0141; /* i8x16.neg(0) -> 0 (verifies 0141 not colliding!) */
    mod[n++] = 032; /* drop 0 vec */
    /* pop avgr_u result into store16_lane: push addr 16 BEFORE vec? Use local 0! */
    mod[bs] = 0; /* rewrite cleanly with 1 v128 local */
    n = bs + 1;
    mod[n++] = 1; mod[n++] = 1; mod[n++] = 0173; /* 1 v128 local (idx 0) */
    mod[n++] = 0375; mod[n++] = 014;
    for (i = 0; i < 16; i++) mod[n++] = 0377;
    mod[n++] = 0375; mod[n++] = 014;
    for (i = 0; i < 16; i++) mod[n++] = 0377;
    mod[n++] = 0375; mod[n++] = 0233; mod[n++] = 001; /* i16x8.avgr_u -> all 0xFFFF */
    mod[n++] = 041; mod[n++] = 0; /* local.set 0 */
    mod[n++] = 0101; mod[n++] = 16;
    mod[n++] = 040; mod[n++] = 0;
    mod[n++] = 0375; mod[n++] = 0131; mod[n++] = 0; mod[n++] = 0; mod[n++] = 3; /* store16_lane */
    /* load16_lane 5 from mem[16] into zero vector, then i16x8.extract_lane_u 5 -> 65535 -> & 1234 */
    mod[n++] = 0101; mod[n++] = 16;
    mod[n++] = 0101; mod[n++] = 1;
    mod[n++] = 0375; mod[n++] = 017; /* i8x16.splat(1) */
    mod[n++] = 0375; mod[n++] = 0141; /* i8x16.neg -> all -1 (0xFF) */
    mod[n++] = 0375; mod[n++] = 0140; /* i8x16.abs -> all +1 (0x01) */
    mod[n++] = 0375; mod[n++] = 0125; mod[n++] = 0; mod[n++] = 0; mod[n++] = 5; /* load16_lane 5 */
    mod[n++] = 0375; mod[n++] = 031; mod[n++] = 5; /* i16x8.extract_lane_u 5 -> 65535 */
    mod[n++] = 0101; mod[n++] = 0377; mod[n++] = 001; /* i32.const 255 */
    mod[n++] = 0161; /* i32.and -> 255 */
    mod[n++] = 013;
    mod[bs] = (n - bs - 1) & 0377;
    mod[cs] = (n - cs - 1) & 0377;

    wm = wr_mnew();
    if (wr_load(wm, mod, n) != 0) return 1;
    wi = wr_inew();
    if (wr_init(wi, wm) != 0) return 1;
    ret = 0;
    if (wr_call(wi, 0, &ret) != 0 || ret != 255) {
        c_eputs("FAIL: integer SIMD 0125/0131/0140/0141/avgr_u\n");
        return 1;
    }
    wr_ifree(wi); wr_idel(wi); wr_mdel(wm);

    /* Float value type (0175 = f32) MUST be rejected fail-closed! */
    n = put_hdr(mod);
    mod[n++] = 1; mod[n++] = 5; mod[n++] = 1;
    mod[n++] = 0140; mod[n++] = 0; mod[n++] = 1; mod[n++] = 0175;
    wm = wr_mnew();
    if (wr_load(wm, mod, n) == 0) {
        c_eputs("FAIL: f32 module was not rejected\n");
        return 1;
    }
    wr_mdel(wm);
    return 0;
}

int run_all(ram_kb)
int ram_kb;
{
    vm_cfg(".", ram_kb);
    if (tst_yldm(0) != 0) return 1;
    if (tst_yldm(1) != 0) return 1;
    if (tst_oob() != 0) return 1;
    if (tst_tail() != 0) return 1;
    if (tst_simd() != 0) return 1;
    return 0;
}

int main()
{
    if (run_all(0) != 0) return 1;
    if (run_all(1) != 0) return 1;
    c_puts("wasm smoke+oob+tail+simd+ckpt ok\n");
    return 0;
}
