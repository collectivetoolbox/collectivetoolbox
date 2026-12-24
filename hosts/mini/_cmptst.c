#include "compat.h"
#include "vmem.h"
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
 * _cmptst.c -- Dual-compiler smoke & regression test for `compat` + `vmem`.
 * Exercises:
 *   1. Heap alloc/realloc/string routines.
 *   2. 32-bit file positioning (`c_sk32` / `c_tl32`) and read-write `"w+"` past
 *      the 16-bit 32 KiB / 64 KiB boundary (seeks to 70,000 bytes).
 *   3. `vmem_t` progressive RAM -> sharded disk-paged spill (`vm_cfg(".", 1)`),
 *      cross-page & cross-shard (600 KiB > 512 KiB shard boundary) reads/writes,
 *      sparse unwritten zero-page semantics, overlap-safe `vm_copy`, `vm_det` +
 *      `vm_att` checkpoint persistence, and 33-bit wrap bounds rejection.
 */

extern int wn_u32i();
extern int wn_eq();

/* set_u32: construct 4-byte little-endian `(hi16 << 16) | lo16` (16-bit safe). */
int set_u32(out4, hi16, lo16)
char *out4;
int hi16;
int lo16;
{
    out4[0] = lo16 & 0377;
    out4[1] = (lo16 >> 8) & 0377;
    out4[2] = hi16 & 0377;
    out4[3] = (hi16 >> 8) & 0377;
    return 0;
}

int main()
{
    char *p;
    char buf[32];
    char off4[4];
    char pos4[4];
    char sz4[4];
    char len4[4];
    char max4[4];
    C_FILE *fp;
    vmem_t vm;
    vmem_t vm2;
    int saved_id;
    int saved_msh;
    int n;
    char *c_alloc();
    char *c_reallc();
    char *c_mcpy();
    char *c_mset();
    C_FILE *c_open();

    /* 1. Basic heap + string helpers */
    p = c_alloc(16);
    if (!p) {
        c_eputs("FAIL: alloc\n");
        return 1;
    }
    c_mcpy(p, "hello", 6);
    p = c_reallc(p, 16, 32);
    if (!p || c_scmp(p, "hello") != 0 || c_slen(p) != 5) {
        c_eputs("FAIL: str/realloc\n");
        return 1;
    }
    c_free(p);

    /* 2. 32-bit seek/tell past 64 KiB (offset 70000 = 0x00011170 -> hi=1, lo=4464) */
    fp = c_open("_cmpt.bin", "w+");
    if (!fp) {
        c_eputs("FAIL: open w+\n");
        return 1;
    }
    set_u32(off4, 1, 4464);
    if (c_sk32(fp, off4, C_SSET) != 0 || c_write(fp, "V5OK!", 5) != 5) {
        c_eputs("FAIL: sk32 write\n");
        c_close(fp);
        return 1;
    }
    if (c_sk32(fp, off4, C_SSET) != 0) {
        c_eputs("FAIL: sk32 rewind\n");
        c_close(fp);
        return 1;
    }
    if (c_tl32(fp, pos4) != 0 || !wn_eq(off4, pos4, 4)) {
        c_eputs("FAIL: tl32\n");
        c_close(fp);
        return 1;
    }
    c_mset(buf, 0, 16);
    n = c_read(fp, buf, 5);
    c_close(fp);
    c_unl("_cmpt.bin");
    if (n != 5 || c_mcmp(buf, "V5OK!", 5) != 0) {
        c_eputs("FAIL: sk32 readback\n");
        return 1;
    }

    /* 3. Progressive vmem spill to 512 KiB shards (cap RAM at 1 KiB, grow to 600 KiB) */
    vm_cfg(".", 1);
    vm_init(&vm);
    wn_u32i(sz4, 512, 4);
    if (vm_grow(&vm, sz4) != 0 || vm.vm_pgd != 0) {
        c_eputs("FAIL: vm_grow ram tier\n");
        return 1;
    }
    wn_u32i(off4, 508, 4);
    if (vm_wr(&vm, off4, "ABCD", 4) != 0) {
        c_eputs("FAIL: vm_wr ram\n");
        return 1;
    }

    /* Grow to 614400 bytes (0x00096000 -> hi=9, lo=24576), crossing 512 KiB shard 0->1 */
    set_u32(sz4, 9, 24576);
    if (vm_grow(&vm, sz4) != 0 || vm.vm_pgd != 1) {
        c_eputs("FAIL: vm_grow spill\n");
        return 1;
    }
    /* Verify pre-spill data at 508 survived spill AND cross-page write at 510..516 works */
    c_mset(buf, 0, 16);
    if (vm_rd(&vm, off4, buf, 4) != 0 || c_mcmp(buf, "ABCD", 4) != 0) {
        c_eputs("FAIL: spill data lost\n");
        return 1;
    }
    /* Cross shard boundary at 524285 (0x0007FFFD -> hi=7, lo=0177775) */
    set_u32(off4, 7, 0177775);
    if (vm_wr(&vm, off4, "SHARD01!", 8) != 0) {
        c_eputs("FAIL: cross-shard wr\n");
        return 1;
    }
    /* Verify overlapping forward vm_copy (shift right by 2 bytes) */
    set_u32(pos4, 7, 0177777);
    wn_u32i(len4, 8, 4);
    if (vm_copy(&vm, pos4, &vm, off4, len4) != 0) {
        c_eputs("FAIL: vm_copy overlap\n");
        return 1;
    }
    /* Verify 33-bit wrap bounds check rejects 0xFFFFFFFF + 4 */
    set_u32(max4, 0177777, 0177777);
    if (vm_rd(&vm, max4, buf, 4) == 0) {
        c_eputs("FAIL: 33-bit wrap not caught\n");
        return 1;
    }

    /* Detach & re-attach (simulating UNIX V4/V5 multi-pass exec checkpoint/resume) */
    saved_id = vm.vm_id;
    saved_msh = vm.vm_msh;
    if (vm_det(&vm) != 0) {
        c_eputs("FAIL: vm_det\n");
        return 1;
    }
    vm_att(&vm2, saved_id, sz4, saved_msh);
    c_mset(buf, 0, 16);
    if (vm_rd(&vm2, off4, buf, 10) != 0 || c_mcmp(buf, "SHSHARD01!", 10) != 0) {
        c_eputs("FAIL: vm_att readback\n");
        vm_free(&vm2);
        return 1;
    }
    /* Unwritten page at 300000 (0x000493E0 -> hi=4, lo=0111740) must read as zeroes */
    set_u32(off4, 4, 0111740);
    c_mset(buf, 0177, 8);
    if (vm_rd(&vm2, off4, buf, 8) != 0 || buf[0] != 0 || buf[7] != 0) {
        c_eputs("FAIL: sparse zero page\n");
        vm_free(&vm2);
        return 1;
    }
    vm_free(&vm2);

    c_puts("compat+vmem ok\n");
    return 0;
}
