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
 * dctf.h -- 128-bit Document Character (`cp_t`), `DcTF` (`f641`), and
 * `DcMixed3` (`DcMM`) binary-frame codec.
 *
 * Wire Format Summary:
 *   1. `cp_t` (128-bit unsigned Document Character ID):
 *      Stored as 16 little-endian bytes (`b[0]` = LSB .. `b[15]` = MSB):
 *        - `0 .. 0x10FFFF`                  : Unicode scalar values
 *        - `1114112 + n` (`b[2] == 021`)    : Short Dc `n` (`0..65535`)
 *        - `2228224 + n` (`b[2] == 042`)    : Format Dc `f<n>`
 *        - `8589934592 .. 17179869183`
 *          (`b[4]` in `{2, 3}`, `b[5..15]==0`): System-block graph entity `l<id>`
 *
 *   2. `DcTF` variable-width byte encoding (1..23 bytes, UTF-8 superset):
 *        - `0x00..0x7F` : 7-bit ASCII (1 byte)
 *        - `2..7` bytes : leading byte `11..0xxx` + `(n-1)` `10xxxxxx` bytes
 *        - `8..23` bytes: `0xFF`, `10kkkktt` (`ncont = 6 + k`, top 2 bits `tt`),
 *                         followed by `ncont` `10xxxxxx` continuation bytes.
 *      Non-shortest (overlong) encodings are rejected fail-closed.
 *
 *   3. `DcMixed3` (`DcMM`) direct binary encapsulation:
 *      - On-disk `.dcmm` files optionally begin with 21 bytes: `"DcMM\0"` +
 *        16-byte format UUID (skipped by `dm_skhd`).
 *      - Across the headerless Wasm linear-memory mailbox, binary sections are
 *        encoded without Base64 expansion as:
 *          `DcTF(Dc 203)` + `tag` (`0x80..0x84`, or legacy `DcMixed2` `0..4`)
 *          + `16-byte big-endian payload_len`
 *          + (if `(tag & 0x7F) == 2`: `16-byte big-endian meta_len` + `meta`)
 *          + (if `(tag & 0x7F)` in `{3, 4}`: `32-byte digest`)
 *          + `raw payload bytes [0..payload_len-1]`.
 *
 * Symbol Glossary (7-char unique external names):
 *   cp_zero / cp_copy / cp_eq / cp_cmp / cp_is_zero
 *   cp_from_int / cp_fits_int / cp_to_int
 *   cp_f32 / cp_u32           - 4-byte little-endian u32 <-> cp_t
 *   cp_short / cp_is_short    - Short Dc (`1114112 + n`) construct/inspect
 *   cp_fmt   / cp_is_fmt      - Format Dc (`2228224 + n`) construct/inspect
 *   cp_isys                   - true if cp_t is in 64-bit System block (`2^33..2^34-1`)
 *   cp_bitlen / cp_get_bit / cp_shl6_or / cp_shr6 / cp_print / cp_pseq
 *   bb_init / bb_free / bb_clear / bb_reserve / bb_push / bb_app
 *   bb_au32 / bb_auleb / bb_asleb / bb_aucp / bb_ascp
 *   cb_init / cb_free / cb_clear / cb_push / cb_app
 *   dt_dec1 / dt_enc1 / dt_deca / dt_enca
 *   dm_skhd                   - return 21 if buffer begins with `DcMM\0` header
 *   dm_rlen                   - inspect raw DcMixed3/2 binary frame after Dc 203
 *   dm_b64                    - encode raw bytes as Base64 Dcs (127..190, 195)
 *   dm_deca                   - decode DcMixed3/2/DcTF bytes into cpbuf_t
 *   dm_uwst                   - unwrap Dc 260..261 string literal preserving DcMixed3
 *   dm_wrst                   - wrap DcMixed3 bytes into Dc 260 262 264 263..261
 *   dc_rnum / dc_wnum / dc_wint / dc_wstr / dc_rstr
 *   dc_werr                   - encode Dc 552..553 error record into bytebuf_t
 *   dc_rpin                   - parse Dc 1965..1966 (or legacy 641) pin description
 */

/* 128-bit unsigned Document Character codepoint (16 little-endian bytes). */
struct dc_cp {
    char b[16];
};

/* Growable raw byte buffer. */
struct dc_bb {
    char *data;
    int len;
    int cap;
};

/* Growable 128-bit codepoint buffer. */
struct dc_cb {
    cp_t *cdata;
    int clen;
    int ccap;
};

extern int cp_zero();
extern int cp_from_int();
extern int cp_f32();
extern int cp_u32();
extern int cp_short();
extern int cp_fmt();
extern int cp_copy();
extern int cp_is_zero();
extern int cp_eq();
extern int cp_cmp();
extern int cp_fits_int();
extern int cp_to_int();
extern int cp_is_short();
extern int cp_is_fmt();
extern int cp_isys();
extern int cp_bitlen();
extern int cp_get_bit();
extern int cp_shl6_or();
extern int cp_shr6();
extern int cp_print();
extern int cp_pseq();

extern int bb_init();
extern int bb_free();
extern int bb_clear();
extern int bb_reserve();
extern int bb_push();
extern int bb_app();
extern int bb_au32();
extern int bb_auleb();
extern int bb_asleb();
extern int bb_aucp();
extern int bb_ascp();

extern int cb_init();
extern int cb_free();
extern int cb_clear();
extern int cb_push();
extern int cb_app();

extern int dt_dec1();
extern int dt_enc1();
extern int dt_deca();
extern int dt_enca();

extern int dm_skhd();
extern int dm_rlen();
extern int dm_b64();
extern int dm_deca();
extern int dm_uwst();
extern int dm_wrst();

extern int dc_rnum();
extern int dc_wnum();
extern int dc_wint();
extern int dc_wstr();
extern int dc_rstr();
extern int dc_werr();
extern int dc_rpin();
