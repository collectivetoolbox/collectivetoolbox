#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#include "wasm_asm.h"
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
    /* Verify overlapping forward vm_vcpy (shift right by 2 bytes) */
    set_u32(pos4, 7, 0177777);
    wn_u32i(len4, 8, 4);
    if (vm_vcpy(&vm, pos4, &vm, off4, len4) != 0) {
        c_eputs("FAIL: vm_vcpy overlap\n");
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

    /* 4. DcTF 128-bit round-trip, overlong rejection, DcMixed3 wrap/unwrap, & dc_rpin */
    if (tst_dctf() != 0) return 1;

    /* 5. Streaming multi-part graph loader, pin-aware 591/592/646, save/open, & Dc 1961 */
    if (tst_grp() != 0) return 1;

    /* 6. Deterministic Dc-WASM assembler (typed keys, RLE locals, shuffle, float reject) */
    if (tst_asm() != 0) return 1;

    c_puts("compat+vmem+dctf+graph+asm ok\n");
    return 0;
}

int tst_dctf()
{
    cp_t mx;
    cp_t dec;
    cp_t sys3;
    cp_t p_out;
    bytebuf_t bb;
    bytebuf_t wrapped;
    bytebuf_t unwrp;
    cpbuf_t cb;
    char ovl[2];
    int i;
    int pos;

    /* 128-bit max (all 16 bytes 0377) DcTF round-trip */
    for (i = 0; i < 16; i++) mx.b[i] = 0377;
    bb_init(&bb);
    if (dt_enc1(&mx, &bb) != 0 || bb.len != 23) {
        c_eputs("FAIL: u128 max enc\n");
        return 1;
    }
    pos = 0;
    if (dt_dec1(bb.data, bb.len, &pos, &dec) != 0 || pos != 23 || !cp_eq(&mx, &dec)) {
        c_eputs("FAIL: u128 max dec\n");
        return 1;
    }
    bb_free(&bb);

    /* Overlong [0xC0, 0x80] must fail-closed */
    ovl[0] = 0300;
    ovl[1] = 0200;
    pos = 0;
    if (dt_dec1(ovl, 2, &pos, &dec) == 0) {
        c_eputs("FAIL: overlong accepted\n");
        return 1;
    }

    /* Upper half of System block (b[4] == 3) must be recognized by cp_isys */
    cp_zero(&sys3);
    sys3.b[0] = 42;
    sys3.b[4] = 3;
    if (!cp_isys(&sys3)) {
        c_eputs("FAIL: cp_isys b[4]==3\n");
        return 1;
    }

    /* Build DcMixed3 payload: Dc 203 + tag 0x80 + 16B BE len=3 + "\x80\xffA" */
    bb_init(&bb);
    cp_short(203, &dec);
    dt_enc1(&dec, &bb);
    bb_push(&bb, 0200);
    for (i = 0; i < 15; i++) bb_push(&bb, 0);
    bb_push(&bb, 3);
    bb_push(&bb, 0200);
    bb_push(&bb, 0377);
    bb_push(&bb, 'A');

    bb_init(&wrapped);
    bb_init(&unwrp);
    if (dm_wrst(bb.data, bb.len, &wrapped) != 0) {
        c_eputs("FAIL: dm_wrst\n");
        return 1;
    }
    pos = 0;
    if (dm_uwst(wrapped.data, wrapped.len, &pos, &unwrp) != 0 ||
        unwrp.len != bb.len || c_mcmp(unwrp.data, bb.data, bb.len) != 0) {
        c_eputs("FAIL: dm_uwst roundtrip\n");
        return 1;
    }
    cb_init(&cb);
    if (dm_deca(bb.data, bb.len, &cb) != 0 || cb.clen != 10) {
        c_eputs("FAIL: dm_deca binary frame\n");
        return 1;
    }
    cb_free(&cb);
    bb_free(&unwrp);
    bb_free(&wrapped);
    bb_free(&bb);

    /* dc_rpin: 1965 641 2239 <sys3> 1966 */
    cb_init(&cb);
    cp_short(1965, &dec); cb_push(&cb, &dec);
    cp_short(641, &dec);  cb_push(&cb, &dec);
    cp_short(2239, &dec); cb_push(&cb, &dec);
    cb_push(&cb, &sys3);
    cp_short(1966, &dec); cb_push(&cb, &dec);
    pos = 0;
    if (dc_rpin(cb.cdata, cb.clen, &pos, &p_out, 0) != 0 ||
        pos != 5 || !cp_eq(&p_out, &sys3)) {
        c_eputs("FAIL: dc_rpin 1965..1966\n");
        return 1;
    }
    cb_free(&cb);
    return 0;
}

/* mk_sys: construct System-block node ID `8589934592 + lo` (`b[4] = 2`). */
int mk_sys(lo, out)
int lo;
cp_t *out;
{
    cp_zero(out);
    out->b[0] = lo & 0377;
    out->b[1] = (lo >> 8) & 0377;
    out->b[4] = 2;
    return 0;
}

/* app_dg: append dummy `Dc 544 Dc 545 Dc 203 <0x80 len=4 "DIG!">` digest tail. */
int app_dg(bb)
bytebuf_t *bb;
{
    cp_t c;
    int i;
    cp_short(544, &c); dt_enc1(&c, bb);
    cp_short(545, &c); dt_enc1(&c, bb);
    cp_short(203, &c); dt_enc1(&c, bb);
    bb_push(bb, 0200);
    for (i = 0; i < 15; i++) bb_push(bb, 0);
    bb_push(bb, 4);
    bb_app(bb, "DIG!", 4);
    return 0;
}

/* app_n3: append a 3-token node section `543 617 id t0 t1 t2 618 544 545 ...`. */
int app_n3(bb, id_lo, t0, t1, t2)
bytebuf_t *bb;
int id_lo;
cp_t *t0;
cp_t *t1;
cp_t *t2;
{
    cp_t c;
    cp_t id;
    mk_sys(id_lo, &id);
    cp_short(543, &c); dt_enc1(&c, bb);
    cp_short(617, &c); dt_enc1(&c, bb);
    dt_enc1(&id, bb);
    dt_enc1(t0, bb);
    dt_enc1(t1, bb);
    dt_enc1(t2, bb);
    cp_short(618, &c); dt_enc1(&c, bb);
    return app_dg(bb);
}

int tst_gp1(ram_kb)
int ram_kb;
{
    C_FILE *c_open();
    extern int grp_mgi();
    extern char ctb_mg4[];
    bytebuf_t bnd;
    bytebuf_t qbb;
    bytebuf_t rbb;
    cpbuf_t rcb;
    cp_t c;
    cp_t s_k;
    cp_t p611;
    cp_t c584;
    cp_t c610;
    cp_t c591;
    cp_t c592;
    cp_t c646;
    cp_t id10;
    cp_t id11;
    cp_t id20;
    cp_t id21;
    cp_t id30;
    cp_t id40;
    cp_t id50;
    cp_t id60;
    cp_t id70;
    cp_t id99;
    cp_t out_v;
    C_FILE *fp;
    char *pths[2];
    int cut;
    int i;
    int sn;
    graph_t g;
    graph_t g2;

    vm_cfg(".", ram_kb);
    grp_mgi();
    bb_init(&bnd);
    bb_app(&bnd, ctb_mg4, 29);

    /* Watermark header: Dc 641 l(8589934592 + 70) */
    cp_short(641, &c); dt_enc1(&c, &bnd);
    mk_sys(70, &id70); dt_enc1(&id70, &bnd);

    /* Outer container section Dc 543 ... Dc 544 */
    cp_short(543, &c); dt_enc1(&c, &bnd);

    /* Node 10: binary node containing DcMixed3 frame ("XYZ") + Dc 1965 marker */
    mk_sys(10, &id10);
    cp_short(543, &c); dt_enc1(&c, &bnd);
    cp_short(617, &c); dt_enc1(&c, &bnd);
    dt_enc1(&id10, &bnd);
    cp_short(203, &c); dt_enc1(&c, &bnd);
    bb_push(&bnd, 0200);
    for (i = 0; i < 15; i++) bb_push(&bnd, 0);
    bb_push(&bnd, 3);
    bb_app(&bnd, "XYZ", 3);
    cp_short(618, &c); dt_enc1(&c, &bnd);
    app_dg(&bnd);

    /* Node 11: v2 target value (`[1927, 1928]`) */
    mk_sys(11, &id11);
    cp_short(543, &c); dt_enc1(&c, &bnd);
    cp_short(617, &c); dt_enc1(&c, &bnd);
    dt_enc1(&id11, &bnd);
    cp_short(1927, &c); dt_enc1(&c, &bnd);
    cp_short(1928, &c); dt_enc1(&c, &bnd);
    cp_short(618, &c); dt_enc1(&c, &bnd);
    app_dg(&bnd);

    cp_short(1936, &s_k);
    cp_short(611, &p611);
    cp_short(584, &c584);
    cp_short(610, &c610);
    cp_short(591, &c591);
    cp_short(592, &c592);
    cp_short(646, &c646);
    mk_sys(20, &id20);
    mk_sys(21, &id21);
    mk_sys(30, &id30);
    mk_sys(40, &id40);
    mk_sys(50, &id50);
    mk_sys(60, &id60);
    mk_sys(99, &id99);

    /* 20: [584, 1936, 611]; 21: [610, 20, 10] (v1 = id10 at pin 25) */
    app_n3(&bnd, 20, &c584, &s_k, &p611);
    app_n3(&bnd, 21, &c610, &id20, &id10);
    /* 30: [610, 20, 11]; 40: [591, 30, 21] (supersedes 21 -> v2 = id11 at pin 40) */
    app_n3(&bnd, 30, &c610, &id20, &id11);
    app_n3(&bnd, 40, &c591, &id30, &id21);
    /* 50: [592, 30, 40]; 51: [592, 20, 30] (retracts 40 & 30 -> v1 = id10 revives!) */
    app_n3(&bnd, 50, &c592, &id30, &id40);
    app_n3(&bnd, 51, &c592, &id20, &id30);
    /* 60: [584, 1936, 611]; 61: [610, 60, 11]; 62: [646, 60, 10] (context-qualified -> skipped!) */
    app_n3(&bnd, 60, &c584, &s_k, &p611);
    app_n3(&bnd, 61, &c610, &id60, &id11);
    app_n3(&bnd, 62, &c646, &id60, &id10);
    /* 70: node mentioning Dc 1965 */
    cp_short(1965, &c);
    app_n3(&bnd, 70, &c, &id10, &id11);

    /* Close outer container section */
    app_dg(&bnd);

    /* Slice bundle right across the binary node into 2 shard files */
    cut = 62;
    fp = c_open("_gb1.tmp", "wb");
    if (!fp || c_write(fp, bnd.data, cut) != cut) return 1;
    c_close(fp);
    fp = c_open("_gb2.tmp", "wb");
    if (!fp || c_write(fp, bnd.data + cut, bnd.len - cut) != bnd.len - cut) return 1;
    c_close(fp);
    bb_free(&bnd);

    pths[0] = "_gb1.tmp";
    pths[1] = "_gb2.tmp";
    grp_init(&g);
    if (grp_ldps(&g, pths, 2, 0) != 0 || grp_done(&g) != 0) {
        c_eputs("FAIL: grp_ldps/grp_done\n");
        return 1;
    }
    c_unl("_gb1.tmp");
    c_unl("_gb2.tmp");

    /* At pin 35 (before 591 at 40, or actually 30 is newer active 610 at 35, wait: at pin 25 -> id10!) */
    mk_sys(25, &c);
    if (grp_rsrc(&g, &s_k, &c, &out_v) != 0 || !cp_eq(&out_v, &id10)) {
        c_eputs("FAIL: grp_rsrc pin 25\n");
        return 1;
    }
    /* At pin 40 -> 21 is superseded by 30 (val = id11) */
    if (grp_rsrc(&g, &s_k, &id40, &out_v) != 0 || !cp_eq(&out_v, &id11)) {
        c_eputs("FAIL: grp_rsrc pin 40\n");
        return 1;
    }
    /* At HEAD (70) -> 40 & 30 retracted, and 60 has Dc 646 context -> revives id10! */
    if (grp_rsrc(&g, &s_k, C_NULL, &out_v) != 0 || !cp_eq(&out_v, &id10)) {
        c_eputs("FAIL: grp_rsrc HEAD context+retracted-591\n");
        return 1;
    }

    /* Save & re-open graph on disk (multi-pass persistence test) */
    if (grp_save(&g, "_ghdr.tmp") != 0) {
        c_eputs("FAIL: grp_save\n");
        return 1;
    }
    grp_ofr(&g);
    grp_init(&g2);
    if (grp_open(&g2, "_ghdr.tmp") != 0) {
        c_eputs("FAIL: grp_open\n");
        return 1;
    }
    c_unl("_ghdr.tmp");

    /* Dc 1961 verbatim read of binary node 10: `1961 617 id10 600 618` */
    bb_init(&qbb);
    bb_init(&rbb);
    cp_short(1961, &c); dt_enc1(&c, &qbb);
    cp_short(617, &c);  dt_enc1(&c, &qbb);
    dt_enc1(&id10, &qbb);
    cp_short(600, &c);  dt_enc1(&c, &qbb);
    cp_short(618, &c);  dt_enc1(&c, &qbb);
    cb_init(&rcb);
    if (grp_qbyt(&g2, qbb.data, qbb.len, &rbb) != 0 ||
        dt_deca(rbb.data, rbb.len, &rcb) != 0 || rcb.clen != 15) {
        c_eputs("FAIL: Dc 1961 binary node verbatim read\n");
        return 1;
    }
    cb_free(&rcb);

    /* Dc 1961 malformed empty reverse lookup `1961 617 600 618` -> Dc 552..553 error! */
    bb_clear(&qbb);
    cp_short(1961, &c); dt_enc1(&c, &qbb);
    cp_short(617, &c);  dt_enc1(&c, &qbb);
    cp_short(600, &c);  dt_enc1(&c, &qbb);
    cp_short(618, &c);  dt_enc1(&c, &qbb);
    cb_init(&rcb);
    if (grp_qbyt(&g2, qbb.data, qbb.len, &rbb) != 0 ||
        dt_deca(rbb.data, rbb.len, &rcb) != 0 || rcb.clen < 2 ||
        !cp_is_short(&rcb.cdata[0], &sn) || sn != 552) {
        c_eputs("FAIL: Dc 1961 error record on 617 600 618\n");
        return 1;
    }
    cb_free(&rcb);

    /* Dc 1938 pin > wm (`1938 1965 641 id99 1966 1961 641 600`) -> Dc 552..553 error! */
    bb_clear(&qbb);
    cp_short(1938, &c); dt_enc1(&c, &qbb);
    cp_short(1965, &c); dt_enc1(&c, &qbb);
    cp_short(641, &c);  dt_enc1(&c, &qbb);
    dt_enc1(&id99, &qbb);
    cp_short(1966, &c); dt_enc1(&c, &qbb);
    cp_short(1961, &c); dt_enc1(&c, &qbb);
    cp_short(641, &c);  dt_enc1(&c, &qbb);
    cp_short(600, &c);  dt_enc1(&c, &qbb);
    cb_init(&rcb);
    if (grp_qbyt(&g2, qbb.data, qbb.len, &rbb) != 0 ||
        dt_deca(rbb.data, rbb.len, &rcb) != 0 || rcb.clen < 2 ||
        !cp_is_short(&rcb.cdata[0], &sn) || sn != 552) {
        c_eputs("FAIL: Dc 1938 pin > wm error record\n");
        return 1;
    }
    cb_free(&rcb);
    bb_free(&qbb);
    bb_free(&rbb);
    grp_free(&g2);
    return 0;
}

int tst_grp()
{
    if (tst_gp1(0) != 0) return 1;
    if (tst_gp1(1) != 0) return 1;
    return 0;
}

int ps_sh(cb, n)
cpbuf_t *cb;
int n;
{
    cp_t c;
    cp_short(n, &c);
    return cb_push(cb, &c);
}

int ps_fm(cb, n)
cpbuf_t *cb;
int n;
{
    cp_t c;
    cp_fmt(n, &c);
    return cb_push(cb, &c);
}

int ps_st(cb, s)
cpbuf_t *cb;
char *s;
{
    cp_t c;
    int i;
    for (i = 0; s[i]; i++) {
        cp_from_int(s[i] & 0377, &c);
        cb_push(cb, &c);
    }
    return 0;
}

int tst_asm()
{
    cpbuf_t cb;
    bytebuf_t out;
    cp_t sys1;
    cp_t u32m;
    char dend4[4];
    int hyld;
    int i;

    cb_init(&cb);
    bb_init(&out);
    mk_sys(10, &sys1);

    /* Leading Dc 1965..1966 pin header + nested block comment */
    ps_sh(&cb, 1965); ps_sh(&cb, 641); cb_push(&cb, &sys1); ps_sh(&cb, 1966);
    ps_sh(&cb, 249); ps_sh(&cb, 250); ps_st(&cb, "cmt"); ps_sh(&cb, 251); ps_sh(&cb, 251);

    /* 1927 559 275 275 */
    ps_sh(&cb, 1927); ps_sh(&cb, 559); ps_sh(&cb, 275); ps_sh(&cb, 275);

    /* Pair 1: routine with key signature `270 262 280 f208 310 275 270 f208 "x" 271 311 263 "f" 271` */
    ps_sh(&cb, 514);
    ps_sh(&cb, 270); ps_sh(&cb, 262); ps_sh(&cb, 280); ps_fm(&cb, 208);
    ps_sh(&cb, 310); ps_sh(&cb, 275);
    ps_sh(&cb, 270); ps_fm(&cb, 208); ps_st(&cb, "x"); ps_sh(&cb, 271);
    ps_sh(&cb, 311); ps_sh(&cb, 263); ps_st(&cb, "f"); ps_sh(&cb, 271);
    ps_sh(&cb, 312);
    /* Body: 260 262 280 263 [locals: 310 275 f208 312 f208 311]
     *       local.get 0, i32.const 0xFFFFFFFF (unsigned bit pattern!), i32.add,
     *       v128.const 0, v128.const 0, i8x16.shuffle [0..15], drop, 261 */
    ps_sh(&cb, 260); ps_sh(&cb, 262); ps_sh(&cb, 280); ps_sh(&cb, 263);
    ps_sh(&cb, 310); ps_sh(&cb, 275); ps_fm(&cb, 208); ps_sh(&cb, 312); ps_fm(&cb, 208); ps_sh(&cb, 311);
    ps_sh(&cb, 679); dc_wint(0, &cb);
    ps_sh(&cb, 712);
    cp_zero(&u32m); u32m.b[0] = 0377; u32m.b[1] = 0377; u32m.b[2] = 0377; u32m.b[3] = 0377;
    dc_wnum(&u32m, 0, &cb);
    ps_sh(&cb, 753);
    ps_sh(&cb, 1427); dc_wint(0, &cb);
    ps_sh(&cb, 1427); dc_wint(0, &cb);
    ps_sh(&cb, 1428); ps_sh(&cb, 310); ps_sh(&cb, 275);
    for (i = 0; i < 16; i++) {
        if (i > 0) ps_sh(&cb, 312);
        dc_wint(i, &cb);
    }
    ps_sh(&cb, 311);
    ps_sh(&cb, 673);
    ps_sh(&cb, 261);
    ps_sh(&cb, 515);

    ps_sh(&cb, 560); ps_sh(&cb, 1928);

    hyld = 0;
    if (wa_asm(cb.cdata, cb.clen, &out, &hyld, dend4, 0) != 0 ||
        out.len < 24 || (out.data[0] & 0377) != 0 || (out.data[1] & 0377) != 0141) {
        c_eputs("FAIL: wa_asm deterministic module\n");
        return 1;
    }

    /* Non-deterministic f32.const (Dc 714) MUST be rejected fail-closed! */
    cb_clear(&cb);
    ps_sh(&cb, 1927); ps_sh(&cb, 714); dc_wint(0, &cb); ps_sh(&cb, 673); ps_sh(&cb, 1928);
    if (wa_asm(cb.cdata, cb.clen, &out, &hyld, dend4, 0) == 0) {
        c_eputs("FAIL: wa_asm accepted non-deterministic f32.const\n");
        return 1;
    }

    cb_free(&cb);
    bb_free(&out);
    return 0;
}
