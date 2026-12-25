#include "compat.h"
#include "dctf.h"
#include "p_sup.h"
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
 * p_sup.c -- `dc-exec` 16-bit Research UNIX V4/V5 multi-pass supervisor
 * Part 1: streaming `DcMixed3` I/O, scratch path builders, and interactive I/O.
 */

/* ps_atoi: parse non-negative decimal integer string `s`. */
int ps_atoi(s)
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

/* ps_pu32: parse decimal string `s` into 4-byte little-endian `out4`. */
int ps_pu32(s, out4)
char *s;
char *out4;
{
    char ten4[4];
    char d4[4];
    char prod[4];
    wn_zero(out4, 4);
    wn_u32i(ten4, 10, 4);
    if (*s < '0' || *s > '9') return -1;
    while (*s >= '0' && *s <= '9') {
        wn_mul(prod, out4, ten4, 4);
        wn_u32i(d4, *s - '0', 4);
        wn_add(out4, prod, d4, 4);
        s++;
    }
    return (*s == 0) ? 0 : -1;
}

/* ps_phex: decode ASCII hex string `s` into `out`. */
int ps_phex(s, out)
char *s;
bytebuf_t *out;
{
    int hi;
    int d;
    int c;
    hi = -1;
    while (*s) {
        c = *s++ & 0377;
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n') continue;
        if (c >= '0' && c <= '9') d = c - '0';
        else if (c >= 'a' && c <= 'f') d = 10 + (c - 'a');
        else if (c >= 'A' && c <= 'F') d = 10 + (c - 'A');
        else return -1;
        if (hi < 0) hi = d;
        else {
            if (bb_push(out, ((hi << 4) | d) & 0377) != 0) return -1;
            hi = -1;
        }
    }
    return (hi < 0) ? 0 : -1;
}

/* ps_bdir: extract directory prefix of `argv0` (default `"./"`) into `out`. */
int ps_bdir(argv0, out)
char *argv0;
char *out;
{
    int last;
    int i;
    last = -1;
    for (i = 0; argv0 && argv0[i]; i++) {
        if (argv0[i] == '/') last = i;
    }
    if (last < 0) {
        out[0] = '.';
        out[1] = '/';
        out[2] = 0;
        return 0;
    }
    if (last >= 94) last = 94;
    for (i = 0; i <= last; i++) out[i] = argv0[i];
    out[last + 1] = 0;
    return 0;
}

/* ps_mkpt: build `<dir>/<leaf>` into `out`. */
int ps_mkpt(dir, leaf, out)
char *dir;
char *leaf;
char *out;
{
    int p;
    int i;
    p = 0;
    if (dir && dir[0]) {
        for (i = 0; dir[i] && p < 96; i++) out[p++] = dir[i];
        if (p > 0 && out[p - 1] != '/') out[p++] = '/';
    }
    for (i = 0; leaf[i] && p < 124; i++) out[p++] = leaf[i];
    out[p] = 0;
    return 0;
}

/* ps_dpth: build `<wdir>/d<dep>_<tag>` (`<= 7`-char leaf for V4/V5 DIRSIZ). */
int ps_dpth(wdir, dep, tag, out)
char *wdir;
int dep;
char *tag;
char *out;
{
    char leaf[16];
    int p;
    int i;
    p = 0;
    leaf[p++] = 'd';
    if (dep >= 10) leaf[p++] = '0' + (dep / 10);
    leaf[p++] = '0' + (dep % 10);
    leaf[p++] = '_';
    for (i = 0; tag[i] && p < 13; i++) leaf[p++] = tag[i];
    leaf[p] = 0;
    return ps_mkpt(wdir, leaf, out);
}

/* ps_run: run sibling pass binary `<sp_bdir><name>` with `av` (av[0]=prog). */
int ps_run(sp, name, av)
ps_sup_t *sp;
char *name;
char **av;
{
    char prog[128];
    int p;
    int i;
    p = 0;
    for (i = 0; sp->sp_bdir[i] && p < 96; i++) prog[p++] = sp->sp_bdir[i];
    for (i = 0; name[i] && p < 124; i++) prog[p++] = name[i];
    prog[p] = 0;
    av[0] = prog;
    return c_run(prog, av);
}

/* ps_cpfl: copy file `src` to `dst` in 256-byte chunks (stripping `DcMM\0` if `skh`). */
int ps_cpfl(src, dst, skh)
char *src;
char *dst;
int skh;
{
    C_FILE *c_open();
    C_FILE *fi;
    C_FILE *fo;
    char buf[256];
    int nr;
    int first;
    int off;

    fi = c_open(src, "rb");
    if (!fi) return -1;
    fo = c_open(dst, "wb");
    if (!fo) { c_close(fi); return -1; }
    first = skh;
    while ((nr = c_read(fi, buf, 256)) > 0) {
        off = 0;
        if (first) {
            first = 0;
            off = dm_skhd(buf, nr);
        }
        if (nr > off && c_write(fo, buf + off, nr - off) != nr - off) {
            c_close(fi);
            c_close(fo);
            return -1;
        }
    }
    c_close(fi);
    c_close(fo);
    return 0;
}

/* ps_werr: write structured `Dc 552..553` error record `msg` to file `path`. */
int ps_werr(msg, path)
char *msg;
char *path;
{
    C_FILE *c_open();
    C_FILE *fp;
    bytebuf_t bb;
    int rc;
    bb_init(&bb);
    if (dc_werr(msg, &bb) != 0) { bb_free(&bb); return -1; }
    fp = c_open(path, "wb");
    if (!fp) { bb_free(&bb); return -1; }
    rc = (c_write(fp, bb.data, bb.len) == bb.len) ? 0 : -1;
    c_close(fp);
    bb_free(&bb);
    return rc;
}

/* ps_wfls / ps_wapp / ps_wcp: 256-byte buffered file writer helpers. */
int ps_wfls(wb)
ps_wbuf_t *wb;
{
    if (wb->wb_len <= 0) return 0;
    if (c_write(wb->wb_fp, wb->wb_buf, wb->wb_len) != wb->wb_len) return -1;
    wb->wb_len = 0;
    return 0;
}

int ps_wapp(wb, src, len)
ps_wbuf_t *wb;
char *src;
int len;
{
    char *c_mcpy();
    int off;
    int spc;
    int n;
    off = 0;
    while (off < len) {
        if (wb->wb_len >= 256 && ps_wfls(wb) != 0) return -1;
        spc = 256 - wb->wb_len;
        n = len - off;
        if (n > spc) n = spc;
        c_mcpy(wb->wb_buf + wb->wb_len, src + off, n);
        wb->wb_len = wb->wb_len + n;
        off = off + n;
    }
    return 0;
}

int ps_wcp(wb, c)
ps_wbuf_t *wb;
cp_t *c;
{
    bytebuf_t tmp;
    char sbuf[24];
    tmp.data = sbuf;
    tmp.len = 0;
    tmp.cap = 24;
    if (dt_enc1(c, &tmp) != 0) return -1;
    return ps_wapp(wb, sbuf, tmp.len);
}

/* ps_fini / ps_ffil / ps_fskp / ps_fdec: 512-byte sliding file reader. */
int ps_fini(fs, fp)
ps_fstm_t *fs;
C_FILE *fp;
{
    fs->fs_fp = fp;
    fs->fs_pos = 0;
    fs->fs_len = 0;
    fs->fs_eof = 0;
    return 0;
}

int ps_ffil(fs, min_b)
ps_fstm_t *fs;
int min_b;
{
    char *c_mmov();
    int rem;
    int nr;
    if (fs->fs_len - fs->fs_pos >= min_b) return fs->fs_len - fs->fs_pos;
    rem = fs->fs_len - fs->fs_pos;
    if (rem > 0 && fs->fs_pos > 0) {
        c_mmov(fs->fs_buf, fs->fs_buf + fs->fs_pos, rem);
    }
    fs->fs_pos = 0;
    fs->fs_len = rem;
    while (!fs->fs_eof && fs->fs_len < min_b && fs->fs_len < 512) {
        nr = c_read(fs->fs_fp, fs->fs_buf + fs->fs_len, 512 - fs->fs_len);
        if (nr < 0) return -1;
        if (nr == 0) fs->fs_eof = 1;
        else fs->fs_len = fs->fs_len + nr;
    }
    return fs->fs_len - fs->fs_pos;
}

int ps_fcpn(fs, wb, len4)
ps_fstm_t *fs;
ps_wbuf_t *wb;
char *len4;
{
    char rem4[4];
    char c4[4];
    int chunk;
    int av;
    wn_copy(rem4, len4, 4);
    while (!(rem4[0] == 0 && rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0)) {
        if (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0) {
            chunk = rem4[0] & 0377;
        } else {
            chunk = 256;
        }
        av = ps_ffil(fs, chunk);
        if (av < chunk) return -1;
        if (wb && ps_wapp(wb, fs->fs_buf + fs->fs_pos, chunk) != 0) return -1;
        fs->fs_pos = fs->fs_pos + chunk;
        wn_u32i(c4, chunk, 4);
        wn_sub(rem4, rem4, c4, 4);
    }
    return 0;
}

int ps_fdec(fs, out_cp, out_raw, out_rlen)
ps_fstm_t *fs;
cp_t *out_cp;
char *out_raw;
int *out_rlen;
{
    char *c_mcpy();
    int av;
    int p;
    int rl;
    av = ps_ffil(fs, 24);
    if (av <= 0) return 0;
    p = fs->fs_pos;
    if (dt_dec1(fs->fs_buf, fs->fs_len, &p, out_cp) != 0) return -1;
    rl = p - fs->fs_pos;
    if (out_raw) c_mcpy(out_raw, fs->fs_buf + fs->fs_pos, rl);
    if (out_rlen) *out_rlen = rl;
    fs->fs_pos = p;
    return 1;
}

/*
 * ps_fbin: if `fs` at current position (right after `Dc 203`) begins a raw
 * `DcMixed3` binary frame (`0x80..0x84`), copy its entire raw frame header +
 * payload (`1 + mlen + 16 + dlen` bytes, up to 4 GiB!) into `wb` (if non-NULL).
 * Returns `1` if a binary frame was consumed, `0` if Base64 DcTF, `-1` on err.
 */
int ps_fbin(fs, wb)
ps_fstm_t *fs;
ps_wbuf_t *wb;
{
    int av;
    int ft;
    int bt;
    int mlen;
    int hdr;
    int i;
    char dln4[4];

    av = ps_ffil(fs, 36);
    if (av < 18) return 0;
    ft = fs->fs_buf[fs->fs_pos] & 0377;
    if ((ft & 0300) != 0200) return 0;
    bt = ft & 0177;
    if (bt > 4) return 0;
    mlen = 0;
    if (bt == 2 || bt == 3) {
        mlen = ((fs->fs_buf[fs->fs_pos + 1] & 0377) << 8) |
               (fs->fs_buf[fs->fs_pos + 2] & 0377);
        hdr = 3;
    } else if (bt == 4) {
        if (fs->fs_buf[fs->fs_pos + 1] != 0 ||
            fs->fs_buf[fs->fs_pos + 2] != 0) return -1;
        mlen = ((fs->fs_buf[fs->fs_pos + 3] & 0377) << 8) |
               (fs->fs_buf[fs->fs_pos + 4] & 0377);
        hdr = 5;
    } else {
        hdr = 1;
    }
    if (wb && ps_wapp(wb, fs->fs_buf + fs->fs_pos, hdr) != 0) return -1;
    fs->fs_pos = fs->fs_pos + hdr;
    if (mlen > 0) {
        wn_u32i(dln4, mlen, 4);
        if (ps_fcpn(fs, wb, dln4) != 0) return -1;
    }
    if (ps_ffil(fs, 16) < 16) return -1;
    for (i = 0; i < 12; i++) {
        if (fs->fs_buf[fs->fs_pos + i] != 0) return -1;
    }
    dln4[0] = fs->fs_buf[fs->fs_pos + 15];
    dln4[1] = fs->fs_buf[fs->fs_pos + 14];
    dln4[2] = fs->fs_buf[fs->fs_pos + 13];
    dln4[3] = fs->fs_buf[fs->fs_pos + 12];
    if (wb && ps_wapp(wb, fs->fs_buf + fs->fs_pos, 16) != 0) return -1;
    fs->fs_pos = fs->fs_pos + 16;
    if (ps_fcpn(fs, wb, dln4) != 0) return -1;
    return 1;
}

/* ps_frpn: parse `Dc 1965..1966` or `Dc 641` pin starting with token `first_c`. */
int ps_frpn(fs, first_c, out_pin)
ps_fstm_t *fs;
cp_t *first_c;
cp_t *out_pin;
{
    cpbuf_t pcb;
    cp_t c;
    int sn;
    int tp;
    int rc;

    cb_init(&pcb);
    if (cb_push(&pcb, first_c) != 0) { cb_free(&pcb); return -1; }
    if (cp_is_short(first_c, &sn) && sn == 1965) {
        for (;;) {
            if (ps_fdec(fs, &c, C_NULL, C_NULL) != 1 ||
                cb_push(&pcb, &c) != 0) {
                cb_free(&pcb);
                return -1;
            }
            if (cp_is_short(&c, &sn) && (sn == 255 || sn == 2239)) {
                if (ps_fdec(fs, &c, C_NULL, C_NULL) != 1 ||
                    cb_push(&pcb, &c) != 0) {
                    cb_free(&pcb);
                    return -1;
                }
                continue;
            }
            if (cp_is_short(&c, &sn) && sn == 1966) break;
        }
    } else if (cp_is_short(first_c, &sn) && sn == 641) {
        if (ps_fdec(fs, &c, C_NULL, C_NULL) != 1 ||
            cb_push(&pcb, &c) != 0) {
            cb_free(&pcb);
            return -1;
        }
        if (cp_is_short(&c, &sn) && sn == 2239) {
            if (ps_fdec(fs, &c, C_NULL, C_NULL) != 1 ||
                cb_push(&pcb, &c) != 0) {
                cb_free(&pcb);
                return -1;
            }
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            if (ps_fdec(fs, &c, C_NULL, C_NULL) != 1 ||
                cb_push(&pcb, &c) != 0) {
                cb_free(&pcb);
                return -1;
            }
        }
    } else {
        cb_free(&pcb);
        return -1;
    }
    tp = 0;
    rc = dc_rpin(pcb.cdata, pcb.clen, &tp, out_pin, 1);
    cb_free(&pcb);
    return (rc == 0) ? 0 : -1;
}

/* ps_fdpn: inspect leading tokens of file `path` for an inline document pin. */
int ps_fdpn(path, out_pin)
char *path;
cp_t *out_pin;
{
    C_FILE *c_open();
    C_FILE *fp;
    ps_fstm_t fs;
    cp_t c;
    int sn;
    int ccls;
    int bdep;
    int rc;

    fp = c_open(path, "rb");
    if (!fp) return 0;
    ps_fini(&fs, fp);
    if (ps_ffil(&fs, 21) >= 21 && dm_skhd(fs.fs_buf, fs.fs_len) == 21) {
        fs.fs_pos = 21;
    }
    for (;;) {
        if (ps_fdec(&fs, &c, C_NULL, C_NULL) != 1) { c_close(fp); return 0; }
        if (!cp_is_short(&c, &sn) ||
            (sn != 246 && sn != 247 && sn != 249 && sn != 250)) {
            break;
        }
        ccls = (sn <= 247) ? 248 : 251;
        bdep = 1;
        while (bdep > 0) {
            if (ps_fdec(&fs, &c, C_NULL, C_NULL) != 1) { c_close(fp); return 0; }
            if (cp_is_short(&c, &sn)) {
                if (sn == 255) {
                    if (ps_fdec(&fs, &c, C_NULL, C_NULL) != 1) {
                        c_close(fp);
                        return 0;
                    }
                } else if (ccls == 251 && (sn == 249 || sn == 250)) {
                    bdep++;
                } else if (sn == ccls) {
                    bdep--;
                }
            }
        }
    }
    if (cp_is_short(&c, &sn) && sn == 1938) {
        if (ps_fdec(&fs, &c, C_NULL, C_NULL) != 1) { c_close(fp); return 0; }
    }
    rc = ps_frpn(&fs, &c, out_pin);
    c_close(fp);
    return (rc == 0) ? 1 : 0;
}

/* ps_cpwm: stream Dc-WASM program argument of `Dc 1940` from `fs` into `out_f`. */
int ps_cpwm(fs, out_f)
ps_fstm_t *fs;
char *out_f;
{
    C_FILE *c_open();
    ps_wbuf_t wb;
    cp_t c;
    char raw[24];
    int rl;
    int sn;
    int opn;
    int cls;
    int dep;
    int ccls;
    int bdep;
    int r;

    wb.wb_fp = c_open(out_f, "wb");
    wb.wb_len = 0;
    if (!wb.wb_fp) return -1;

    if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
    /* Optional leading pin on Wasm program */
    if (cp_is_short(&c, &sn) && sn == 1965) {
        for (;;) {
            if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
            if (cp_is_short(&c, &sn) && (sn == 255 || sn == 2239)) {
                if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
                continue;
            }
            if (cp_is_short(&c, &sn) && sn == 1966) break;
        }
        if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
    } else if (cp_is_short(&c, &sn) && sn == 641) {
        if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
        if (cp_is_short(&c, &sn) && (sn == 255 || sn == 2239)) {
            if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
        }
        if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
    }

    while (cp_is_short(&c, &sn) &&
           (sn == 246 || sn == 247 || sn == 249 || sn == 250)) {
        ccls = (sn <= 247) ? 248 : 251;
        bdep = 1;
        while (bdep > 0) {
            if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
            if (cp_is_short(&c, &sn)) {
                if (sn == 255) {
                    if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
                } else if (ccls == 251 && (sn == 249 || sn == 250)) bdep++;
                else if (sn == ccls) bdep--;
            }
        }
        if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
    }

    if (!cp_is_short(&c, &sn) || (sn != 1927 && sn != 260)) goto err;
    opn = sn;
    cls = (sn == 1927) ? 1928 : 261;
    dep = 1;
    ccls = 0;
    bdep = 0;

    while (dep > 0) {
        if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
        if (ccls != 0) {
            if (cp_is_short(&c, &sn)) {
                if (sn == 255) {
                    if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
                } else if (ccls == 251 && (sn == 249 || sn == 250)) bdep++;
                else if (sn == ccls) {
                    bdep--;
                    if (bdep <= 0) ccls = 0;
                }
            }
            continue;
        }
        if (!cp_is_short(&c, &sn)) continue;
        if (sn == 255 || sn == 2239) {
            if (ps_fdec(fs, &c, raw, &rl) != 1 || ps_wapp(&wb, raw, rl) != 0) goto err;
            continue;
        }
        if (sn == 246 || sn == 247) { ccls = 248; bdep = 1; continue; }
        if (sn == 249 || sn == 250) { ccls = 251; bdep = 1; continue; }
        if (sn == 203) {
            r = ps_fbin(fs, &wb);
            if (r < 0) goto err;
            continue;
        }
        if (sn == opn) dep++;
        else if (sn == cls) dep--;
    }

    if (ps_wfls(&wb) != 0) goto err;
    c_close(wb.wb_fp);
    return 0;
err:
    c_close(wb.wb_fp);
    return -1;
}

/* ps_uwfl: stream-unwrap `[string]` literal from `fs` into `out_f` (1.0x DcMM). */
int ps_uwfl(fs, out_f)
ps_fstm_t *fs;
char *out_f;
{
    C_FILE *c_open();
    ps_wbuf_t wb;
    cp_t c;
    cp_t c2;
    cp_t c3;
    char raw[24];
    char raw2[24];
    int rl;
    int rl2;
    int sn;
    int has_p;
    int r;

    wb.wb_fp = c_open(out_f, "wb");
    wb.wb_len = 0;
    if (!wb.wb_fp) return -1;

    if (ps_fdec(fs, &c, raw, &rl) != 1 ||
        !cp_is_short(&c, &sn) || sn != 260) goto err;
    if (ps_fdec(fs, &c, raw, &rl) != 1) goto err;
    has_p = 0;
    if (cp_is_short(&c, &sn) && sn == 264) {
        /* `260 264 ... 261` */
    } else if (cp_is_short(&c, &sn) && sn == 262) {
        if (ps_fdec(fs, &c2, C_NULL, C_NULL) != 1 ||
            !cp_is_short(&c2, &sn) || sn != 264 ||
            ps_fdec(fs, &c3, C_NULL, C_NULL) != 1 ||
            !cp_is_short(&c3, &sn) || sn != 263) goto err;
    } else {
        has_p = 1;
    }

    for (;;) {
        if (!has_p) {
            if (ps_fdec(fs, &c, raw, &rl) != 1) goto err;
        }
        has_p = 0;
        if (cp_is_short(&c, &sn) && sn == 261) break;
        if (cp_is_short(&c, &sn) && sn == 255) {
            if (ps_fdec(fs, &c2, raw2, &rl2) != 1 ||
                ps_wapp(&wb, raw2, rl2) != 0) goto err;
            continue;
        }
        if (ps_wapp(&wb, raw, rl) != 0) goto err;
        if (cp_is_short(&c, &sn) && sn == 203) {
            r = ps_fbin(fs, &wb);
            if (r < 0) goto err;
        }
    }
    if (ps_fdec(fs, &c, C_NULL, C_NULL) != 0) goto err;
    if (ps_wfls(&wb) != 0) goto err;
    c_close(wb.wb_fp);
    return 0;
err:
    c_close(wb.wb_fp);
    return -1;
}

/* ps_wrfl: stream-wrap `in_f` as `260 262 264 263 ... 261` into `out_f` (1.0x DcMM). */
int ps_wrfl(in_f, out_f)
char *in_f;
char *out_f;
{
    C_FILE *c_open();
    C_FILE *fi;
    ps_fstm_t fs;
    ps_wbuf_t wb;
    cp_t t;
    cp_t esc;
    char raw[24];
    int rl;
    int sn;
    int r;

    fi = c_open(in_f, "rb");
    if (!fi) return -1;
    ps_fini(&fs, fi);
    if (ps_ffil(&fs, 21) >= 21 && dm_skhd(fs.fs_buf, fs.fs_len) == 21) {
        fs.fs_pos = 21;
    }

    wb.wb_fp = c_open(out_f, "wb");
    wb.wb_len = 0;
    if (!wb.wb_fp) { c_close(fi); return -1; }

    cp_short(255, &esc);
    cp_short(260, &t); if (ps_wcp(&wb, &t) != 0) goto err;
    cp_short(262, &t); if (ps_wcp(&wb, &t) != 0) goto err;
    cp_short(264, &t); if (ps_wcp(&wb, &t) != 0) goto err;
    cp_short(263, &t); if (ps_wcp(&wb, &t) != 0) goto err;

    for (;;) {
        r = ps_fdec(&fs, &t, raw, &rl);
        if (r < 0) goto err;
        if (r == 0) break;
        if (cp_is_short(&t, &sn) && sn == 203) {
            /* Peek whether raw DcMixed3 binary frame follows! */
            if (ps_ffil(&fs, 18) >= 18 &&
                (fs.fs_buf[fs.fs_pos] & 0300) == 0200 &&
                (fs.fs_buf[fs.fs_pos] & 0177) <= 4) {
                if (ps_wapp(&wb, raw, rl) != 0 ||
                    ps_fbin(&fs, &wb) != 1) goto err;
                continue;
            }
            if (ps_wcp(&wb, &esc) != 0 || ps_wapp(&wb, raw, rl) != 0) goto err;
            continue;
        }
        if (cp_is_short(&t, &sn) && (sn == 255 || sn == 261 || sn == 2239)) {
            if (ps_wcp(&wb, &esc) != 0) goto err;
        }
        if (ps_wapp(&wb, raw, rl) != 0) goto err;
    }

    cp_short(261, &t);
    if (ps_wcp(&wb, &t) != 0 || ps_wfls(&wb) != 0) goto err;
    c_close(wb.wb_fp);
    c_close(fi);
    return 0;
err:
    c_close(wb.wb_fp);
    c_close(fi);
    return -1;
}

/* ps_iprm: `--interactive` prompt on stderr + stdin hex reply into `rep_f`. */
int ps_iprm(req_f, rep_f)
char *req_f;
char *rep_f;
{
    C_FILE *c_open();
    C_FILE *fp;
    char *hd;
    char buf[128];
    bytebuf_t rbb;
    int nr;
    int i;
    int b;
    int ch;
    int hi;
    int d;
    int saw;

    hd = "0123456789abcdef";
    c_eputs("[interactive] request hex: ");
    fp = c_open(req_f, "rb");
    if (fp) {
        while ((nr = c_read(fp, buf, 128)) > 0) {
            for (i = 0; i < nr; i++) {
                b = buf[i] & 0377;
                c_eputch(hd[(b >> 4) & 15]);
                c_eputch(hd[b & 15]);
            }
        }
        c_close(fp);
    }
    c_eputs("\n[interactive] enter reply hex (or empty line for built-in): ");

    bb_init(&rbb);
    hi = -1;
    saw = 0;
    for (;;) {
        ch = c_getc();
        if (ch < 0 || ch == '\n') break;
        if (ch == ' ' || ch == '\t' || ch == '\r') continue;
        if (ch >= '0' && ch <= '9') d = ch - '0';
        else if (ch >= 'a' && ch <= 'f') d = 10 + (ch - 'a');
        else if (ch >= 'A' && ch <= 'F') d = 10 + (ch - 'A');
        else { bb_free(&rbb); return -1; }
        saw = 1;
        if (hi < 0) hi = d;
        else {
            if (bb_push(&rbb, ((hi << 4) | d) & 0377) != 0) {
                bb_free(&rbb);
                return -1;
            }
            hi = -1;
        }
    }
    if (hi >= 0) { bb_free(&rbb); return -1; }
    if (!saw) { bb_free(&rbb); return 0; }
    fp = c_open(rep_f, "wb");
    if (!fp || (rbb.len > 0 && c_write(fp, rbb.data, rbb.len) != rbb.len)) {
        if (fp) c_close(fp);
        bb_free(&rbb);
        return -1;
    }
    c_close(fp);
    bb_free(&rbb);
    return 1;
}

