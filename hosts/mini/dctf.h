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

/*
 * struct dc_cp (cp_t):
 * 128-bit unsigned Document Character (Dc) codepoint stored little-endian
 * in 16 bytes (mask each byte with `& 0377` before arithmetic because V4/V5
 * `char` is signed).
 */
struct dc_cp {
    char b[16];
};

/*
 * struct dc_bb (bytebuf_t):
 * Growable raw byte array.
 *   data - heap-allocated byte buffer (C_NULL when cap == 0)
 *   len  - number of valid bytes currently stored
 *   cap  - allocated capacity in bytes
 */
struct dc_bb {
    char *data;
    int len;
    int cap;
};

/*
 * struct dc_cb (cpbuf_t):
 * Growable array of 128-bit Dc codepoints (`cp_t`).
 *   cdata - heap-allocated codepoint array (C_NULL when ccap == 0)
 *   clen  - number of valid codepoints currently stored
 *   ccap  - allocated capacity in codepoints
 */
struct dc_cb {
    cp_t *cdata;
    int clen;
    int ccap;
};

/*
 * 128-bit codepoint helpers (dctf.c):
 *   cp_zero()     - zero a cp_t
 *   cp_from_int() - set cp_t from non-negative int
 *   cp_short()    - encode a Short Dc ID (same as cp_from_int)
 *   cp_fmt()      - encode a Format ID (Dc format block)
 *   cp_copy()     - copy src cp_t to dst cp_t
 *   cp_is_zero()  - return 1 if cp_t == 0
 *   cp_eq()       - return 1 if two cp_t values are equal
 *   cp_cmp()      - three-way unsigned compare (-1, 0, +1)
 *   cp_fits_int() - return 1 if cp_t fits in a signed non-negative int
 *   cp_to_int()   - extract low int value of cp_t
 *   cp_is_short() - check Short Dc range, writing ID to *out
 *   cp_is_fmt()   - check Format ID range, writing ID to *out
 *   cp_isys()     - return 1 if cp_t is in the 64-bit System block
 *   cp_bitlen()   - index of highest set bit + 1 (0 if zero)
 *   cp_get_bit()  - read bit `bit_idx` (0 or 1)
 *   cp_shl6_or()  - shift left by 6 bits and OR in 6-bit payload
 *   cp_shr6()     - shift right by 6 bits
 *   cp_print()    - write human-readable cp_t representation to stdout/stderr
 *   cp_pseq()     - print a sequence of cp_t values
 */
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
int cp_isys();
int cp_bitlen();
int cp_get_bit();
int cp_shl6_or();
int cp_shr6();
int cp_print();
int cp_pseq();

/*
 * Dynamic byte buffer helpers (dctf.c):
 *   bb_init()    - initialize empty bytebuf_t
 *   bb_free()    - free backing memory and reset
 *   bb_clear()   - reset len to 0 keeping capacity
 *   bb_reserve() - ensure capacity for at least `need` bytes
 *   bb_push()    - append 1 byte
 *   bb_app()     - append `len` bytes from pointer
 *   bb_au32()    - append 32-bit little-endian integer
 *   bb_auleb()   - append unsigned LEB128 integer
 *   bb_asleb()   - append signed LEB128 integer
 *   bb_ascp()    - append raw 16-byte cp_t bytes
 */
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

/*
 * Dynamic codepoint buffer helpers (dctf.c):
 *   cb_init()  - initialize empty cpbuf_t
 *   cb_free()  - free backing memory and reset
 *   cb_clear() - reset clen to 0 keeping capacity
 *   cb_push()  - append 1 cp_t
 *   cb_app()   - append `n` cp_t values
 */
int cb_init();
int cb_free();
int cb_clear();
int cb_push();
int cb_app();

/*
 * DcTF (Dc Transformation Format) codec (dctf.c):
 *   dt_dec1() - decode 1 DcTF-encoded codepoint at *pos
 *   dt_enc1() - encode 1 cp_t into DcTF bytes
 *   dt_deca() - decode entire byte buffer into cpbuf_t
 *   dt_enca() - encode entire cp_t array into bytebuf_t
 */
int dt_dec1();
int dt_enc1();
int dt_deca();
int dt_enca();

/*
 * Dc numeric and string literal helpers (dctf.c):
 *   dc_rnum() - read Dc number (Dc 6 f199 [11] digit+ Dc 7) into int
 *   dc_wnum() - write cp_t numeric literal
 *   dc_wint() - write int numeric literal
 *   dc_wstr() - write Dc string envelope (Dc 260 262 264 263 ... Dc 261)
 *   dc_rstr() - read Dc string envelope into cpbuf_t
 */
int dc_rnum();
int dc_wnum();
int dc_wint();
int dc_wstr();
int dc_rstr();
