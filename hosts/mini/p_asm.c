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

/* pa_put: append one 16-byte `cp_t` token to 32-token sector buffer `obuf`. */
int pa_put(tfp, obuf, on, cnt, c)
C_FILE *tfp;
cp_t *obuf;
int *on;
int *cnt;
cp_t *c;
{
    if ((sizeof *cnt) < 4 && *cnt >= 32700) return -1;
    cp_copy(&obuf[*on], c);
    *on = *on + 1;
    *cnt = *cnt + 1;
    if (*on == 32) {
        if (c_write(tfp, obuf, 512) != 512) return -1;
        *on = 0;
    }
    return 0;
}

/* pa_fill: ensure at least `min_b` unread bytes are buffered in `ibuf`. */
int pa_fill(ifp, ibuf, ipos, ilen, ieof, min_b)
C_FILE *ifp;
char *ibuf;
int *ipos;
int *ilen;
int *ieof;
int min_b;
{
    char *c_mcpy();
    int avail;
    int nr;
    avail = *ilen - *ipos;
    if (avail >= min_b || *ieof) return avail;
    if (*ipos > 0) {
        if (avail > 0) c_mcpy(ibuf, ibuf + *ipos, avail);
        *ipos = 0;
        *ilen = avail;
    }
    while (*ilen < 512 && !*ieof) {
        nr = c_read(ifp, ibuf + *ilen, 512 - *ilen);
        if (nr < 0) return -1;
        if (nr == 0) *ieof = 1;
        else *ilen = *ilen + nr;
    }
    return *ilen - *ipos;
}

/* pa_stks: stream-decode `in_path` (including `DcMixed3` frames) into `tfp`. */
int pa_stks(in_path, tfp, out_cnt)
char *in_path;
C_FILE *tfp;
int *out_cnt;
{
    C_FILE *c_open();
    char *c_mset();
    C_FILE *ifp;
    char ibuf[512];
    cp_t obuf[32];
    cpbuf_t ncb;
    int ipos;
    int ilen;
    int ieof;
    int on;
    int cnt;
    int first;
    int esc;
    int sn;
    int tb;
    int tn;
    int dlen;
    int mlen;
    int rem;
    int i;
    int b0;
    int b1;
    int b2;
    int chunk;
    cp_t c;
    cp_t mc;

    ifp = c_open(in_path, "rb");
    if (!ifp) return -1;
    ipos = 0;
    ilen = 0;
    ieof = 0;
    on = 0;
    cnt = 0;
    first = 1;
    esc = 0;

    for (;;) {
        if (pa_fill(ifp, ibuf, &ipos, &ilen, &ieof, 64) < 0) {
            c_close(ifp);
            return -1;
        }
        if (first) {
            first = 0;
            if (ilen >= 21 && dm_skhd(ibuf, ilen) == 21) ipos = 21;
        }
        if (ipos >= ilen) break;
        if (dt_dec1(ibuf, ilen, &ipos, &c) != 0 ||
            pa_put(tfp, obuf, &on, &cnt, &c) != 0) {
            c_close(ifp);
            return -1;
        }
        if (esc) {
            esc = 0;
            continue;
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            esc = 1;
            continue;
        }
        if (cp_is_short(&c, &sn) && sn == 203) {
            if (pa_fill(ifp, ibuf, &ipos, &ilen, &ieof, 64) < 0) {
                c_close(ifp);
                return -1;
            }
            if (ipos >= ilen) continue;
            tb = ibuf[ipos] & 0377;
            if (((tb & 0300) == 0200) || tb < 5) {
                tn = tb & 0177;
                if (tn > 4) {
                    if ((tb & 0300) == 0200) { c_close(ifp); return -1; }
                    continue;
                }
                if (ilen - ipos < 17 ||
                    dm_rbe(ibuf + ipos + 1, &dlen) != 0) {
                    c_close(ifp);
                    return -1;
                }
                ipos = ipos + 17;
                if (tn == 2) {
                    if (pa_fill(ifp, ibuf, &ipos, &ilen, &ieof, 16) < 16 ||
                        dm_rbe(ibuf + ipos, &mlen) != 0) {
                        c_close(ifp);
                        return -1;
                    }
                    ipos = ipos + 16;
                    rem = mlen;
                    while (rem > 0) {
                        if (pa_fill(ifp, ibuf, &ipos, &ilen, &ieof, 32) <= 0) {
                            c_close(ifp);
                            return -1;
                        }
                        i = ipos;
                        if (dt_dec1(ibuf, ilen, &ipos, &mc) != 0 ||
                            pa_put(tfp, obuf, &on, &cnt, &mc) != 0) {
                            c_close(ifp);
                            return -1;
                        }
                        rem = rem - (ipos - i);
                    }
                    if (rem != 0) { c_close(ifp); return -1; }
                } else if (tn >= 3) {
                    if (pa_fill(ifp, ibuf, &ipos, &ilen, &ieof, 32) < 32) {
                        c_close(ifp);
                        return -1;
                    }
                    ipos = ipos + 32;
                }
                cb_init(&ncb);
                if (dc_wint(dlen, &ncb) != 0) {
                    cb_free(&ncb);
                    c_close(ifp);
                    return -1;
                }
                for (i = 0; i < ncb.clen; i++) {
                    if (pa_put(tfp, obuf, &on, &cnt, &ncb.cdata[i]) != 0) {
                        cb_free(&ncb);
                        c_close(ifp);
                        return -1;
                    }
                }
                cb_free(&ncb);
                rem = dlen;
                while (rem > 0) {
                    chunk = (rem >= 3) ? 3 : rem;
                    if (pa_fill(ifp, ibuf, &ipos, &ilen, &ieof, chunk) < chunk) {
                        c_close(ifp);
                        return -1;
                    }
                    b0 = ibuf[ipos] & 0377;
                    b1 = (chunk >= 2) ? (ibuf[ipos + 1] & 0377) : 0;
                    b2 = (chunk >= 3) ? (ibuf[ipos + 2] & 0377) : 0;
                    ipos = ipos + chunk;
                    rem = rem - chunk;
                    cp_short(127 + ((b0 >> 2) & 63), &mc);
                    if (pa_put(tfp, obuf, &on, &cnt, &mc) != 0) { c_close(ifp); return -1; }
                    cp_short(127 + (((b0 & 3) << 4) | ((b1 >> 4) & 15)), &mc);
                    if (pa_put(tfp, obuf, &on, &cnt, &mc) != 0) { c_close(ifp); return -1; }
                    if (chunk >= 2) cp_short(127 + (((b1 & 15) << 2) | ((b2 >> 6) & 3)), &mc);
                    else cp_short(195, &mc);
                    if (pa_put(tfp, obuf, &on, &cnt, &mc) != 0) { c_close(ifp); return -1; }
                    if (chunk >= 3) cp_short(127 + (b2 & 63), &mc);
                    else cp_short(195, &mc);
                    if (pa_put(tfp, obuf, &on, &cnt, &mc) != 0) { c_close(ifp); return -1; }
                }
                cp_short(204, &mc);
                if (pa_put(tfp, obuf, &on, &cnt, &mc) != 0) {
                    c_close(ifp);
                    return -1;
                }
            }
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
