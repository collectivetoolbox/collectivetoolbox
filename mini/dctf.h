#ifndef DC_DCTF_H
#define DC_DCTF_H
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


/* DcTF (Dc Transformation Format) and 128-bit codepoint helpers.
 * Written in portable C89/K&R-friendly style (no compiler extensions).
 */

#include <stddef.h>
#include <stdio.h>

#define DC_SHORT_BASE 1114112UL  /* 0x110000: bare N means 1114112 + N */
#define DC_FMT_BASE   2228224UL  /* 0x220000: fN means 2228224 + N */
#define DC_SYS_LO_HI  2UL        /* 8589934592 = 0x200000000 */
#define DC_SYS_HI_HI  2UL        /* 12884901887 = 0x2ffffffff */

typedef struct {
    unsigned char b[16]; /* little-endian 128-bit unsigned integer */
} cp_t;

typedef struct {
    unsigned char *data;
    size_t len;
    size_t cap;
} bytebuf_t;

typedef struct {
    cp_t *data;
    size_t len;
    size_t cap;
} cpbuf_t;

/* 128-bit codepoint helpers */
cp_t cp_zero();
cp_t cp_from_ulong();
cp_t cp_short();
cp_t cp_fmt();
int cp_is_zero();
int cp_eq();
int cp_cmp();
int cp_fits_ulong();
unsigned long cp_to_ulong();
int cp_is_short();
int cp_is_fmt();
int cp_is_sys();
int cp_is_neg_signed(); /* true if high bit not needed */
int cp_bitlen();
int cp_get_bit();
int cp_shl6_or();
int cp_shr6();
int cp_print();
int cp_print_seq();

/* Dynamic byte buffer */
int bb_init();
int bb_free();
int bb_clear();
int bb_reserve();
int bb_push();
int bb_append();
int bb_append_u32_le();
int bb_append_uleb();
int bb_append_sleb();
int bb_append_sleb_cp();

/* Dynamic codepoint buffer */
int cb_init();
int cb_free();
int cb_clear();
int cb_push();
int cb_append();

/* DcTF codec */
int dctf_decode_one();
int dctf_encode_one();
int dctf_decode_all();
int dctf_encode_all();

/* Dc number (6 f199 [11] digit+ 7) and string (260 262 264 263 ... 261) */
int dc_read_number();
int dc_write_number();
int dc_write_ulong();
int dc_write_string();
int dc_read_string();

#endif
