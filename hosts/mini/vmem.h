#define DC_VMEM_H 1
#define VM_PGSZ 512
#define VM_NCCH 8
#define VM_NFDS 3
#define vmem_t struct dc_vmem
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
 * vmem.h -- Progressive-enhancement 32-bit virtual byte arena (`vmem_t`).
 *
 * Purpose:
 *   Provides a uniform 32-bit byte-addressed memory abstraction (0..4 GiB)
 *   for WebAssembly linear memory, large bytecode/token streams, and scratch
 *   arenas without `#ifdef`s:
 *
 *   1. Fast RAM Tier (default on 32/64-bit hosts such as Linux and PPC Mac):
 *      Allocates a single contiguous `char *vm_ram` heap buffer whenever
 *      `sizeof(int) >= 4` and total `vmem` RAM stays within `--ram-kb`
 *      (`0` = unlimited on 32/64-bit). Reads and writes are direct `c_mcpy`.
 *
 *   2. Sharded Disk-Paged LRU Tier (automatic on 16-bit PDP-11 UNIX V4/V5, on
 *      `c_alloc` failure, or when `--ram-kb` cap is exceeded):
 *      Maintains a shared 8-page (`8 * 512 = 4096` byte) LRU page cache in RAM
 *      backed by `512 KiB` (`1024`-page) sparse shard files `<wdir>/v<id>_<shd>`.
 *      - Sharding at `512 KiB` stays strictly below UNIX V4/V5's `1 MiB`
 *        single-inode limit (`8 * 256 * 512` bytes).
 *      - Short filenames (`v1_0`..`v99_999`) fit inside UNIX V4/V5's 14-byte
 *        directory entry limit (`DIRSIZ = 14`).
 *      - Open shard handles are pooled in a 3-slot descriptor cache (`VM_NFDS`)
 *        so UNIX V4/V5's 15-descriptor process limit (`NOFILE = 15`) is never
 *        exhausted.
 *      - Growing into fresh pages (`vm_grow`) performs zero eager disk writes:
 *        unwritten pages read back as `0` bytes on demand, so a 109 MiB Wasm
 *        linear memory only touches disk blocks actually written by the guest.
 *
 * Requires `compat.h` included before `vmem.h`, and links `wr_num.c` (`wn_*`)
 * for exact 4-byte/8-byte unsigned arithmetic.
 *
 * Symbol Glossary (7-char unique external names):
 *   vm_cfg(wdir, ram_kb)           - configure scratch directory & RAM cap (KiB)
 *   vm_init(v)                     - initialize empty vmem_t
 *   vm_att(v, id, sz4, msh)        - re-attach existing paged vmem_t on disk
 *   vm_det(v)                      - flush dirty pages & close fds (keep shards)
 *   vm_free(v)                     - release RAM or unlink all disk shards of v
 *   vm_grow(v, nsz4)               - grow logical size to 32-bit `nsz4` (zeroed)
 *   vm_rd(v, off4, dst, len)       - read `len` bytes at `off4` into `dst`
 *   vm_wr(v, off4, src, len)       - write `len` bytes from `src` to `off4`
 *   vm_r32(v, off4, out4)          - read 4-byte little-endian u32 at `off4`
 *   vm_w32(v, off4, in4)           - write 4-byte little-endian u32 at `off4`
 *   vm_fill(v, off4, bval, len4)   - fill `len4` (u32) bytes at `off4` with `bval`
 *   vm_copy(dv, do4, sv, so4, ln4) - overlap-safe copy of `ln4` (u32) bytes
 */

/*
 * struct dc_vmem (vmem_t):
 *   vm_sz4 - 32-bit little-endian logical byte size
 *   vm_cp4 - 32-bit little-endian allocated RAM capacity (when vm_pgd == 0)
 *   vm_ram - contiguous RAM pointer when vm_pgd == 0, else C_NULL
 *   vm_pgd - 0 = in-RAM fast tier, 1 = disk-paged sharded tier
 *   vm_id  - unique positive arena identifier (1..32767)
 *   vm_msh - highest shard index touched on disk (-1 if none yet)
 */
struct dc_vmem {
    char vm_sz4[4];
    char vm_cp4[4];
    char *vm_ram;
    int vm_pgd;
    int vm_id;
    int vm_msh;
};

extern int vm_cfg();
extern int vm_init();
extern int vm_att();
extern int vm_det();
extern int vm_free();
extern int vm_grow();
extern int vm_rd();
extern int vm_wr();
extern int vm_r32();
extern int vm_w32();
extern int vm_fill();
extern int vm_copy();
