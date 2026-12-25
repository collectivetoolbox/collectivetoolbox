#define DC_GRAPH_H 1
#define GP_NRSZ 32
#define GP_SRSZ 48
#define GP_CRSZ 32
#define occ_entry_t struct dc_occ
#define gnit_t struct dc_gnit
#define graph_t struct dc_grp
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
 * graph.h -- Streaming `.ctbnbdl` (v3/v4) System-graph engine, pin-aware
 * active-statement resolver, and `Dc 1961` raw graph query processor.
 *
 * Requires `compat.h`, `vmem.h`, and `dctf.h` included before `graph.h`,
 * and links `wr_num.c` (`wn_*`) for exact 32-bit unsigned index arithmetic.
 *
 * Desert-Island Storage Architecture (Progressive RAM / Sharded Disk):
 *   The System graph (~176,000+ nodes, ~45 MiB of node bodies, including
 *   individual binary nodes > 370 KiB) exceeds 16-bit PDP-11 signed `int`
 *   counts (32,767), 16-bit address spaces (56 KiB), and UNIX V4/V5 single
 *   regular-file ceilings (1 MiB). Every table is therefore stored in a
 *   `vmem_t` virtual byte arena indexed by 4-byte little-endian `u32`:
 *
 *   1. `gp_nod` (`GP_NRSZ = 32` bytes per node, sorted ascending by `id`):
 *        Bytes  0..15 : `cp_t id`     (128-bit little-endian node ID)
 *        Bytes 16..19 : `boff4[4]`    (u32 byte offset into `gp_bod`)
 *        Bytes 20..23 : `blen4[4]`    (u32 byte length in `gp_bod`)
 *        Bytes 24..31 : `bloom[8]`    (64-bit 2-hash token Bloom filter)
 *      Sixteen 32-byte records pack into each 512-byte `VM_PGSZ` page with
 *      zero page-boundary straddling; `offset = idx4 << 5`.
 *
 *   2. `gp_bod` (packed `DcMixed3` byte arena):
 *      Stores unescaped node bodies in compact `DcTF` + raw `0x80..0x84`
 *      `DcMixed3` binary frames (~45 MiB total instead of ~750 MiB of
 *      16-byte `cp_t` arrays). `gnit_t` streams decoded `cp_t` tokens from
 *      any node (including 372 KiB binary nodes) in ~650 bytes of stack RAM.
 *
 *   3. `gp_bblk` (8 bytes per 4-node block):
 *      Bitwise OR of every 4 consecutive nodes' `bloom[8]` filters (~352 KiB),
 *      allowing paged `Dc 1961` / `grp_rsrc` scans to test 256 nodes per
 *      512-byte sector read when the fast 32/64-bit RAM inverted index
 *      (`gp_obks`) is disabled.
 *
 *   4. `gp_sup` (`GP_SRSZ = 48` bytes, sorted by `old_id`, then `stmt_id`):
 *        Bytes  0..15 : `old_id`      (`body[2]` of `Dc 591` or `Dc 592`)
 *        Bytes 16..31 : `stmt_id`     (ID of the `591` / `592` node itself)
 *        Bytes 32..47 : `new_id`      (`body[1]` for `Dc 591`; 0 for `Dc 592`)
 *      Enables `O(log S)` pin-exact active checks (`grp_isac`) and `Dc 591`
 *      supersession chain traversal (`grp_rlat`) at any historical `pin`.
 *
 *   5. `gp_ctx` (`GP_CRSZ = 32` bytes, sorted by `target_stmt_id`):
 *        Bytes  0..15 : `target_id`   (`body[1]` of `Dc 646 "In context of"`)
 *        Bytes 16..31 : `ctx_stmt_id` (ID of the `Dc 646` node itself)
 *      Lets `grp_rsrc` skip context-qualified `Dc 584` decompositions in
 *      `O(log C)` at any `pin`.
 *
 * Symbol Glossary (7-char unique external names):
 *   grp_init(g)                         - initialize empty graph_t
 *   grp_free(g)                         - release all RAM / disk shards
 *   grp_load(g, path, verb)             - stream-load one `.ctbnbdl` file
 *   grp_ldps(g, pths, npth, verb)       - stream-load byte-sliced bundle parts
 *   grp_done(g)                         - sort & build active/Bloom/occ indexes
 *   grp_save(g, hdr_path)               - detach shards & save 112B header
 *   grp_open(g, hdr_path)               - O(1) re-attach indexed graph on disk
 *   grp_gwm(g, out_wm)                  - copy graph watermark `cp_t`
 *   grp_fnd4(g, id, pin, idx4, rec32)   - binary-search node `id <= pin`
 *   grp_nbts(g, id, pin, out_bb)        - copy node's `DcMixed3` body bytes
 *   grp_nini(it, g, boff4, blen4)       - init O(1)-RAM token stream over node
 *   grp_nnxt(it, out_cp)                - pull next decoded `cp_t` (1, 0=EOF, -1)
 *   grp_n3tk(g, boff4, blen4, out3)     - fast check/read of 3-token statement
 *   grp_isac(g, id, lim, dep)           - 1 if `id` is active (not 591/592) at `lim`
 *   grp_rlat(g, id, lim, out_id)        - follow active `Dc 591` chain `<= lim`
 *   grp_hctx(g, id, lim)                - 1 if `id` has active `Dc 646` `<= lim`
 *   grp_rsrc(g, subj, pin, out_val)     - resolve `Dc 611`/`571`/`614` value ID
 *   grp_gstr(g, id, pin, out_bb)        - resolve `l<id>` string/char bytes
 *   grp_xwm(g, val_id, pin, out_cb)     - expand Dc-WASM node at `pin`
 *   grp_xws(g, src, slen, pin, out_cb)  - expand inline Dc-WASM tokens at `pin`
 *   grp_qry(g, req, rlen, resp_cb)      - `Dc 1961` raw query (`cpbuf_t` API)
 *   grp_qbyt(g, req_b, rlen, resp_bb)   - `Dc 1961` raw query (streaming bytes)
 */

/*
 * struct dc_occ (occ_entry_t):
 * Optional 32/64-bit fast-RAM inverted-index bucket entry (`sizeof(int) >= 4`
 * and `!gp_nod.vm_pgd`), mapping `oc_ch` to sorted 32-bit node indices.
 */
struct dc_occ {
    cp_t oc_ch;
    int oc_hhi;
    int oc_hlo;
    int *oc_nidx;
    int oc_len;
    int oc_cap;
    struct dc_occ *oc_next;
};

/*
 * struct dc_gnit (gnit_t):
 * Fixed-RAM (~650-byte) streaming `cp_t` token decoder over a node's
 * `[boff4 .. boff4 + blen4)` slice in `gp_bod`, expanding embedded `DcMixed3`
 * binary frames into `Dc 203 [meta] [number:len] [b64...] Dc 204` on the fly.
 */
struct dc_gnit {
    vmem_t *ni_vm;
    char ni_cur4[4];
    char ni_end4[4];
    char ni_buf[128];
    int ni_bpos;
    int ni_blen;
    int ni_mode;
    char ni_mrm4[4];
    char ni_drm4[4];
    char ni_dln4[4];
    cp_t ni_q[32];
    int ni_qpos;
    int ni_qlen;
};

/*
 * struct dc_grp (graph_t):
 * Complete System-graph handle (works identically in RAM or paged on disk).
 */
struct dc_grp {
    vmem_t gp_nod;
    vmem_t gp_bod;
    vmem_t gp_bblk;
    vmem_t gp_sup;
    vmem_t gp_ctx;
    char gp_cnt4[4];
    char gp_bpos[4];
    char gp_scnt[4];
    char gp_ccnt[4];
    cp_t gp_wm;
    int gp_hwm;
    int gp_srtd;
    occ_entry_t **gp_obks;
    int gp_onbk;
};

extern int grp_hsh();
extern int grp_ohs();
extern int grp_bst();
/* Note: pointer-returning `grp_ofn()` is declared at function scope for UNIX V4 /lib/c0. */

extern int grp_init();
extern int grp_free();
extern int grp_gwm();
extern int grp_load();
extern int grp_ldps();
extern int grp_llst();
extern int grp_done();
extern int grp_save();
extern int grp_open();

extern int grp_fnd4();
extern int grp_nbts();
extern int grp_nini();
extern int grp_nnxt();
extern int grp_n3tk();

extern int grp_isac();
extern int grp_rlat();
extern int grp_hctx();

extern int grp_rsrc();
extern int grp_gstr();
extern int grp_xwm();
extern int grp_xws();
extern int grp_qry();
extern int grp_qbyt();
