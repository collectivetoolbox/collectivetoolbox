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
 * p_sup2.c -- `dc-exec` 16-bit Research UNIX V4/V5 multi-pass supervisor
 * Part 2: `dc-asm` / `dc-wrun` capability driver, `Dc 1939` bootstrap, & CLI.
 */

/* ps_rasm: invoke `dc-asm <dcs_f> <wsm_f> <met_f> <verb>`. */
int ps_rasm(sp, dcs_f, wsm_f, met_f)
ps_sup_t *sp;
char *dcs_f;
char *wsm_f;
char *met_f;
{
    char *av[6];
    av[1] = dcs_f;
    av[2] = wsm_f;
    av[3] = met_f;
    av[4] = sp->sp_verb ? "1" : "0";
    av[5] = C_NULL;
    return ps_run(sp, "dc-asm", av);
}

/* ps_rwsm: drive `dc-wrun` at recursion depth `dep` across capability yields. */
int ps_rwsm(sp, dep, wsm_f, met_f, in_f, out_f, has_pin, pin)
ps_sup_t *sp;
int dep;
char *wsm_f;
char *met_f;
char *in_f;
char *out_f;
int has_pin;
cp_t *pin;
{
    C_FILE *c_open();
    int ps_sreq();
    char pin_f[128];
    char mod_f[128];
    char st_f[128];
    char req_f[128];
    char rep_f[128];
    char stp_f[128];
    char b8[8];
    char *av[14];
    C_FILE *fp;
    int saved_hp;
    cp_t saved_pin;
    int wrc;
    char *mstr;

    if (dep >= sp->sp_mdep) {
        c_eputs("dc-exec: max execution depth exceeded\n");
        return -1;
    }

    ps_dpth(sp->sp_wdir, dep, "pin", pin_f);
    ps_dpth(sp->sp_wdir, dep, "md",  mod_f);
    ps_dpth(sp->sp_wdir, dep, "st",  st_f);
    ps_dpth(sp->sp_wdir, dep, "req", req_f);
    ps_dpth(sp->sp_wdir, dep, "rep", rep_f);
    ps_dpth(sp->sp_wdir, dep, "stp", stp_f);

    fp = c_open(pin_f, "wb");
    if (!fp || c_write(fp, has_pin ? pin->b : sp->sp_wm.b, 16) != 16) {
        if (fp) c_close(fp);
        return -1;
    }
    c_close(fp);

    wn_zero(b8, 4);
    wn_copy(b8 + 4, sp->sp_mst4, 4);
    fp = c_open(stp_f, "wb");
    if (!fp || c_write(fp, b8, 8) != 8) {
        if (fp) c_close(fp);
        c_unl(pin_f);
        return -1;
    }
    c_close(fp);

    saved_hp = sp->sp_hpin;
    cp_copy(&saved_pin, &sp->sp_pin);
    sp->sp_hpin = has_pin;
    if (has_pin) cp_copy(&sp->sp_pin, pin);

    av[1] = "init";
    av[2] = sp->sp_wdir;
    av[3] = sp->sp_rstr;
    av[4] = wsm_f;
    av[5] = met_f;
    av[6] = in_f;
    av[7] = pin_f;
    av[8] = mod_f;
    av[9] = st_f;
    av[10] = out_f;
    av[11] = C_NULL;
    if (ps_run(sp, "dc-wini", av) != 0) {
        wrc = 1;
    } else {
        for (;;) {
            av[1] = sp->sp_wdir;
            av[2] = sp->sp_rstr;
            av[3] = mod_f;
            av[4] = st_f;
            av[5] = req_f;
            av[6] = out_f;
            av[7] = stp_f;
            av[8] = C_NULL;
            wrc = ps_run(sp, "dc-wrun", av);
            if (wrc == 4) {
                av[1] = sp->sp_wdir;
                av[2] = sp->sp_rstr;
                av[3] = mod_f;
                av[4] = st_f;
                av[5] = C_NULL;
                if (ps_run(sp, "dc-wxop", av) != 0) {
                    wrc = 1;
                    break;
                }
                continue;
            }
            if (wrc == 2 || wrc == 3) {
                if (ps_sreq(sp, dep, req_f, rep_f) != 0) {
                    wrc = 1;
                    break;
                }
                mstr = (wrc == 2) ? "2" : "3";
                av[1] = "prep";
                av[2] = sp->sp_wdir;
                av[3] = sp->sp_rstr;
                av[4] = mod_f;
                av[5] = st_f;
                av[6] = met_f;
                av[7] = rep_f;
                av[8] = stp_f;
                av[9] = mstr;
                av[10] = C_NULL;
                if (ps_run(sp, "dc-wini", av) != 0) {
                    wrc = 1;
                    break;
                }
                continue;
            }
            break;
        }
    }

    av[1] = "drop";
    av[2] = sp->sp_wdir;
    av[3] = sp->sp_rstr;
    av[4] = mod_f;
    av[5] = st_f;
    av[6] = C_NULL;
    ps_run(sp, "dc-wini", av);

    sp->sp_hpin = saved_hp;
    cp_copy(&sp->sp_pin, &saved_pin);

    c_unl(pin_f);
    c_unl(req_f);
    c_unl(rep_f);
    c_unl(stp_f);
    return (wrc == 0) ? 0 : -1;
}

/* ps_bwrp: write 26-token StageL wrapper module for `fmt_num` to `path`. */
int ps_bwrp(fmt_num, path)
int fmt_num;
char *path;
{
    C_FILE *c_open();
    ps_wbuf_t wb;
    char *s_step;
    char *s_inp;
    int i;
    cp_t t;

    wb.wb_fp = c_open(path, "wb");
    wb.wb_len = 0;
    if (!wb.wb_fp) return -1;
    s_step = "step";
    s_inp = "input";
    cp_short(2192, &t); ps_wcp(&wb, &t); cp_short(316, &t);  ps_wcp(&wb, &t);
    cp_short(2203, &t); ps_wcp(&wb, &t); cp_short(518, &t);  ps_wcp(&wb, &t);
    cp_short(316, &t);  ps_wcp(&wb, &t); cp_short(2576, &t); ps_wcp(&wb, &t);
    cp_fmt(203, &t);    ps_wcp(&wb, &t); cp_short(270, &t);  ps_wcp(&wb, &t);
    for (i = 0; s_step[i]; i++) { cp_from_int(s_step[i] & 0377, &t); ps_wcp(&wb, &t); }
    cp_short(271, &t);  ps_wcp(&wb, &t); cp_short(2205, &t); ps_wcp(&wb, &t);
    cp_short(2576, &t); ps_wcp(&wb, &t); cp_fmt(203, &t);    ps_wcp(&wb, &t);
    cp_short(270, &t);  ps_wcp(&wb, &t);
    for (i = 0; s_inp[i]; i++) { cp_from_int(s_inp[i] & 0377, &t); ps_wcp(&wb, &t); }
    cp_short(271, &t);  ps_wcp(&wb, &t); cp_short(2211, &t); ps_wcp(&wb, &t);
    cp_fmt(fmt_num, &t); ps_wcp(&wb, &t);
    cp_short(2202, &t); ps_wcp(&wb, &t); cp_short(316, &t);  ps_wcp(&wb, &t);
    cp_short(270, &t);  ps_wcp(&wb, &t);
    for (i = 0; s_inp[i]; i++) { cp_from_int(s_inp[i] & 0377, &t); ps_wcp(&wb, &t); }
    cp_short(271, &t);  ps_wcp(&wb, &t); cp_short(2212, &t); ps_wcp(&wb, &t);
    cp_short(2204, &t); ps_wcp(&wb, &t); cp_short(2193, &t); ps_wcp(&wb, &t);
    if (ps_wfls(&wb) != 0) { c_close(wb.wb_fp); return -1; }
    c_close(wb.wb_fp);
    return 0;
}

/* ps_eaq: lazily bootstrap `Dc 1939` active-query `.wasm` (`aq.wsm` + `aq.met`). */
int ps_eaq(sp, dep)
ps_sup_t *sp;
int dep;
{
    C_FILE *c_open();
    char bw_f[128];
    char bm_f[128];
    char cw_f[128];
    char cm_f[128];
    char s0w_f[128];
    char s0m_f[128];
    char s1w_f[128];
    char s1m_f[128];
    char aqw_f[128];
    char aqm_f[128];
    char t1_f[128];
    char t2_f[128];
    char t3_f[128];
    char *av[9];
    ps_wbuf_t wb;
    cp_t t;
    int rc;

    if (sp->sp_aqok) return 0;
    if (sp->sp_aqbd) return -1;
    sp->sp_aqbd = 1;

    ps_mkpt(sp->sp_wdir, "b0.wsm", bw_f);
    ps_mkpt(sp->sp_wdir, "b0.met", bm_f);
    ps_mkpt(sp->sp_wdir, "c0.wsm", cw_f);
    ps_mkpt(sp->sp_wdir, "c0.met", cm_f);
    ps_mkpt(sp->sp_wdir, "s0.wsm", s0w_f);
    ps_mkpt(sp->sp_wdir, "s0.met", s0m_f);
    ps_mkpt(sp->sp_wdir, "s1.wsm", s1w_f);
    ps_mkpt(sp->sp_wdir, "s1.met", s1m_f);
    ps_mkpt(sp->sp_wdir, "aq.wsm", aqw_f);
    ps_mkpt(sp->sp_wdir, "aq.met", aqm_f);
    ps_mkpt(sp->sp_wdir, "aq.t1",  t1_f);
    ps_mkpt(sp->sp_wdir, "aq.t2",  t2_f);
    ps_mkpt(sp->sp_wdir, "aq.t3",  t3_f);

    rc = -1;
    /* 1. Assemble Stage 0 `f1683` and `f1680` */
    av[1] = "rsrc"; av[2] = sp->sp_wdir; av[3] = sp->sp_rstr;
    av[4] = "f1683"; av[5] = "-"; av[6] = t1_f; av[7] = C_NULL;
    if (ps_run(sp, "dc-xwm", av) != 0 ||
        ps_rasm(sp, t1_f, bw_f, bm_f) != 0) goto done;

    av[4] = "f1680"; av[6] = t1_f;
    if (ps_run(sp, "dc-xwm", av) != 0 ||
        ps_rasm(sp, t1_f, cw_f, cm_f) != 0) goto done;

    /* 2. Compile Stage 1 `f1684` (`s0.wsm`) and `f1681` (`s1.wsm`) */
    if (ps_bwrp(1684, t1_f) != 0 ||
        ps_rwsm(sp, dep + 1, bw_f, bm_f, t1_f, t2_f, 0, C_NULL) != 0 ||
        ps_rwsm(sp, dep + 1, cw_f, cm_f, t2_f, t3_f, 0, C_NULL) != 0) goto done;
    av[1] = "xws"; av[2] = sp->sp_wdir; av[3] = sp->sp_rstr;
    av[4] = t3_f; av[5] = "-"; av[6] = t1_f; av[7] = C_NULL;
    if (ps_run(sp, "dc-xwm", av) != 0 ||
        ps_rasm(sp, t1_f, s0w_f, s0m_f) != 0) goto done;

    if (ps_bwrp(1681, t1_f) != 0) goto done;
    if (ps_rwsm(sp, dep + 1, bw_f, bm_f, t1_f, t2_f, 0, C_NULL) != 0) goto done;
    if (ps_rwsm(sp, dep + 1, cw_f, cm_f, t2_f, t3_f, 0, C_NULL) != 0) goto done;
    av[1] = "xws"; av[4] = t3_f; av[6] = t1_f;
    if (ps_run(sp, "dc-xwm", av) != 0) goto done;
    if (ps_rasm(sp, t1_f, s1w_f, s1m_f) != 0) goto done;

    /* 3. Compile `Dc 264 Dc 1939` through `f1684 -> f1681 -> f1683 -> f1680` */
    wb.wb_fp = c_open(t1_f, "wb");
    wb.wb_len = 0;
    if (!wb.wb_fp) goto done;
    cp_short(264, &t);  ps_wcp(&wb, &t);
    cp_short(1939, &t); ps_wcp(&wb, &t);
    ps_wfls(&wb);
    c_close(wb.wb_fp);

    if (ps_rwsm(sp, dep + 1, s0w_f, s0m_f, t1_f, t2_f, 0, C_NULL) != 0) goto done;
    if (ps_rwsm(sp, dep + 1, s1w_f, s1m_f, t2_f, t1_f, 0, C_NULL) != 0) goto done;
    if (ps_rwsm(sp, dep + 1, bw_f,  bm_f,  t1_f, t2_f, 0, C_NULL) != 0) goto done;
    if (ps_rwsm(sp, dep + 1, cw_f,  cm_f,  t2_f, t3_f, 0, C_NULL) != 0) goto done;

    av[1] = "xws"; av[4] = t3_f; av[6] = t1_f;
    if (ps_run(sp, "dc-xwm", av) != 0 ||
        ps_rasm(sp, t1_f, aqw_f, aqm_f) != 0) goto done;

    sp->sp_aqok = 1;
    rc = 0;

done:
    c_unl(bw_f);  c_unl(bm_f);
    c_unl(cw_f);  c_unl(cm_f);
    c_unl(s0w_f); c_unl(s0m_f);
    c_unl(s1w_f); c_unl(s1m_f);
    c_unl(t1_f);  c_unl(t2_f); c_unl(t3_f);
    sp->sp_aqbd = 0;
    return rc;
}

/* ps_prpn: prepend `1938 1965 641 <pin> 1966` + remaining bytes of `fs` to `dst_f`. */
int ps_prpn(pin, first_raw, first_rl, fs, dst_f)
cp_t *pin;
char *first_raw;
int first_rl;
ps_fstm_t *fs;
char *dst_f;
{
    C_FILE *c_open();
    ps_wbuf_t wb;
    cp_t t;
    int av;

    wb.wb_fp = c_open(dst_f, "wb");
    wb.wb_len = 0;
    if (!wb.wb_fp) return -1;
    cp_short(1938, &t); if (ps_wcp(&wb, &t) != 0) goto err;
    cp_short(1965, &t); if (ps_wcp(&wb, &t) != 0) goto err;
    cp_short(641, &t);  if (ps_wcp(&wb, &t) != 0) goto err;
    if (ps_wcp(&wb, pin) != 0) goto err;
    cp_short(1966, &t); if (ps_wcp(&wb, &t) != 0) goto err;
    if (first_rl > 0 && ps_wapp(&wb, first_raw, first_rl) != 0) goto err;
    while ((av = ps_ffil(fs, 256)) > 0) {
        if (ps_wapp(&wb, fs->fs_buf + fs->fs_pos, av) != 0) goto err;
        fs->fs_pos = fs->fs_pos + av;
    }
    if (ps_wfls(&wb) != 0) goto err;
    c_close(wb.wb_fp);
    return 0;
err:
    c_close(wb.wb_fp);
    return -1;
}

/* ps_sreq: handle one guest capability request file `req_f` -> `rep_f`. */
int ps_sreq(sp, dep, req_f, rep_f)
ps_sup_t *sp;
int dep;
char *req_f;
char *rep_f;
{
    C_FILE *c_open();
    C_FILE *fp;
    ps_fstm_t fs;
    cp_t c;
    cp_t pc;
    cp_t rpin;
    cp_t eff_pin;
    char vraw[24];
    int vrl;
    int sn;
    int has_rpin;
    int has_eff;
    int irc;
    char sub_f[128];
    char c_dcs[128];
    char c_wsm[128];
    char c_met[128];
    char c_in[128];
    char c_out[128];
    char c_epn[128];
    char aqw_f[128];
    char aqm_f[128];
    char *av[9];

    if (sp->sp_verb) c_eputs("[req]\n");
    if (sp->sp_intr) {
        irc = ps_iprm(req_f, rep_f);
        if (irc < 0) return -1;
        if (irc > 0) return 0;
    }

    fp = c_open(req_f, "rb");
    if (!fp) return -1;
    ps_fini(&fs, fp);
    if (ps_ffil(&fs, 21) >= 21 && dm_skhd(fs.fs_buf, fs.fs_len) == 21) {
        fs.fs_pos = 21;
    }
    if (ps_fdec(&fs, &c, vraw, &vrl) != 1) {
        c_close(fp);
        return ps_werr("Malformed capability request", rep_f);
    }
    if (cp_is_short(&c, &sn) && sn == 552) {
        c_close(fp);
        c_eputs("dc-exec: guest emitted error frame as capability request\n");
        return -1;
    }

    has_rpin = 0;
    if (cp_is_short(&c, &sn) && sn == 1938) {
        if (ps_fdec(&fs, &pc, C_NULL, C_NULL) != 1 ||
            ps_frpn(&fs, &pc, &rpin) != 0) {
            c_close(fp);
            return ps_werr("Invalid Dc 1938 pin_description", rep_f);
        }
        if (!cp_is_zero(&sp->sp_wm) && cp_cmp(&rpin, &sp->sp_wm) > 0) {
            c_close(fp);
            return ps_werr("Dc 1938 pin exceeds active System graph snapshot",
                           rep_f);
        }
        if (sp->sp_hpin && cp_cmp(&rpin, &sp->sp_pin) > 0) {
            c_close(fp);
            return ps_werr("Dc 1938 pin violates outer monotonic pin bound",
                           rep_f);
        }
        has_rpin = 1;
        if (ps_fdec(&fs, &c, vraw, &vrl) != 1) {
            c_close(fp);
            return ps_werr("Empty request after Dc 1938 pin", rep_f);
        }
    }

    has_eff = (has_rpin || sp->sp_hpin) ? 1 : 0;
    if (has_rpin) cp_copy(&eff_pin, &rpin);
    else if (sp->sp_hpin) cp_copy(&eff_pin, &sp->sp_pin);
    else cp_zero(&eff_pin);

    ps_dpth(sp->sp_wdir, dep, "sub", sub_f);

    /* 1. Dc 1961: Direct raw query of System block of global graph */
    if (cp_is_short(&c, &sn) && sn == 1961) {
        if (has_eff && !has_rpin) {
            if (ps_prpn(&eff_pin, vraw, vrl, &fs, sub_f) != 0) {
                c_close(fp);
                return -1;
            }
            c_close(fp);
            av[1] = "qry"; av[2] = sp->sp_wdir; av[3] = sp->sp_rstr;
            av[4] = sub_f; av[5] = rep_f; av[6] = C_NULL;
            irc = ps_run(sp, "dc-qry", av);
            c_unl(sub_f);
            return irc;
        }
        c_close(fp);
        av[1] = "qry"; av[2] = sp->sp_wdir; av[3] = sp->sp_rstr;
        av[4] = req_f; av[5] = rep_f; av[6] = C_NULL;
        return ps_run(sp, "dc-qry", av);
    }

    /* 2. Dc 1940: Execute pure WASM program */
    if (cp_is_short(&c, &sn) && sn == 1940) {
        if (dep + 1 >= sp->sp_mdep) {
            c_close(fp);
            return ps_werr("Dc 1940 max nesting depth exceeded", rep_f);
        }
        ps_dpth(sp->sp_wdir, dep + 1, "dcs", c_dcs);
        ps_dpth(sp->sp_wdir, dep + 1, "wsm", c_wsm);
        ps_dpth(sp->sp_wdir, dep + 1, "met", c_met);
        ps_dpth(sp->sp_wdir, dep + 1, "in",  c_in);
        ps_dpth(sp->sp_wdir, dep + 1, "out", c_out);
        ps_dpth(sp->sp_wdir, dep + 1, "epn", c_epn);

        if (ps_cpwm(&fs, sub_f) != 0) {
            c_close(fp);
            c_unl(sub_f);
            return ps_werr("Invalid wasm_program operand in Dc 1940", rep_f);
        }
        if (ps_uwfl(&fs, c_in) != 0) {
            c_close(fp);
            c_unl(sub_f);
            c_unl(c_in);
            return ps_werr("Invalid [string] input operand in Dc 1940", rep_f);
        }
        c_close(fp);

        if (has_eff) {
            fp = c_open(c_epn, "wb");
            if (!fp || c_write(fp, eff_pin.b, 16) != 16) {
                if (fp) c_close(fp);
                c_unl(sub_f); c_unl(c_in); c_unl(c_epn);
                return -1;
            }
            c_close(fp);
        }
        av[1] = "xws"; av[2] = sp->sp_wdir; av[3] = sp->sp_rstr;
        av[4] = sub_f; av[5] = has_eff ? c_epn : "-"; av[6] = c_dcs;
        av[7] = C_NULL;
        irc = ps_run(sp, "dc-xwm", av);
        c_unl(sub_f);
        if (has_eff) c_unl(c_epn);
        if (irc != 0 || ps_rasm(sp, c_dcs, c_wsm, c_met) != 0) {
            c_unl(c_dcs); c_unl(c_wsm); c_unl(c_met); c_unl(c_in);
            return ps_werr("Failed to assemble Dc 1940 wasm_program", rep_f);
        }
        c_unl(c_dcs);

        irc = ps_rwsm(sp, dep + 1, c_wsm, c_met, c_in, c_out,
                      has_eff, &eff_pin);
        c_unl(c_wsm); c_unl(c_met); c_unl(c_in);
        if (irc != 0) {
            c_unl(c_out);
            return ps_werr("Guest module trapped in Dc 1940", rep_f);
        }
        irc = ps_wrfl(c_out, rep_f);
        c_unl(c_out);
        return irc;
    }

    /* 3. Dc 1939: Minimal query of system graph */
    if (cp_is_short(&c, &sn) && sn == 1939) {
        if (sp->sp_noaq) {
            c_close(fp);
            return ps_werr("Dc 1939 disabled by --no-active-query", rep_f);
        }
        if (has_eff && !has_rpin) {
            if (ps_prpn(&eff_pin, vraw, vrl, &fs, sub_f) != 0) {
                c_close(fp);
                return -1;
            }
            c_close(fp);
        } else {
            c_close(fp);
        }
        if (ps_eaq(sp, dep) != 0) {
            if (has_eff && !has_rpin) c_unl(sub_f);
            return ps_werr("Failed to bootstrap Dc 1939 active query", rep_f);
        }
        ps_mkpt(sp->sp_wdir, "aq.wsm", aqw_f);
        ps_mkpt(sp->sp_wdir, "aq.met", aqm_f);
        irc = ps_rwsm(sp, dep + 1, aqw_f, aqm_f,
                      (has_eff && !has_rpin) ? sub_f : req_f,
                      rep_f, has_eff, &eff_pin);
        if (has_eff && !has_rpin) c_unl(sub_f);
        return irc;
    }

    c_close(fp);
    if (sp->sp_hda) {
        fp = c_open(rep_f, "wb");
        if (!fp) return -1;
        if (sp->sp_dans.len > 0 &&
            c_write(fp, sp->sp_dans.data, sp->sp_dans.len) != sp->sp_dans.len) {
            c_close(fp);
            return -1;
        }
        c_close(fp);
        return 0;
    }
    return ps_werr("Unsupported host capability in mini host", rep_f);
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    char *c_mset();
    ps_sup_t sp;
    char *bundles[16];
    int nbnd;
    char *plists[8];
    int nplst;
    char *doc_hex;
    char *doc_file;
    char *doc_node;
    char *in_text;
    char *in_hex;
    char *ans_hex;
    char *mstp_str;
    int hex_out;
    int i;
    int k;
    int nr;
    int rc;
    int sn;
    int has_dpn;
    cp_t dpin;
    cp_t c0;
    char *av[36];
    int ai;
    char wm_f[128];
    char doc_f[128];
    char din_f[128];
    char kdcs_f[128];
    char kwsm_f[128];
    char kmet_f[128];
    char kout_f[128];
    char ddcs_f[128];
    char dwsm_f[128];
    char dmet_f[128];
    char dout_f[128];
    char dpn_f[128];
    char aqw_f[128];
    char aqm_f[128];
    char idx_f[128];
    char buf[256];
    bytebuf_t tmp;
    C_FILE *fp;
    ps_fstm_t fs;
    char *hd;

    c_mset(&sp, 0, sizeof sp);
    ps_bdir(argv[0], sp.sp_bdir);
    sp.sp_wdir = ".";
    sp.sp_rstr = "0";
    sp.sp_mdep = 16;
    sp.sp_mst4[0] = 0240;
    sp.sp_mst4[1] = 0206;
    sp.sp_mst4[2] = 1;
    sp.sp_mst4[3] = 0;
    bb_init(&sp.sp_dans);

    nbnd = 0;
    nplst = 0;
    doc_hex = C_NULL;
    doc_file = C_NULL;
    doc_node = C_NULL;
    in_text = C_NULL;
    in_hex = C_NULL;
    ans_hex = C_NULL;
    mstp_str = C_NULL;
    hex_out = 0;

    for (i = 1; i < argc; i++) {
        if (c_scmp(argv[i], "--bundle") == 0 && i + 1 < argc) {
            if (nbnd < 16) bundles[nbnd++] = argv[++i];
        } else if (c_scmp(argv[i], "--part-list") == 0 && i + 1 < argc) {
            if (nplst < 8) plists[nplst++] = argv[++i];
        } else if (c_scmp(argv[i], "--work-dir") == 0 && i + 1 < argc) {
            sp.sp_wdir = argv[++i];
        } else if (c_scmp(argv[i], "--ram-kb") == 0 && i + 1 < argc) {
            sp.sp_rstr = argv[++i];
        } else if (c_scmp(argv[i], "--doc-hex") == 0 && i + 1 < argc) {
            doc_hex = argv[++i];
        } else if (c_scmp(argv[i], "--doc-file") == 0 && i + 1 < argc) {
            doc_file = argv[++i];
        } else if (c_scmp(argv[i], "--doc-node") == 0 && i + 1 < argc) {
            doc_node = argv[++i];
        } else if (c_scmp(argv[i], "--input") == 0 && i + 1 < argc) {
            in_text = argv[++i];
        } else if (c_scmp(argv[i], "--input-hex") == 0 && i + 1 < argc) {
            in_hex = argv[++i];
        } else if (c_scmp(argv[i], "--answer-hex") == 0 && i + 1 < argc) {
            ans_hex = argv[++i];
        } else if (c_scmp(argv[i], "--interactive") == 0) {
            sp.sp_intr = 1;
        } else if (c_scmp(argv[i], "--no-active-query") == 0) {
            sp.sp_noaq = 1;
        } else if (c_scmp(argv[i], "--max-steps") == 0 && i + 1 < argc) {
            mstp_str = argv[++i];
        } else if (c_scmp(argv[i], "-v") == 0 ||
                   c_scmp(argv[i], "--trace") == 0) {
            sp.sp_verb = 1;
        } else if (c_scmp(argv[i], "--hex") == 0) {
            hex_out = 1;
        } else if (c_scmp(argv[i], "--dump-kernel") == 0 && i + 1 < argc) {
            sp.sp_dkrn = argv[++i];
        } else if (c_scmp(argv[i], "--dump-doc") == 0 && i + 1 < argc) {
            sp.sp_ddoc = argv[++i];
        } else {
            c_eputs("usage: dc-exec [--bundle <f>|--part-list <f>] [--work-dir <d>] --doc-*\n");
            bb_free(&sp.sp_dans);
            return c_exit(1);
        }
    }

    if ((nbnd == 0 && nplst == 0) || (!doc_hex && !doc_file && !doc_node)) {
        c_eputs("usage: dc-exec [--bundle <f>|--part-list <f>] --doc-*\n");
        bb_free(&sp.sp_dans);
        return c_exit(1);
    }
    if (mstp_str && ps_pu32(mstp_str, sp.sp_mst4) != 0) {
        c_eputs("dc-exec: invalid --max-steps\n");
        bb_free(&sp.sp_dans);
        return c_exit(1);
    }
    if (ans_hex) {
        if (ps_phex(ans_hex, &sp.sp_dans) != 0) {
            bb_free(&sp.sp_dans);
            return c_exit(1);
        }
        sp.sp_hda = 1;
    }

    /* 1. Build persistent disk graph index via `dc-idx init` + `dc-idx wm`. */
    ai = 1;
    av[ai++] = "init";
    av[ai++] = sp.sp_wdir;
    av[ai++] = sp.sp_rstr;
    av[ai++] = sp.sp_verb ? "1" : "0";
    for (i = 0; i < nbnd; i++) av[ai++] = bundles[i];
    for (i = 0; i < nplst; i++) {
        av[ai++] = "-l";
        av[ai++] = plists[i];
    }
    av[ai] = C_NULL;
    if (ps_run(&sp, "dc-idx", av) != 0) {
        c_eputs("dc-exec: graph index failed\n");
        bb_free(&sp.sp_dans);
        return c_exit(1);
    }

    ps_mkpt(sp.sp_wdir, "wm.pin",  wm_f);
    ps_mkpt(sp.sp_wdir, "doc.in",  doc_f);
    ps_mkpt(sp.sp_wdir, "prg.in",  din_f);
    ps_mkpt(sp.sp_wdir, "k.dcs",   kdcs_f);
    ps_mkpt(sp.sp_wdir, "k.wsm",   kwsm_f);
    ps_mkpt(sp.sp_wdir, "k.met",   kmet_f);
    ps_mkpt(sp.sp_wdir, "k.out",   kout_f);
    ps_mkpt(sp.sp_wdir, "p.dcs",   ddcs_f);
    ps_mkpt(sp.sp_wdir, "p.wsm",   dwsm_f);
    ps_mkpt(sp.sp_wdir, "p.met",   dmet_f);
    ps_mkpt(sp.sp_wdir, "p.out",   dout_f);
    ps_mkpt(sp.sp_wdir, "p.pin",   dpn_f);
    ps_mkpt(sp.sp_wdir, "aq.wsm",  aqw_f);
    ps_mkpt(sp.sp_wdir, "aq.met",  aqm_f);
    ps_mkpt(sp.sp_wdir, "g.idx",   idx_f);

    rc = 1;
    av[1] = "wm"; av[2] = sp.sp_wdir; av[3] = sp.sp_rstr;
    av[4] = wm_f; av[5] = C_NULL;
    if (ps_run(&sp, "dc-idx", av) != 0) goto cleanup;
    fp = c_open(wm_f, "rb");
    if (!fp || c_read(fp, sp.sp_wm.b, 16) != 16) {
        if (fp) c_close(fp);
        goto cleanup;
    }
    c_close(fp);

    /* 2. Materialize target document bytes in `doc_f` & input in `din_f`. */
    if (doc_hex) {
        bb_init(&tmp);
        if (ps_phex(doc_hex, &tmp) != 0) { bb_free(&tmp); goto cleanup; }
        nr = dm_skhd(tmp.data, tmp.len);
        fp = c_open(doc_f, "wb");
        if (!fp || (tmp.len > nr &&
                    c_write(fp, tmp.data + nr, tmp.len - nr) != tmp.len - nr)) {
            if (fp) c_close(fp);
            bb_free(&tmp);
            goto cleanup;
        }
        c_close(fp);
        bb_free(&tmp);
    } else if (doc_file) {
        if (ps_cpfl(doc_file, doc_f, 1) != 0) goto cleanup;
    } else {
        av[1] = "node"; av[2] = sp.sp_wdir; av[3] = sp.sp_rstr;
        av[4] = doc_node; av[5] = doc_f; av[6] = C_NULL;
        if (ps_run(&sp, "dc-idx", av) != 0) {
            c_eputs("dc-exec: node not found\n");
            goto cleanup;
        }
    }

    bb_init(&tmp);
    if (in_text) {
        bb_app(&tmp, in_text, c_slen(in_text));
    } else if (in_hex && ps_phex(in_hex, &tmp) != 0) {
        bb_free(&tmp);
        goto cleanup;
    }
    fp = c_open(din_f, "wb");
    if (!fp || (tmp.len > 0 && c_write(fp, tmp.data, tmp.len) != tmp.len)) {
        if (fp) c_close(fp);
        bb_free(&tmp);
        goto cleanup;
    }
    c_close(fp);
    bb_free(&tmp);

    has_dpn = ps_fdpn(doc_f, &dpin);
    if (has_dpn && !cp_is_zero(&sp.sp_wm) && cp_cmp(&dpin, &sp.sp_wm) > 0) {
        c_eputs("dc-exec: document pin exceeds graph snapshot\n");
        goto cleanup;
    }

    /* 3. Resolve, assemble, and run `Dc 1936` kernel on `doc_f` -> `kout_f`. */
    av[1] = "rsrc"; av[2] = sp.sp_wdir; av[3] = sp.sp_rstr;
    av[4] = "s1936"; av[5] = "-"; av[6] = kdcs_f; av[7] = C_NULL;
    if (ps_run(&sp, "dc-xwm", av) != 0 ||
        ps_rasm(&sp, kdcs_f, kwsm_f, kmet_f) != 0) {
        c_eputs("dc-exec: failed to assemble kernel 1936\n");
        goto cleanup;
    }
    c_unl(kdcs_f);
    if (sp.sp_dkrn) ps_cpfl(kwsm_f, sp.sp_dkrn, 0);

    if (ps_rwsm(&sp, 0, kwsm_f, kmet_f, doc_f, kout_f, 0, C_NULL) != 0) {
        goto cleanup;
    }
    c_unl(kwsm_f);
    c_unl(kmet_f);

    /* 4. Check for direct `Dc 552` / `Dc 1968` / `Dc 1943` kernel envelopes. */
    fp = c_open(kout_f, "rb");
    if (!fp) goto cleanup;
    ps_fini(&fs, fp);
    if (ps_ffil(&fs, 21) >= 21 && dm_skhd(fs.fs_buf, fs.fs_len) == 21) {
        fs.fs_pos = 21;
    }
    if (ps_fdec(&fs, &c0, C_NULL, C_NULL) == 1 &&
        cp_is_short(&c0, &sn) &&
        (sn == 552 || sn == 1968 || sn == 1943)) {
        c_close(fp);
        ps_cpfl(kout_f, dout_f, 0);
    } else {
        c_close(fp);
        if (!has_dpn) has_dpn = ps_fdpn(kout_f, &dpin);
        if (has_dpn) {
            fp = c_open(dpn_f, "wb");
            if (!fp || c_write(fp, dpin.b, 16) != 16) {
                if (fp) c_close(fp);
                goto cleanup;
            }
            c_close(fp);
        }
        av[1] = "xws"; av[2] = sp.sp_wdir; av[3] = sp.sp_rstr;
        av[4] = kout_f; av[5] = has_dpn ? dpn_f : "-"; av[6] = ddcs_f;
        av[7] = C_NULL;
        if (ps_run(&sp, "dc-xwm", av) != 0 ||
            ps_rasm(&sp, ddcs_f, dwsm_f, dmet_f) != 0) {
            c_eputs("dc-exec: failed to assemble compiled document\n");
            goto cleanup;
        }
        c_unl(ddcs_f);
        if (sp.sp_ddoc) ps_cpfl(dwsm_f, sp.sp_ddoc, 0);
        if (ps_rwsm(&sp, 0, dwsm_f, dmet_f, din_f, dout_f,
                    has_dpn, &dpin) != 0) {
            goto cleanup;
        }
    }

    /* 5. Stream `dout_f` to stdout (raw bytes or `--hex`). */
    fp = c_open(dout_f, "rb");
    if (!fp) goto cleanup;
    hd = "0123456789abcdef";
    while ((nr = c_read(fp, buf, 256)) > 0) {
        for (k = 0; k < nr; k++) {
            if (hex_out) {
                c_putch(hd[((buf[k] & 0377) >> 4) & 15]);
                c_putch(hd[(buf[k] & 0377) & 15]);
            } else {
                c_putch(buf[k] & 0377);
            }
        }
    }
    if (hex_out) c_putch('\n');
    c_close(fp);
    rc = 0;

cleanup:
    av[1] = "free"; av[2] = sp.sp_wdir; av[3] = sp.sp_rstr; av[4] = C_NULL;
    ps_run(&sp, "dc-idx", av);
    ps_mkpt(sp.sp_wdir, "v.seq", idx_f);
    c_unl(idx_f);
    ps_mkpt(sp.sp_wdir, "g.idx", idx_f);
    c_unl(wm_f);   c_unl(doc_f);  c_unl(din_f);
    c_unl(kdcs_f); c_unl(kwsm_f); c_unl(kmet_f); c_unl(kout_f);
    c_unl(ddcs_f); c_unl(dwsm_f); c_unl(dmet_f); c_unl(dout_f);
    c_unl(dpn_f);  c_unl(aqw_f);  c_unl(aqm_f);  c_unl(idx_f);
    bb_free(&sp.sp_dans);
    return c_exit(rc);
}
