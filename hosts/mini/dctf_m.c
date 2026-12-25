#include "compat.h"
#include "dctf.h"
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
 * dctf_m.c -- `DcMixed3` Base64/literal codecs, `Dc` number/string/error/pin
 * encoders & parsers, and debug codepoint pretty-printers (`cp_print`).
 */

int out_str(fp, s)
C_FILE *fp;
char *s;
{
    return c_write(fp, s, c_slen(s));
}

int out_uint(fp, v)
C_FILE *fp;
int v;
{
    char buf[12];
    int i;
    int n;
    if (v == 0) return c_write(fp, "0", 1);
    n = 0;
    while (v > 0 && n < 12) {
        buf[n++] = '0' + (v % 10);
        v = v / 10;
    }
    for (i = n - 1; i >= 0; i--) {
        c_write(fp, buf + i, 1);
    }
    return 0;
}

int out_hex2(fp, b)
C_FILE *fp;
int b;
{
    char *hx;
    char pair[2];
    hx = "0123456789abcdef";
    pair[0] = hx[(b >> 4) & 017];
    pair[1] = hx[b & 017];
    return c_write(fp, pair, 2);
}

/* cp_print: write concise human-readable Dc shorthand for `a` to `fp`. */
int cp_print(a, fp)
cp_t *a;
C_FILE *fp;
{
    int n;
    int i;
    int started;
    char ch;
    if (cp_is_short(a, &n)) {
        out_uint(fp, n);
    } else if (cp_is_fmt(a, &n)) {
        out_str(fp, "f");
        out_uint(fp, n);
    } else if (cp_fits_int(a)) {
        n = cp_to_int(a);
        if (n >= 32 && n < 127) {
            ch = n;
            out_str(fp, "'");
            c_write(fp, &ch, 1);
            out_str(fp, "'");
        } else {
            out_str(fp, "u");
            out_uint(fp, n);
        }
    } else {
        out_str(fp, "0x");
        started = 0;
        for (i = 15; i >= 0; i--) {
            if (started || a->b[i] != 0 || i == 0) {
                out_hex2(fp, a->b[i] & 0377);
                started = 1;
            }
        }
    }
    return 0;
}

/* cp_pseq: print space-separated sequence `cps[0..len-1]` to `fp`. */
C_FILE *g_cpfp;
cp_t g_cppg[64];
int g_cpb0;
int g_cpb1;
int g_cpnx;

int cp_sfil(fp)
C_FILE *fp;
{
    g_cpfp = fp;
    g_cpb0 = -1;
    g_cpb1 = -1;
    g_cpnx = 0;
    return 0;
}

cp_t *cp_at(cps, idx)
cp_t *cps;
int idx;
{
    extern int wn_u32i();
    extern int wn_shl();
    int blk;
    int off;
    int slot;
    char idx4[4];
    char off4[4];

    if (cps) return &cps[idx];
    blk = ((sizeof idx) < 4) ? ((idx >> 5) & 03777) : (idx >> 5);
    off = idx & 31;
    if (blk == g_cpb0) return &g_cppg[off];
    if (blk == g_cpb1) return &g_cppg[32 + off];

    slot = g_cpnx;
    g_cpnx = 1 - slot;
    wn_u32i(idx4, blk, 4);
    wn_shl(off4, idx4, 9, 4);
    c_sk32(g_cpfp, off4, C_SSET);
    c_read(g_cpfp, &g_cppg[slot * 32], 512);
    if (slot == 0) {
        g_cpb0 = blk;
        return &g_cppg[off];
    }
    g_cpb1 = blk;
    return &g_cppg[32 + off];
}

int cp_pseq(cps, len, fp)
cp_t *cps;
int len;
C_FILE *fp;
{
    int i;
    for (i = 0; i < len; i++) {
        if (i > 0) out_str(fp, " ");
        cp_print(cp_at(cps, i), fp);
    }
    return 0;
}

/* dm_b64: append Base64 Dcs (Short Dc 127..190, pad 195) for `payload[0..plen-1]`. */
int dm_b64(payload, plen, out)
char *payload;
int plen;
cpbuf_t *out;
{
    int i;
    int b0;
    int b1;
    int b2;
    cp_t tmp;
    for (i = 0; i < plen; i = i + 3) {
        b0 = payload[i] & 0377;
        b1 = (i + 1 < plen) ? (payload[i + 1] & 0377) : 0;
        b2 = (i + 2 < plen) ? (payload[i + 2] & 0377) : 0;
        cp_short(127 + ((b0 >> 2) & 63), &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        cp_short(127 + (((b0 & 3) << 4) | ((b1 >> 4) & 15)), &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        if (i + 1 < plen) cp_short(127 + (((b1 & 15) << 2) | ((b2 >> 6) & 3)), &tmp);
        else cp_short(195, &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        if (i + 2 < plen) cp_short(127 + (b2 & 63), &tmp);
        else cp_short(195, &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
    }
    return 0;
}

/*
 * dm_deca: decode a `DcMixed3` / `DcMixed2` / `DcTF` byte buffer into `cp_t`
 * codepoints in `out` (auto-skipping an optional 21-byte `DcMM\0` file header
 * and expanding any raw `Dc 203` binary frame into canonical `Dc 203 [meta]
 * [number:dlen] [base64 Dcs] Dc 204` tokens).
 */
int dm_deca(buf, len, out)
char *buf;
int len;
cpbuf_t *out;
{
    int pos;
    int esc;
    int sn;
    int r;
    int flen;
    int doff;
    int dlen;
    int moff;
    int mlen;
    int mp;
    cp_t c;
    cp_t mc;
    cp_t tag;

    pos = dm_skhd(buf, len);
    esc = 0;
    while (pos < len) {
        if (dt_dec1(buf, len, &pos, &c) != 0) return -1;
        if (cb_push(out, &c) != 0) return -1;
        if (esc) {
            esc = 0;
            continue;
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            esc = 1;
            continue;
        }
        if (cp_is_short(&c, &sn) && sn == 203) {
            r = dm_rlen(buf, len, pos, &flen, &doff, &dlen, &moff, &mlen);
            if (r < 0) return -1;
            if (r > 0) {
                mp = moff;
                while (mp < moff + mlen) {
                    if (dt_dec1(buf, moff + mlen, &mp, &mc) != 0) return -1;
                    if (cb_push(out, &mc) != 0) return -1;
                }
                if (dc_wint(dlen, out) != 0) return -1;
                if (dm_b64(buf + doff, dlen, out) != 0) return -1;
                cp_short(204, &tag);
                if (cb_push(out, &tag) != 0) return -1;
                pos = pos + flen;
            }
        }
    }
    return 0;
}

/*
 * dm_uwst: unwrap a `[string]` literal (`Dc 260 [264 | 262 264 263]? ... Dc 261`)
 * starting at `*pos` in `buf[0..len-1]` directly into raw `DcMixed3` bytes in
 * `out`, preserving embedded `0x80..0x83` binary frames in O(1) at 1.0x size.
 */
int dm_uwst(buf, len, pos, out)
char *buf;
int len;
int *pos;
bytebuf_t *out;
{
    int p;
    int p2;
    int ts;
    int sn;
    int r;
    int flen;
    cp_t c;
    cp_t t2;
    cp_t t3;

    p = *pos;
    if (dt_dec1(buf, len, &p, &c) != 0) return -1;
    if (!cp_is_short(&c, &sn) || sn != 260) return -1;

    /* Optional type header: `264` or `262 264 263`. */
    p2 = p;
    if (dt_dec1(buf, len, &p2, &c) == 0 && cp_is_short(&c, &sn)) {
        if (sn == 264) {
            p = p2;
        } else if (sn == 262) {
            if (dt_dec1(buf, len, &p2, &t2) != 0 ||
                !cp_is_short(&t2, &sn) || sn != 264) return -1;
            if (dt_dec1(buf, len, &p2, &t3) != 0 ||
                !cp_is_short(&t3, &sn) || sn != 263) return -1;
            p = p2;
        }
    }

    while (p < len) {
        ts = p;
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
        if (cp_is_short(&c, &sn) && sn == 261) {
            *pos = p;
            return 0;
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            ts = p;
            if (dt_dec1(buf, len, &p, &c) != 0) return -1;
            if (bb_app(out, buf + ts, p - ts) != 0) return -1;
        } else if (cp_is_short(&c, &sn) && sn == 203) {
            r = dm_rlen(buf, len, p, &flen, C_NULL, C_NULL, C_NULL, C_NULL);
            if (r < 0) return -1;
            if (r > 0) {
                if (bb_app(out, buf + ts, (p - ts) + flen) != 0) return -1;
                p = p + flen;
            } else {
                if (bb_app(out, buf + ts, p - ts) != 0) return -1;
            }
        } else {
            if (bb_app(out, buf + ts, p - ts) != 0) return -1;
        }
    }
    return -1;
}

/*
 * dm_wrst: wrap raw `DcMixed3` bytes `raw[0..raw_len-1]` into a canonical
 * `[string]` literal (`Dc 260 262 264 263 <escaped> Dc 261`) in `out`,
 * preserving embedded `0x80..0x83` frames at 1.0x size (upgrading any legacy
 * `DcMixed2` frame tags via `| 0200`).
 */
int dm_wrst(raw, raw_len, out)
char *raw;
int raw_len;
bytebuf_t *out;
{
    int p;
    int ts;
    int sn;
    int r;
    int flen;
    cp_t c;
    cp_t esc_cp;
    cp_t hdr[4];
    int i;

    cp_short(260, &hdr[0]);
    cp_short(262, &hdr[1]);
    cp_short(264, &hdr[2]);
    cp_short(263, &hdr[3]);
    for (i = 0; i < 4; i++) {
        if (dt_enc1(&hdr[i], out) != 0) return -1;
    }
    cp_short(255, &esc_cp);

    p = dm_skhd(raw, raw_len);
    while (p < raw_len) {
        ts = p;
        if (dt_dec1(raw, raw_len, &p, &c) != 0) return -1;
        if (cp_is_short(&c, &sn) && sn == 203) {
            r = dm_rlen(raw, raw_len, p, &flen, C_NULL, C_NULL, C_NULL, C_NULL);
            if (r < 0) return -1;
            if (r > 0) {
                if (bb_app(out, raw + ts, p - ts) != 0) return -1;
                if (bb_push(out, (raw[p] & 0377) | 0200) != 0) return -1;
                if (flen > 1 && bb_app(out, raw + p + 1, flen - 1) != 0) return -1;
                p = p + flen;
                continue;
            }
            if (dt_enc1(&esc_cp, out) != 0) return -1;
            if (bb_app(out, raw + ts, p - ts) != 0) return -1;
        } else if (cp_is_short(&c, &sn) &&
                   (sn == 255 || sn == 261 || sn == 2239)) {
            if (dt_enc1(&esc_cp, out) != 0) return -1;
            if (bb_app(out, raw + ts, p - ts) != 0) return -1;
        } else {
            if (bb_app(out, raw + ts, p - ts) != 0) return -1;
        }
    }
    cp_short(261, &c);
    return dt_enc1(&c, out);
}

/* dc_rnum: read `[number]` (`Dc 6 <fmt> [Dc 11]? <b64_digit>+ Dc 7`). */
int dc_rnum(cps, len, pos, neg, mag)
cp_t *cps;
int len;
int *pos;
int *neg;
cp_t *mag;
{
    int p;
    int n;
    cp_t val;
    int is_neg;
    int saw_digit;
    p = *pos;
    if (p + 3 > len) return -1;
    if (!cp_is_short(cp_at(cps, p), &n) || n != 6) return -1;
    p++;
    if (!cp_is_fmt(cp_at(cps, p), C_NULL)) return -1;
    p++;
    is_neg = 0;
    if (p < len && cp_is_short(cp_at(cps, p), &n) && n == 11) {
        is_neg = 1;
        p++;
    }
    cp_zero(&val);
    saw_digit = 0;
    while (p < len && cp_is_short(cp_at(cps, p), &n) && n >= 127 && n <= 190) {
        cp_shl6_or(&val, n - 127);
        saw_digit = 1;
        p++;
    }
    if (!saw_digit) return -1;
    if (p >= len || !cp_is_short(cp_at(cps, p), &n) || n != 7) return -1;
    p++;
    *neg = is_neg;
    cp_copy(mag, &val);
    *pos = p;
    return 0;
}

int push_short(out, n)
cpbuf_t *out;
int n;
{
    cp_t tmp;
    cp_short(n, &tmp);
    return cb_push(out, &tmp);
}

int push_fmt(out, n)
cpbuf_t *out;
int n;
{
    cp_t tmp;
    cp_fmt(n, &tmp);
    return cb_push(out, &tmp);
}

/* dc_wnum: encode `(neg, mag_in)` as `Dc 6 f199 [11] digit+ Dc 7`. */
int dc_wnum(mag_in, neg, out)
cp_t *mag_in;
int neg;
cpbuf_t *out;
{
    char digits[24];
    cp_t mag;
    int nd;
    int i;
    cp_copy(&mag, mag_in);
    if (push_short(out, 6) != 0) return -1;
    if (push_fmt(out, 199) != 0) return -1;
    if (neg && !cp_is_zero(&mag)) {
        if (push_short(out, 11) != 0) return -1;
    }
    if (cp_is_zero(&mag)) {
        if (push_short(out, 127) != 0) return -1;
    } else {
        nd = 0;
        while (!cp_is_zero(&mag) && nd < 24) {
            digits[nd++] = mag.b[0] & 077;
            cp_shr6(&mag);
        }
        for (i = nd - 1; i >= 0; i--) {
            if (push_short(out, 127 + (digits[i] & 0377)) != 0) return -1;
        }
    }
    return push_short(out, 7);
}

/* dc_wint: encode non-negative native `int v` as a Dc number. */
int dc_wint(v, out)
int v;
cpbuf_t *out;
{
    cp_t tmp;
    cp_from_int(v, &tmp);
    return dc_wnum(&tmp, 0, out);
}

/* dc_wstr: wrap `raw[0..raw_len-1]` in `Dc 260 262 264 263 ... Dc 261`. */
int dc_wstr(raw, raw_len, out)
cp_t *raw;
int raw_len;
cpbuf_t *out;
{
    int i;
    int n;
    if (push_short(out, 260) != 0) return -1;
    if (push_short(out, 262) != 0) return -1;
    if (push_short(out, 264) != 0) return -1;
    if (push_short(out, 263) != 0) return -1;
    for (i = 0; i < raw_len; i++) {
        if (cp_is_short(&raw[i], &n) && (n == 255 || n == 261 || n == 2239)) {
            if (push_short(out, 255) != 0) return -1;
        }
        if (cb_push(out, &raw[i]) != 0) return -1;
    }
    return push_short(out, 261);
}

/* dc_rstr: unwrap `[string]` literal (`260 [264 | 262 264 263]? ... 261`) into `out`. */
int dc_rstr(cps, len, pos, out)
cp_t *cps;
int len;
int *pos;
cpbuf_t *out;
{
    int p;
    int n;
    int n2;
    int n3;
    p = *pos;
    if (p + 2 > len) return -1;
    if (!cp_is_short(cp_at(cps, p), &n) || n != 260) return -1;
    p++;
    if (p < len && cp_is_short(cp_at(cps, p), &n)) {
        if (n == 264) {
            p++;
        } else if (n == 262) {
            if (p + 2 >= len) return -1;
            if (!cp_is_short(cp_at(cps, p + 1), &n2) || n2 != 264) return -1;
            if (!cp_is_short(cp_at(cps, p + 2), &n3) || n3 != 263) return -1;
            p = p + 3;
        }
    }
    while (p < len) {
        if (cp_is_short(cp_at(cps, p), &n) && n == 255) {
            if (p + 1 >= len) return -1;
            if (cb_push(out, cp_at(cps, p + 1)) != 0) return -1;
            p = p + 2;
        } else if (cp_is_short(cp_at(cps, p), &n) && n == 261) {
            p++;
            *pos = p;
            return 0;
        } else {
            if (cb_push(out, cp_at(cps, p)) != 0) return -1;
            p++;
        }
    }
    return -1;
}

/* dc_werr: encode ASCII error `msg` inside `Dc 552 .. Dc 553` into `out_bb`. */
int dc_werr(msg, out_bb)
char *msg;
bytebuf_t *out_bb;
{
    cp_t c;
    int i;
    cp_short(552, &c);
    if (dt_enc1(&c, out_bb) != 0) return -1;
    if (msg) {
        for (i = 0; msg[i]; i++) {
            cp_from_int(msg[i] & 0377, &c);
            if (dt_enc1(&c, out_bb) != 0) return -1;
        }
    }
    cp_short(553, &c);
    return dt_enc1(&c, out_bb);
}

/* dc_ratm: read one `[atom_dc]` (allowing optional `Dc 2239` / `Dc 255` quotes). */
int dc_ratm(cps, len, pos, allow_q, out_cp)
cp_t *cps;
int len;
int *pos;
int allow_q;
cp_t *out_cp;
{
    int p;
    int n;
    p = *pos;
    if (p >= len) return -1;
    if (allow_q && cp_is_short(cp_at(cps, p), &n) && n == 2239) {
        p++;
        if (p >= len) return -1;
    }
    if (cp_is_short(cp_at(cps, p), &n) && n == 255) {
        p++;
        if (p >= len) return -1;
        cp_copy(out_cp, cp_at(cps, p));
        *pos = p + 1;
        return 0;
    }
    if (cp_is_short(cp_at(cps, p), &n) && n == 616) return -1;
    cp_copy(out_cp, cp_at(cps, p));
    *pos = p + 1;
    return 0;
}

/*
 * dc_rpin: parse a `[pin_description]` starting at `cps[*pos]`:
 *   - `Dc 1965 (Dc 641 <atom> | Dc 1967 <atom>)+ Dc 1966`
 *   - or, when `allow_leg != 0`, legacy `Dc 641 <atom>`.
 * Verifies System-block bounds (`cp_isys`) and `sys_pin <= glob_pin`.
 * Returns 0 on success (advancing `*pos` and writing `*out_pin`), -1 on error.
 */
int dc_rpin(cps, len, pos, out_pin, allow_leg)
cp_t *cps;
int len;
int *pos;
cp_t *out_pin;
int allow_leg;
{
    int p;
    int n;
    int has_sys;
    int has_glb;
    cp_t sys_id;
    cp_t glb_id;

    p = *pos;
    if (p >= len) return -1;
    if (cp_is_short(cp_at(cps, p), &n) && n == 1965) {
        p++;
        has_sys = 0;
        has_glb = 0;
        while (p < len) {
            if (cp_is_short(cp_at(cps, p), &n) && n == 1966) {
                p++;
                if (!has_sys && !has_glb) return -1;
                if (has_sys && has_glb && cp_cmp(&sys_id, &glb_id) > 0) return -1;
                cp_copy(out_pin, has_sys ? &sys_id : &glb_id);
                *pos = p;
                return 0;
            }
            if (cp_is_short(cp_at(cps, p), &n) && n == 641) {
                if (has_sys) return -1;
                p++;
                if (dc_ratm(cps, len, &p, 1, &sys_id) != 0) return -1;
                if (!cp_isys(&sys_id)) return -1;
                has_sys = 1;
            } else if (cp_is_short(cp_at(cps, p), &n) && n == 1967) {
                if (has_glb) return -1;
                p++;
                if (dc_ratm(cps, len, &p, 1, &glb_id) != 0) return -1;
                if (!cp_isys(&glb_id)) return -1;
                has_glb = 1;
            } else {
                return -1;
            }
        }
        return -1;
    }
    if (allow_leg && cp_is_short(cp_at(cps, p), &n) && n == 641) {
        p++;
        if (dc_ratm(cps, len, &p, 1, &sys_id) != 0) return -1;
        if (!cp_isys(&sys_id)) return -1;
        cp_copy(out_pin, &sys_id);
        *pos = p;
        return 0;
    }
    return -1;
}
