#define DC_DCTF_H 1
#define cp_t struct dc_cp
#define bytebuf_t struct dc_bb
#define cpbuf_t struct dc_cb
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
 * DcTF (Dc Transformation Format) and 128-bit codepoint helpers.
 * Pure pre-ANSI K&R C (compiles cleanly under both modern GCC and UNIX V5 /bin/cc).
 *
 * Because UNIX V5 /bin/cc has no typedef, no unsigned/long, no pass/return struct
 * by value, and truncates identifiers at 8 characters:
 * - cp_t is passed and filled via pointers (cp_t *).
 * - Public names are unique in their first 8 characters.
 */

struct dc_cp {
    char b[16]; /* little-endian 128-bit unsigned integer (mask with & 0377) */
};

struct dc_bb {
    char *data;
    int len;
    int cap;
};

struct dc_cb {
    cp_t *cdata;
    int clen;
    int ccap;
};

/* 128-bit codepoint helpers */
int cp_zero();
int cp_from_int();
int cp_short();
int cp_fmt();
int cp_copy();
int cp_is_zero();
int cp_eq();
int cp_cmp();
int cp_fits_int();
int cp_to_int();
int cp_is_short();
int cp_is_fmt();
int cp_is_sys();
int cp_bitlen();
int cp_get_bit();
int cp_shl6_or();
int cp_shr6();
int cp_print();
int cp_pseq();

/* Dynamic byte buffer */
int bb_init();
int bb_free();
int bb_clear();
int bb_reserve();
int bb_push();
int bb_app();
int bb_au32();
int bb_auleb();
int bb_asleb();
int bb_ascp();

/* Dynamic codepoint buffer */
int cb_init();
int cb_free();
int cb_clear();
int cb_push();
int cb_app();

/* DcTF codec */
int dt_dec1();
int dt_enc1();
int dt_deca();
int dt_enca();

/* Dc number (6 f199 [11] digit+ 7) and string (260 262 264 263 ... 261) */
int dc_rnum();
int dc_wnum();
int dc_wint();
int dc_wstr();
int dc_rstr();
