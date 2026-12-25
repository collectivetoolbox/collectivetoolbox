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
 * p_asm.c -- `dc-asm`: `O(1)`-RAM streaming Dc-WASM -> `.wasm` assembler pass
 * for 16-bit Research UNIX V4/V5 multi-pass execution.
 *
 * Streams `in_dcs` in 256-byte chunks into a 16-byte/token scratch file
 * (`<out_meta4>`, reused before writing the 4-byte `dend4` trailer) backed by
 * `cp_sfil` / `cp_at`'s 2-sector (`1 KiB`) cache so `> 10,000`-token modules
 * assemble in `< 5 KiB` of heap RAM on a 16-bit PDP-11.
 */

extern int cp_sfil();
extern int wn_u32i();

int grp_xws()
{
    return -1;
}

int grp_gstr()
{
    return -1;
}

/* pa_stks: stream-decode `in_path` into 16-byte `cp_t` sectors in `tfp`. */
int pa_stks(in_path, tfp, out_cnt)
char *in_path;
C_FILE *tfp;
int *out_cnt;
{
    C_FILE *c_open();
    char *c_mcpy();
    char *c_mset();
    C_FILE *ifp;
    char ibuf[512];
    cp_t obuf[32];
    int ipos;
    int ilen;
    int ieof;
    int on;
    int cnt;
    int nr;
    int first;
    int avail;
    cp_t c;

    ifp = c_open(in_path, "rb");
    if (!ifp) return -1;
    ipos = 0;
    ilen = 0;
    ieof = 0;
    on = 0;
    cnt = 0;
    first = 1;

    for (;;) {
        avail = ilen - ipos;
        if (avail < 32 && !ieof) {
            if (ipos > 0) {
                if (avail > 0) c_mcpy(ibuf, ibuf + ipos, avail);
                ipos = 0;
                ilen = avail;
            }
            while (ilen < 512 && !ieof) {
                nr = c_read(ifp, ibuf + ilen, 512 - ilen);
                if (nr < 0) { c_close(ifp); return -1; }
                if (nr == 0) ieof = 1;
                else ilen = ilen + nr;
            }
        }
        if (first) {
            first = 0;
            if (ilen >= 21 && dm_skhd(ibuf, ilen) == 21) ipos = 21;
        }
        if (ipos >= ilen) break;
        if (dt_dec1(ibuf, ilen, &ipos, &c) != 0) {
            c_close(ifp);
            return -1;
        }
        if (cnt >= 32700) {
            c_close(ifp);
            return -1;
        }
        cp_copy(&obuf[on++], &c);
        cnt++;
        if (on == 32) {
            if (c_write(tfp, obuf, 512) != 512) {
                c_close(ifp);
                return -1;
            }
            on = 0;
        }
    }
    c_close(ifp);
    if (on > 0) {
        c_mset(&obuf[on], 0, (32 - on) * 16);
        if (c_write(tfp, obuf, 512) != 512) return -1;
    }
    *out_cnt = cnt;
    return 0;
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    C_FILE *tfp;
    C_FILE *fp;
    bytebuf_t wasm;
    char dend4[4];
    int ntok;
    int hyld;
    int verb;
    int rc;

    if (argc < 4) {
        c_eputs("usage: dc-asm <in_dcs> <out_wasm> <out_meta4> [verb]\n");
        return c_exit(1);
    }
    verb = (argc >= 5 && argv[4][0] == '1') ? 1 : 0;

    tfp = c_open(argv[3], "w+");
    if (!tfp) {
        c_eputs("dc-asm: cannot open token scratch\n");
        return c_exit(1);
    }
    if (pa_stks(argv[1], tfp, &ntok) != 0) {
        c_eputs("dc-asm: invalid DcTF input\n");
        c_close(tfp);
        c_unl(argv[3]);
        return c_exit(1);
    }

    cp_sfil(tfp);
    bb_init(&wasm);
    hyld = 0;
    wn_u32i(dend4, 32, 4);
    rc = wa_asm(C_NULL, ntok, &wasm, &hyld, dend4, verb);
    cp_sfil(C_NULL);
    c_close(tfp);

    if (rc != 0) {
        c_eputs("dc-asm: assembly failed\n");
        bb_free(&wasm);
        c_unl(argv[3]);
        return c_exit(1);
    }

    fp = c_open(argv[2], "wb");
    if (!fp || (wasm.len > 0 && c_write(fp, wasm.data, wasm.len) != wasm.len)) {
        if (fp) c_close(fp);
        bb_free(&wasm);
        c_unl(argv[3]);
        return c_exit(1);
    }
    c_close(fp);
    bb_free(&wasm);

    fp = c_open(argv[3], "wb");
    if (!fp || c_write(fp, dend4, 4) != 4) {
        if (fp) c_close(fp);
        return c_exit(1);
    }
    c_close(fp);
    return c_exit(0);
}
