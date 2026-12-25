#define ps_fstm_t struct ps_fstm
#define ps_wbuf_t struct ps_wbuf
#define ps_sup_t struct ps_sup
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
 * p_sup.h -- Shared supervisor structures for 16-bit UNIX V4/V5 `dc-exec`
 * (`p_sup.c` and `p_sup2.c`).
 */

struct ps_fstm {
    C_FILE *fs_fp;
    char fs_buf[512];
    int fs_pos;
    int fs_len;
    int fs_eof;
};

struct ps_wbuf {
    C_FILE *wb_fp;
    char wb_buf[256];
    int wb_len;
};

struct ps_sup {
    char sp_bdir[96];
    char *sp_wdir;
    char *sp_rstr;
    int sp_verb;
    int sp_intr;
    int sp_noaq;
    int sp_mdep;
    char sp_mst4[4];
    cp_t sp_wm;
    int sp_hpin;
    cp_t sp_pin;
    int sp_hda;
    bytebuf_t sp_dans;
    int sp_aqok;
    int sp_aqbd;
    char *sp_dkrn;
    char *sp_ddoc;
};
