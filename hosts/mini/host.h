#define DC_HOST_H 1
#define memo_entry_t struct dc_memo
#define dc_host_t struct dc_host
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
 * host.h -- Collective Toolbox (`Dc`) execution supervisor state & API.
 *
 * Overview:
 *   Coordinates end-to-end `Dc 1936 "Dc document execution kernel"` cold-boot
 *   compilation and guest WebAssembly session execution over the standard
 *   32-byte linear-memory mailbox ABI (`0..32`):
 *     Bytes  0..3  : `in_ptr`  (u32 LE guest input slice offset)
 *     Bytes  4..7  : `in_len`  (u32 LE guest input slice byte length)
 *     Bytes  8..11 : `out_ptr` (u32 LE guest output/request slice offset)
 *     Bytes 12..15 : `out_len` (u32 LE guest output/request slice length)
 *     Bytes 16..31 : `Dc 641`  (u128 LE active System-graph watermark / pin)
 *
 *   All step limits, counters, and linear-memory offsets are stored as 4-byte
 *   little-endian `u32` (`char[4]`) and accessed via `wr_mrd`/`wr_mwr` rather
 *   than raw C pointers, so execution behaves identically across 64-bit Linux,
 *   32-bit big-endian PowerPC Mac, `--ram-kb` sharded disk paging, and 16-bit
 *   PDP-11 Research UNIX V4/V5.
 *
 * Requires `compat.h` and `dctf.h` included before `host.h`.
 */

/*
 * struct dc_memo (memo_entry_t):
 * Chained hash-table entry caching pure nested capability evaluations:
 *   `mk_kind == 1` : `Dc 1939 "Minimal query of system graph"` `(req, pin16)`
 *   `mk_kind == 2` : `Dc 1940 "Execute pure WASM program"` `(wasm_bin, input)`
 */
struct dc_memo {
    char mk_kind;
    int mk_hash;
    char *mk_a;
    int mk_alen;
    char *mk_b;
    int mk_blen;
    char *mk_val;
    int mk_vlen;
    struct dc_memo *mk_next;
};

/*
 * struct dc_host (dc_host_t):
 * Supervisor state shared across `host.c`, `host_rq.c`, and `host_aq.c`.
 */
struct dc_host {
    char *h_grp;
    int h_verb;
    int h_inter;
    int h_noaq;
    int h_mdep;
    char h_mstp4[4];

    int h_hpin;
    cp_t h_pin;

    int h_hasda;
    bytebuf_t h_dans;

    char *h_dkern;
    char *h_ddoc;

    bytebuf_t h_aqwasm;
    char *h_aqmod;
    char h_aqdn4[4];
    int h_aqok;
    int h_aqfail;
    int h_aqbld;
    int h_depth;
    char h_tstp4[4];
    char h_tyld4[4];

    memo_entry_t **h_mbuck;
    int h_mnbuck;
    int h_mhit;
    int h_mmiss;
};

extern int hst_init();
extern int hst_free();
extern int hst_dpn();
extern int hst_rws();
extern int hst_rwb();
extern int hst_eaq();
extern int hst_rdoc();
