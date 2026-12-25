#include "compat.h"
#include "dctf.h"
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
 * p_asm.c -- `dc-asm`: standalone Dc-WASM -> `.wasm` assembler pass for
 * 16-bit Research UNIX V4/V5 multi-pass execution.
 *
 * Links `wasm_asm.c`, `wasm_as2.c`, `dctf.c`, `wr_num.c`, and `cmp_v5.c`
 * (without `graph*.c`, since `dc-idx` pre-expands all System-graph `l<id>`
 * node and string references before invoking `dc-asm`).
 */

extern int wn_u32i();

/* Stubs satisfying `wasm_asm` link symbols when `g == C_NULL`. */
int grp_xws()
{
    return -1;
}

int grp_gstr()
{
    return -1;
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    C_FILE *fp;
    bytebuf_t raw;
    cpbuf_t src;
    bytebuf_t wasm;
    char buf[256];
    char dend4[4];
    int nr;
    int hyld;
    int verb;

    if (argc < 4) {
        c_eputs("usage: dc-asm <in_dcs> <out_wasm> <out_meta4> [verb]\n");
        return 1;
    }
    verb = (argc >= 5 && argv[4][0] == '1') ? 1 : 0;

    fp = c_open(argv[1], "rb");
    if (!fp) {
        c_eputs("dc-asm: cannot open input\n");
        return 1;
    }
    bb_init(&raw);
    while ((nr = c_read(fp, buf, 256)) > 0) {
        if (bb_app(&raw, buf, nr) != 0) {
            c_close(fp);
            bb_free(&raw);
            return 1;
        }
    }
    c_close(fp);

    cb_init(&src);
    if (dm_deca(raw.data, raw.len, &src) != 0) {
        c_eputs("dc-asm: invalid DcMixed3/DcTF input\n");
        bb_free(&raw);
        cb_free(&src);
        return 1;
    }
    bb_free(&raw);

    bb_init(&wasm);
    hyld = 0;
    wn_u32i(dend4, 32, 4);
    if (wa_asm(src.cdata, src.clen, &wasm, &hyld, dend4, verb) != 0) {
        c_eputs("dc-asm: assembly failed\n");
        cb_free(&src);
        bb_free(&wasm);
        return 1;
    }
    cb_free(&src);

    fp = c_open(argv[2], "wb");
    if (!fp || (wasm.len > 0 && c_write(fp, wasm.data, wasm.len) != wasm.len)) {
        if (fp) c_close(fp);
        bb_free(&wasm);
        return 1;
    }
    c_close(fp);
    bb_free(&wasm);

    fp = c_open(argv[3], "wb");
    if (!fp || c_write(fp, dend4, 4) != 4) {
        if (fp) c_close(fp);
        return 1;
    }
    c_close(fp);
    return 0;
}
