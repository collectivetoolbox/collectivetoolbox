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

#ifndef DC_DCTF_H
#define DC_DCTF_H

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
cp_t cp_zero(void);
cp_t cp_from_ulong(unsigned long v);
cp_t cp_short(unsigned long n);
cp_t cp_fmt(unsigned long n);
int cp_is_zero(cp_t a);
int cp_eq(cp_t a, cp_t b);
int cp_cmp(cp_t a, cp_t b);
int cp_fits_ulong(cp_t a);
unsigned long cp_to_ulong(cp_t a);
int cp_is_short(cp_t a, unsigned long *out_n);
int cp_is_fmt(cp_t a, unsigned long *out_n);
int cp_is_sys(cp_t a);
int cp_is_neg_signed(cp_t a); /* true if high bit not needed */
int cp_bitlen(cp_t a);
int cp_get_bit(cp_t a, int bit);
void cp_shl6_or(cp_t *a, unsigned int sixbits);
void cp_shr6(cp_t *a);
void cp_print(cp_t a, FILE *fp);
void cp_print_seq(const cp_t *cps, size_t len, FILE *fp);

/* Dynamic byte buffer */
void bb_init(bytebuf_t *b);
void bb_free(bytebuf_t *b);
void bb_clear(bytebuf_t *b);
int bb_reserve(bytebuf_t *b, size_t extra);
int bb_push(bytebuf_t *b, unsigned char c);
int bb_append(bytebuf_t *b, const unsigned char *src, size_t n);
int bb_append_u32_le(bytebuf_t *b, unsigned long v);
int bb_append_uleb(bytebuf_t *b, unsigned long v);
int bb_append_sleb(bytebuf_t *b, long v);
int bb_append_sleb_cp(bytebuf_t *b, int neg, cp_t mag);

/* Dynamic codepoint buffer */
void cb_init(cpbuf_t *b);
void cb_free(cpbuf_t *b);
void cb_clear(cpbuf_t *b);
int cb_push(cpbuf_t *b, cp_t c);
int cb_append(cpbuf_t *b, const cp_t *src, size_t n);

/* DcTF codec */
int dctf_decode_one(const unsigned char *buf, size_t len, size_t *pos, cp_t *out);
int dctf_encode_one(cp_t c, bytebuf_t *out);
int dctf_decode_all(const unsigned char *buf, size_t len, cpbuf_t *out);
int dctf_encode_all(const cp_t *cps, size_t len, bytebuf_t *out);

/* Dc number (6 f199 [11] digit+ 7) and string (260 262 264 263 ... 261) */
int dc_read_number(const cp_t *cps, size_t len, size_t *pos, int *neg, cp_t *mag);
int dc_write_number(cp_t mag, int neg, cpbuf_t *out);
int dc_write_ulong(unsigned long v, cpbuf_t *out);
int dc_write_string(const cp_t *raw, size_t raw_len, cpbuf_t *out);
int dc_read_string(const cp_t *cps, size_t len, size_t *pos, cpbuf_t *out);

#endif
