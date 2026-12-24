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
 * Dc document execution host built on the portable wr_be.h Wasm backend.
 * Pure pre-ANSI K&R C header (requires compat.h and dctf.h included first).
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   hst_init  - host_init()
 *   hst_free  - host_free()
 *   hst_rws   - host_run_wasm_source()
 *   hst_rwb   - host_run_wasm_bytes()
 *   hst_eaq   - host_ensure_active_query()  (host_aq.c)
 *   hst_rdoc  - host_run_document()
 */

/*
 * struct dc_memo (memo_entry_t):
 * Chained hash-table entry caching nested Wasm executions.
 *   mk_kind - cache namespace: 1 = Dc 1939 active query, 2 = Dc 1940 sub-module
 *   mk_hash - 15-bit DJB2 hash over (mk_kind, mk_a, mk_b)
 *   mk_a    - primary key bytes (request bytes for kind=1, Wasm binary for kind=2)
 *   mk_alen - byte length of mk_a
 *   mk_b    - secondary key bytes (unused for kind=1, input bytes for kind=2)
 *   mk_blen - byte length of mk_b
 *   mk_val  - cached output DcTF bytes
 *   mk_vlen - byte length of mk_val
 *   mk_next - next entry in the same hash bucket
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
 * Execution context and configuration shared across host.c, host_rq.c, host_aq.c.
 *   h_grp    - opaque pointer to loaded graph_t (decoupled so host.c skips graph.h)
 *   h_verb   - verbose tracing flag (--trace / -v)
 *   h_inter  - interactive mode (--interactive: prompt user for host requests)
 *   h_noaq   - disable bootstrapping Dc 1939 active query (--no-active-query)
 *   h_mdep   - maximum nested module execution depth (default 16)
 *   h_mstp   - safety cap on step() calls per module (default 100000)
 *   h_hasda  - non-zero when --answer-hex default reply bytes are configured
 *   h_dans   - default reply bytes returned for unhandled requests when h_hasda!=0
 *   h_dkern  - optional output path for --dump-kernel assembled Wasm bytes
 *   h_ddoc   - optional output path for --dump-doc assembled Wasm bytes
 *   h_aqwasm - assembled Wasm binary for bootstrapped Dc 1939 active query
 *   h_aqmod  - loaded wr_mod_t* for h_aqwasm (C_NULL until bootstrapped)
 *   h_aqok   - non-zero once Dc 1939 active query bootstrap succeeded
 *   h_aqfail - non-zero if Dc 1939 active query bootstrap permanently failed
 *   h_aqbld  - re-entrancy guard set while bootstrapping Dc 1939 active query
 *   h_depth  - current nested module execution depth
 *   h_tstep  - cumulative count of step() calls across all modules
 *   h_tyld   - cumulative count of host yield callbacks across all modules
 *   h_mbuck  - hash bucket array for memoization table (256 buckets, lazy-alloc)
 *   h_mnbuck - number of allocated buckets in h_mbuck
 *   h_mhit   - memoization cache hit counter
 *   h_mmiss  - memoization cache miss counter
 */
struct dc_host {
    char *h_grp;
    int h_verb;
    int h_inter;
    int h_noaq;
    int h_mdep;
    int h_mstp;

    int h_hasda;
    bytebuf_t h_dans;

    char *h_dkern;
    char *h_ddoc;

    bytebuf_t h_aqwasm;
    char *h_aqmod;
    int h_aqok;
    int h_aqfail;
    int h_aqbld;
    int h_depth;
    int h_tstep;
    int h_tyld;

    memo_entry_t **h_mbuck;
    int h_mnbuck;
    int h_mhit;
    int h_mmiss;
};

extern int hst_init();
extern int hst_free();
extern int hst_rws();
extern int hst_rwb();
extern int hst_eaq();
extern int hst_rdoc();
