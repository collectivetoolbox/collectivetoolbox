#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#include "wasm_asm.h"
#include "wr_be.h"
#include "host.h"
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
 * host_rq.c -- Guest capability/service request dispatcher (`h_sreq`).
 *
 * Handles:
 *   - Monotonic `Dc 1938 "Resolve to pin"` (`Dc 1965..1966` and legacy `Dc 641`)
 *     scoping across all inner capabilities.
 *   - `Dc 1961 "Direct raw query of System block of global graph"` via `grp_qbyt`.
 *   - `Dc 1940 "Execute pure WASM program"` preserving embedded `DcMixed3`
 *     binary frames at `1.0x` size (`dm_uwst` / `dm_wrst`) and propagating
 *     the active `Dc 1938` pin into `wa_asmg` and child execution.
 *   - `Dc 1939 "Minimal query of system graph"` via bootstrapped active-query
 *     Wasm module (pin-keyed memoization).
 *   - `--interactive` stdin hex prompt (`c_getc()`) and `--answer-hex` fallback,
 *     structured cleanly so future host capabilities (`Dc 2616`, replay logs)
 *     plug into `h_sreq` without restructuring.
 */

extern int h_rmod();
extern int h_mlook();
extern int h_mins();
extern int wn_u32i();

/* h_iprm: prompt on stderr and read hex reply line from stdin via `c_getc()`. */
int h_iprm(req_bytes, req_len, reply_bytes)
char *req_bytes;
int req_len;
bytebuf_t *reply_bytes;
{
    char *hd;
    int i;
    int b;
    int ch;
    int hi;
    int d;
    int saw_hex;

    hd = "0123456789abcdef";
    c_eputs("[interactive] request hex: ");
    for (i = 0; i < req_len; i++) {
        b = req_bytes[i] & 0377;
        c_eputch(hd[(b >> 4) & 15]);
        c_eputch(hd[b & 15]);
    }
    c_eputs("\n[interactive] enter reply hex (or empty line for built-in): ");

    bb_clear(reply_bytes);
    hi = -1;
    saw_hex = 0;
    for (;;) {
        ch = c_getc();
        if (ch < 0 || ch == '\n') break;
        if (ch == ' ' || ch == '\t' || ch == '\r') continue;
        if (ch >= '0' && ch <= '9') d = ch - '0';
        else if (ch >= 'a' && ch <= 'f') d = 10 + (ch - 'a');
        else if (ch >= 'A' && ch <= 'F') d = 10 + (ch - 'A');
        else return -1;
        saw_hex = 1;
        if (hi < 0) {
            hi = d;
        } else {
            if (bb_push(reply_bytes, ((hi << 4) | d) & 0377) != 0) return -1;
            hi = -1;
        }
    }
    if (hi >= 0) return -1;
    return saw_hex ? 1 : 0;
}

/*
 * h_spwm: locate the end byte offset in `buf[p0..len-1]` of the Dc-WASM
 * program argument (`1927 .. 1928` or `260 262 280 .. 261`) to `Dc 1940`,
 * skipping `Dc 255`/`Dc 2239` quotes, comments, and `DcMixed3` binary frames!
 */
int h_spwm(buf, len, p0, out_mend)
char *buf;
int len;
int p0;
int *out_mend;
{
    int p;
    int sn;
    int opener;
    int closer;
    int dep;
    int ccls;
    int bdep;
    int r;
    int flen;
    cp_t c;

    p = p0;
    /* Skip any optional leading `Dc 1965..1966` or `Dc 641` pin on the Wasm doc */
    if (dt_dec1(buf, len, &p, &c) != 0) return -1;
    if (cp_is_short(&c, &sn) && sn == 1965) {
        for (;;) {
            if (dt_dec1(buf, len, &p, &c) != 0) return -1;
            if (cp_is_short(&c, &sn) && (sn == 255 || sn == 2239)) {
                if (dt_dec1(buf, len, &p, &c) != 0) return -1;
                continue;
            }
            if (cp_is_short(&c, &sn) && sn == 1966) break;
        }
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
    } else if (cp_is_short(&c, &sn) && sn == 641) {
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
        if (cp_is_short(&c, &sn) && (sn == 255 || sn == 2239)) {
            if (dt_dec1(buf, len, &p, &c) != 0) return -1;
        }
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
    }

    /* Skip leading comments before `1927` or `260` */
    while (cp_is_short(&c, &sn) &&
           (sn == 246 || sn == 247 || sn == 249 || sn == 250)) {
        ccls = (sn <= 247) ? 248 : 251;
        bdep = 1;
        while (bdep > 0) {
            if (dt_dec1(buf, len, &p, &c) != 0) return -1;
            if (cp_is_short(&c, &sn)) {
                if (sn == 255) {
                    if (dt_dec1(buf, len, &p, &c) != 0) return -1;
                } else if (ccls == 251 && (sn == 249 || sn == 250)) {
                    bdep++;
                } else if (sn == ccls) {
                    bdep--;
                }
            }
        }
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
    }

    if (!cp_is_short(&c, &sn) || (sn != 1927 && sn != 260)) return -1;
    opener = sn;
    closer = (sn == 1927) ? 1928 : 261;
    dep = 1;
    ccls = 0;
    bdep = 0;

    while (dep > 0) {
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
        if (ccls != 0) {
            if (cp_is_short(&c, &sn)) {
                if (sn == 255) {
                    if (dt_dec1(buf, len, &p, &c) != 0) return -1;
                } else if (ccls == 251 && (sn == 249 || sn == 250)) {
                    bdep++;
                } else if (sn == ccls) {
                    bdep--;
                    if (bdep <= 0) ccls = 0;
                }
            }
            continue;
        }
        if (!cp_is_short(&c, &sn)) continue;
        if (sn == 255 || sn == 2239) {
            if (dt_dec1(buf, len, &p, &c) != 0) return -1;
            continue;
        }
        if (sn == 246 || sn == 247) {
            ccls = 248;
            bdep = 1;
            continue;
        }
        if (sn == 249 || sn == 250) {
            ccls = 251;
            bdep = 1;
            continue;
        }
        if (sn == 203) {
            r = dm_rlen(buf, len, p, &flen, C_NULL, C_NULL, C_NULL, C_NULL);
            if (r < 0) return -1;
            if (r > 0) p = p + flen;
            continue;
        }
        if (sn == opener) dep++;
        else if (sn == closer) dep--;
    }

    *out_mend = p;
    return 0;
}

/* h_rpinb: parse `Dc 1965..1966` or legacy `Dc 641` pin at byte `*pos` in `buf`. */
int h_rpinb(buf, len, pos, out_pin)
char *buf;
int len;
int *pos;
cp_t *out_pin;
{
    int p;
    int sn;
    cpbuf_t pcb;
    cp_t c;
    int tp;
    int rc;

    p = *pos;
    cb_init(&pcb);
    if (dt_dec1(buf, len, &p, &c) != 0 || cb_push(&pcb, &c) != 0) {
        cb_free(&pcb);
        return -1;
    }
    if (cp_is_short(&c, &sn) && sn == 1965) {
        for (;;) {
            if (dt_dec1(buf, len, &p, &c) != 0 || cb_push(&pcb, &c) != 0) {
                cb_free(&pcb);
                return -1;
            }
            if (cp_is_short(&c, &sn) && (sn == 255 || sn == 2239)) {
                if (dt_dec1(buf, len, &p, &c) != 0 || cb_push(&pcb, &c) != 0) {
                    cb_free(&pcb);
                    return -1;
                }
                continue;
            }
            if (cp_is_short(&c, &sn) && sn == 1966) break;
        }
    } else if (cp_is_short(&c, &sn) && sn == 641) {
        if (dt_dec1(buf, len, &p, &c) != 0 || cb_push(&pcb, &c) != 0) {
            cb_free(&pcb);
            return -1;
        }
        if (cp_is_short(&c, &sn) && sn == 2239) {
            if (dt_dec1(buf, len, &p, &c) != 0 || cb_push(&pcb, &c) != 0) {
                cb_free(&pcb);
                return -1;
            }
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            if (dt_dec1(buf, len, &p, &c) != 0 || cb_push(&pcb, &c) != 0) {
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
    if (rc == 0 && tp == pcb.clen) {
        *pos = p;
        cb_free(&pcb);
        return 0;
    }
    cb_free(&pcb);
    return -1;
}

/*
 * hst_dpn: inspect leading tokens of document `buf[0..len-1]` (skipping any
 * `DcMM\0` file header, leading comments, and optional `Dc 1938`) for a
 * `Dc 1965..1966` or legacy `Dc 641` pin description. Returns `1` and writes
 * `out_pin` if found, `0` if unpinned.
 */
int hst_dpn(buf, len, out_pin)
char *buf;
int len;
cp_t *out_pin;
{
    int p;
    int tp;
    int sn;
    int ccls;
    int bdep;
    cp_t c;

    p = dm_skhd(buf, len);
    while (p < len) {
        tp = p;
        if (dt_dec1(buf, len, &tp, &c) != 0) return 0;
        if (!cp_is_short(&c, &sn) ||
            (sn != 246 && sn != 247 && sn != 249 && sn != 250)) {
            break;
        }
        p = tp;
        ccls = (sn <= 247) ? 248 : 251;
        bdep = 1;
        while (bdep > 0) {
            if (dt_dec1(buf, len, &p, &c) != 0) return 0;
            if (cp_is_short(&c, &sn)) {
                if (sn == 255) {
                    if (dt_dec1(buf, len, &p, &c) != 0) return 0;
                } else if (ccls == 251 && (sn == 249 || sn == 250)) {
                    bdep++;
                } else if (sn == ccls) {
                    bdep--;
                }
            }
        }
    }
    tp = p;
    if (tp < len && dt_dec1(buf, len, &tp, &c) == 0 &&
        cp_is_short(&c, &sn) && sn == 1938) {
        p = tp;
    }
    if (p < len && h_rpinb(buf, len, &p, out_pin) == 0) {
        return 1;
    }
    return 0;
}

/*
 * h_sreq: dispatch a `DcMixed3` / `DcTF` capability request yielded by a guest
 * module and write the `DcMixed3` / `DcTF` reply into `reply_bytes`.
 */
int h_sreq(h, req_bytes, req_len, reply_bytes)
dc_host_t *h;
char *req_bytes;
int req_len;
bytebuf_t *reply_bytes;
{
    int p;
    int p_verb;
    int sn;
    int mend;
    int sp;
    int shyld;
    int mrc;
    int irc;
    int has_rpin;
    int saved_hp;
    cp_t saved_pin;
    cp_t rpin;
    cp_t eff_pin;
    cp_t wm_cp;
    cp_t c;
    int has_eff;
    char sdend4[4];
    char pkey[17];
    cpbuf_t sub_wsrc;
    bytebuf_t sub_wasm;
    bytebuf_t sib;
    bytebuf_t sob;
    bytebuf_t qreq;

    bb_clear(reply_bytes);
    if (h->h_verb) c_eputs("[req]\n");

    if (h->h_inter) {
        irc = h_iprm(req_bytes, req_len, reply_bytes);
        if (irc < 0) return -1;
        if (irc > 0) return 0;
    }

    p = dm_skhd(req_bytes, req_len);
    if (p >= req_len || dt_dec1(req_bytes, req_len, &p, &c) != 0) {
        return dc_werr("Malformed capability request", reply_bytes);
    }
    if (cp_is_short(&c, &sn) && sn == 552) {
        c_eputs("host error: guest emitted error frame as capability request\n");
        return -1;
    }

    has_rpin = 0;
    if (cp_is_short(&c, &sn) && sn == 1938) {
        if (h_rpinb(req_bytes, req_len, &p, &rpin) != 0) {
            return dc_werr("Invalid Dc 1938 pin_description", reply_bytes);
        }
        grp_gwm(h->h_grp, &wm_cp);
        if (!cp_is_zero(&wm_cp) && cp_cmp(&rpin, &wm_cp) > 0) {
            return dc_werr("Dc 1938 pin exceeds active System graph snapshot",
                           reply_bytes);
        }
        if (h->h_hpin && cp_cmp(&rpin, &h->h_pin) > 0) {
            return dc_werr("Dc 1938 pin violates outer monotonic pin bound",
                           reply_bytes);
        }
        has_rpin = 1;
        p_verb = p;
        if (p >= req_len || dt_dec1(req_bytes, req_len, &p, &c) != 0) {
            return dc_werr("Empty request after Dc 1938 pin", reply_bytes);
        }
    } else {
        p_verb = dm_skhd(req_bytes, req_len);
    }

    has_eff = (has_rpin || h->h_hpin) ? 1 : 0;
    if (has_rpin) cp_copy(&eff_pin, &rpin);
    else if (h->h_hpin) cp_copy(&eff_pin, &h->h_pin);
    else cp_zero(&eff_pin);

    /* 1. Dc 1961: Direct raw query of System block of global graph */
    if (cp_is_short(&c, &sn) && sn == 1961) {
        if (has_rpin || !h->h_hpin) {
            return grp_qbyt(h->h_grp, req_bytes, req_len, reply_bytes);
        }
        /* Outer session is pinned but inner 1961 omitted 1938: prepend pin! */
        bb_init(&qreq);
        cp_short(1938, &c); dt_enc1(&c, &qreq);
        cp_short(1965, &c); dt_enc1(&c, &qreq);
        cp_short(641, &c);  dt_enc1(&c, &qreq);
        dt_enc1(&eff_pin, &qreq);
        cp_short(1966, &c); dt_enc1(&c, &qreq);
        bb_app(&qreq, req_bytes + p_verb, req_len - p_verb);
        irc = grp_qbyt(h->h_grp, qreq.data, qreq.len, reply_bytes);
        bb_free(&qreq);
        return irc;
    }

    /* 2. Dc 1940: Execute pure WASM program (preserving DcMixed3 binary frames!) */
    if (cp_is_short(&c, &sn) && sn == 1940) {
        if (h->h_depth >= h->h_mdep) {
            return dc_werr("Dc 1940 max nesting depth exceeded", reply_bytes);
        }
        if (h_spwm(req_bytes, req_len, p, &mend) != 0) {
            return dc_werr("Invalid wasm_program operand in Dc 1940",
                           reply_bytes);
        }
        bb_init(&sib);
        sp = mend;
        if (dm_uwst(req_bytes, req_len, &sp, &sib) != 0 || sp != req_len) {
            bb_free(&sib);
            return dc_werr("Invalid [string] input operand in Dc 1940",
                           reply_bytes);
        }

        cb_init(&sub_wsrc);
        bb_init(&sub_wasm);
        shyld = 0;
        wn_u32i(sdend4, 32, 4);
        if (dm_deca(req_bytes + p, mend - p, &sub_wsrc) != 0 ||
            wa_asmg(h->h_grp, has_eff ? &eff_pin : C_NULL,
                    sub_wsrc.cdata, sub_wsrc.clen,
                    &sub_wasm, &shyld, sdend4, h->h_verb) != 0) {
            cb_free(&sub_wsrc);
            bb_free(&sub_wasm);
            bb_free(&sib);
            return dc_werr("Failed to assemble Dc 1940 wasm_program",
                           reply_bytes);
        }
        cb_free(&sub_wsrc);

        bb_init(&sob);
        mrc = 0;
        if (!h->h_inter) {
            mrc = h_mlook(h, 2, sub_wasm.data, sub_wasm.len,
                          sib.data, sib.len, &sob);
        }
        if (mrc == 0) {
            saved_hp = h->h_hpin;
            cp_copy(&saved_pin, &h->h_pin);
            if (has_eff) {
                h->h_hpin = 1;
                cp_copy(&h->h_pin, &eff_pin);
            }
            irc = hst_rwb(h, "1940-sub", sub_wasm.data, sub_wasm.len,
                          sdend4, sib.data, sib.len, &sob);
            h->h_hpin = saved_hp;
            cp_copy(&h->h_pin, &saved_pin);
            if (irc != 0) {
                bb_free(&sob);
                bb_free(&sub_wasm);
                bb_free(&sib);
                return dc_werr("Guest module trapped in Dc 1940", reply_bytes);
            }
            if (!h->h_inter) {
                h_mins(h, 2, sub_wasm.data, sub_wasm.len,
                       sib.data, sib.len, sob.data, sob.len);
            }
        } else if (mrc < 0) {
            bb_free(&sob);
            bb_free(&sub_wasm);
            bb_free(&sib);
            return -1;
        }

        irc = dm_wrst(sob.data, sob.len, reply_bytes);
        bb_free(&sob);
        bb_free(&sub_wasm);
        bb_free(&sib);
        return irc;
    }

    /* 3. Dc 1939: Minimal query of system graph */
    if (cp_is_short(&c, &sn) && sn == 1939) {
        if (h->h_noaq) {
            return dc_werr("Dc 1939 disabled by --no-active-query", reply_bytes);
        }
        if (hst_eaq(h) != 0) {
            return dc_werr("Failed to bootstrap Dc 1939 active query",
                           reply_bytes);
        }
        pkey[0] = has_eff ? 1 : 0;
        for (sp = 0; sp < 16; sp++) pkey[1 + sp] = eff_pin.b[sp];

        mrc = 0;
        if (!h->h_inter) {
            mrc = h_mlook(h, 1, req_bytes, req_len, pkey, 17, reply_bytes);
        }
        if (mrc == 1) return 0;
        if (mrc < 0) return -1;

        saved_hp = h->h_hpin;
        cp_copy(&saved_pin, &h->h_pin);
        if (has_eff) {
            h->h_hpin = 1;
            cp_copy(&h->h_pin, &eff_pin);
        }
        if (has_eff && !has_rpin) {
            bb_init(&qreq);
            cp_short(1938, &c); dt_enc1(&c, &qreq);
            cp_short(1965, &c); dt_enc1(&c, &qreq);
            cp_short(641, &c);  dt_enc1(&c, &qreq);
            dt_enc1(&eff_pin, &qreq);
            cp_short(1966, &c); dt_enc1(&c, &qreq);
            bb_app(&qreq, req_bytes + p_verb, req_len - p_verb);
            irc = h_rmod(h, "1939-query", h->h_aqmod, h->h_aqdn4,
                         qreq.data, qreq.len, reply_bytes);
            bb_free(&qreq);
        } else {
            irc = h_rmod(h, "1939-query", h->h_aqmod, h->h_aqdn4,
                         req_bytes, req_len, reply_bytes);
        }
        h->h_hpin = saved_hp;
        cp_copy(&h->h_pin, &saved_pin);

        if (irc == 0 && !h->h_inter) {
            h_mins(h, 1, req_bytes, req_len, pkey, 17,
                   reply_bytes->data, reply_bytes->len);
        }
        return irc;
    }

    /* 4. Custom / future host capability hook (e.g. Dc 2616): --answer-hex */
    if (h->h_hasda) {
        return bb_app(reply_bytes, h->h_dans.data, h->h_dans.len);
    }
    return dc_werr("Unsupported host capability in mini host", reply_bytes);
}
