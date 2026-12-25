#include "compat.h"
#include "vmem.h"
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
 * vmem.c -- Progressive-enhancement 32-bit virtual byte arena (`vmem_t`).
 * Pure pre-ANSI K&R C (compiles cleanly on UNIX V4/V5 `/bin/cc` and modern C).
 */

/* Exact fixed-width byte-array arithmetic from wr_num.c. */
extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_g16();
extern int wn_eqz();
extern int wn_eq();
extern int wn_cmpu();
extern int wn_add();
extern int wn_sub();
extern int wn_shru();

/*
 * struct vm_pge:
 * Single 512-byte page slot in the shared LRU buffer cache `g_vmpgs`.
 *   vp_id  - owning vmem_t->vm_id (0 = free slot)
 *   vp_pg4 - 32-bit page index (`byte_offset >> 9`)
 *   vp_drt - 1 if modified in RAM and not yet flushed to shard file
 *   vp_lru - monotonically increasing access timestamp
 *   vp_dat - 512-byte cached page payload
 */
struct vm_pge {
    int vp_id;
    char vp_pg4[4];
    int vp_drt;
    int vp_lru;
    char vp_dat[512];
};

/*
 * struct vm_fdc:
 * Pooled open shard file descriptor entry (`VM_NFDS = 3` max open shards).
 *   vf_id  - owning vmem_t->vm_id (0 = closed slot)
 *   vf_shd - 512-KiB shard index (`page_index >> 10`)
 *   vf_lru - monotonically increasing access timestamp
 *   vf_fp  - open read/write C_FILE* handle
 */
struct vm_fdc {
    int vf_id;
    int vf_shd;
    int vf_lru;
    C_FILE *vf_fp;
};

char g_vmwdr[128];              /* scratch directory path (default ".") */
char g_vmmx4[4];                /* max total RAM bytes before paging (0 = auto) */
char g_vmus4[4];                /* current total RAM bytes allocated across vmem */
int g_vmhasm;                   /* 1 when explicit RAM cap g_vmmx4 is active */
int g_vmnid;                    /* next unique vm_id counter (1, 2, ...) */
int g_vmclk;                    /* LRU logical clock (wraps safely at 30000) */
struct vm_pge g_vmpgs[VM_NCCH]; /* 8 * 512 = 4 KiB shared LRU page cache */
struct vm_fdc g_vmfds[VM_NFDS]; /* 3-slot open shard file handle cache */

/* vm_uint: append decimal digits of non-negative `v` to `buf` at `*pos`. */
int vm_uint(buf, pos, v)
char *buf;
int *pos;
int v;
{
    char tmp[8];
    int n;
    int i;
    int p;
    p = *pos;
    if (v <= 0) {
        buf[p++] = '0';
        *pos = p;
        return 0;
    }
    n = 0;
    while (v > 0 && n < 8) {
        tmp[n++] = '0' + (v % 10);
        v = v / 10;
    }
    for (i = n - 1; i >= 0; i--) {
        buf[p++] = tmp[i];
    }
    *pos = p;
    return 0;
}

/*
 * vm_spth: format shard path `<wdir>/v<id>_<shd>` into `out[160]`.
 * Keeps leaf filename <= 11 chars (`v32767_9999`) for UNIX V4/V5 14-char DIRSIZ.
 */
int vm_spth(id, shd, out)
int id;
int shd;
char *out;
{
    char *dir;
    int p;
    int i;
    dir = g_vmwdr[0] ? g_vmwdr : ".";
    p = 0;
    for (i = 0; dir[i] && p < 136; i++) {
        out[p++] = dir[i];
    }
    if (p > 0 && out[p - 1] != '/') {
        out[p++] = '/';
    }
    out[p++] = 'v';
    vm_uint(out, &p, id);
    out[p++] = '_';
    vm_uint(out, &p, shd);
    out[p] = '\0';
    return 0;
}

/* vm_tick: advance and return non-negative 15-bit LRU clock. */
int vm_tick()
{
    int i;
    g_vmclk = g_vmclk + 1;
    if (g_vmclk >= 30000) {
        g_vmclk = 1;
        for (i = 0; i < VM_NCCH; i++) {
            if (g_vmpgs[i].vp_id > 0) g_vmpgs[i].vp_lru = 1;
        }
        for (i = 0; i < VM_NFDS; i++) {
            if (g_vmfds[i].vf_id > 0) g_vmfds[i].vf_lru = 1;
        }
    }
    return g_vmclk;
}

/*
 * vm_cfg: configure scratch directory `wdir` and optional RAM cap `ram_kb`
 * (in KiB; `0` = automatic: unlimited RAM on 32/64-bit, `2 KiB` per-buffer
 * threshold on 16-bit PDP-11).
 */
int vm_cfg(wdir, ram_kb)
char *wdir;
int ram_kb;
{
    int i;
    char kb4[4];
    i = 0;
    if (wdir && wdir[0]) {
        while (wdir[i] && i < 127) {
            g_vmwdr[i] = wdir[i];
            i++;
        }
    }
    g_vmwdr[i] = '\0';
    if (ram_kb > 0) {
        wn_u32i(kb4, ram_kb, 4);
        /* Multiply ram_kb by 1024 (shift left 10 = *256*4). */
        g_vmmx4[0] = 0;
        g_vmmx4[1] = (kb4[0] << 2) & 0377;
        g_vmmx4[2] = (((kb4[0] & 0377) >> 6) | (kb4[1] << 2)) & 0377;
        g_vmmx4[3] = (((kb4[1] & 0377) >> 6) | (kb4[2] << 2)) & 0377;
        g_vmhasm = 1;
    } else {
        wn_zero(g_vmmx4, 4);
        g_vmhasm = 0;
    }
    return 0;
}

/*
 * vm_gfd: obtain open C_FILE* for `(id, shd)`.
 * If `create` is 0 and the shard file does not exist on disk yet, returns C_NULL
 * without error (allowing unwritten sparse shards to read as zeroes).
 */
C_FILE *vm_gfd(id, shd, create)
int id;
int shd;
int create;
{
    C_FILE *c_open();
    int i;
    int vic;
    char path[160];
    C_FILE *fp;

    for (i = 0; i < VM_NFDS; i++) {
        if (g_vmfds[i].vf_id == id && g_vmfds[i].vf_shd == shd) {
            g_vmfds[i].vf_lru = vm_tick();
            return g_vmfds[i].vf_fp;
        }
    }

    vm_spth(id, shd, path);
    fp = c_open(path, "r+");
    if (!fp) {
        if (!create) return C_NULL;
        fp = c_open(path, "w+");
        if (!fp) return C_NULL;
    }

    vic = 0;
    for (i = 0; i < VM_NFDS; i++) {
        if (g_vmfds[i].vf_id == 0) {
            vic = i;
            break;
        }
        if (g_vmfds[i].vf_lru < g_vmfds[vic].vf_lru) {
            vic = i;
        }
    }
    if (g_vmfds[vic].vf_id != 0 && g_vmfds[vic].vf_fp) {
        c_close(g_vmfds[vic].vf_fp);
    }
    g_vmfds[vic].vf_id = id;
    g_vmfds[vic].vf_shd = shd;
    g_vmfds[vic].vf_lru = vm_tick();
    g_vmfds[vic].vf_fp = fp;
    return fp;
}

/* vm_clfd: close any pooled shard file descriptors belonging to `id`. */
int vm_clfd(id)
int id;
{
    int i;
    for (i = 0; i < VM_NFDS; i++) {
        if (g_vmfds[i].vf_id == id) {
            if (g_vmfds[i].vf_fp) c_close(g_vmfds[i].vf_fp);
            g_vmfds[i].vf_id = 0;
            g_vmfds[i].vf_shd = 0;
            g_vmfds[i].vf_lru = 0;
            g_vmfds[i].vf_fp = C_NULL;
        }
    }
    return 0;
}

/*
 * vm_pgsh: split 32-bit page index `pg4` into shard index (`pg >> 10`) and
 * 32-bit intra-shard byte offset `((pg & 1023) * 512)` in `soff4`.
 */
int vm_pgsh(pg4, out_shd, soff4)
char *pg4;
int *out_shd;
char *soff4;
{
    int p0;
    int p1;
    int p2;
    int sub;
    p0 = pg4[0] & 0377;
    p1 = pg4[1] & 0377;
    p2 = pg4[2] & 0377;
    sub = p0 | ((p1 & 3) << 8); /* page within shard: 0..1023 */
    *out_shd = (p1 >> 2) | ((p2 & 0177) << 6);
    /* Multiply sub (0..1023) by 512: byte 0 = 0, bytes 1..2 = sub << 1. */
    soff4[0] = 0;
    soff4[1] = (sub << 1) & 0377;
    soff4[2] = (sub >> 7) & 0377;
    soff4[3] = 0;
    return 0;
}

/* vm_flpg: write dirty cache slot `slot` back to its shard file on disk. */
int vm_flpg(slot)
struct vm_pge *slot;
{
    C_FILE *vm_gfd();
    int shd;
    char soff4[4];
    C_FILE *fp;
    if (slot->vp_id == 0 || !slot->vp_drt) return 0;
    vm_pgsh(slot->vp_pg4, &shd, soff4);
    fp = vm_gfd(slot->vp_id, shd, 1);
    if (!fp) return -1;
    if (c_sk32(fp, soff4, C_SSET) != 0) return -1;
    if (c_write(fp, slot->vp_dat, VM_PGSZ) != VM_PGSZ) return -1;
    slot->vp_drt = 0;
    return 0;
}

/*
 * vm_getp: locate or load 512-byte page `pg4` of arena `v` into `g_vmpgs`,
 * returning a pointer to the slot (or C_NULL on disk I/O error).
 */
struct vm_pge *vm_getp(v, pg4)
vmem_t *v;
char *pg4;
{
    C_FILE *vm_gfd();
    char *c_mset();
    int i;
    int vic;
    int shd;
    char soff4[4];
    C_FILE *fp;
    struct vm_pge *s;

    for (i = 0; i < VM_NCCH; i++) {
        if (g_vmpgs[i].vp_id == v->vm_id &&
            wn_eq(g_vmpgs[i].vp_pg4, pg4, 4)) {
            g_vmpgs[i].vp_lru = vm_tick();
            return &g_vmpgs[i];
        }
    }

    vic = 0;
    for (i = 0; i < VM_NCCH; i++) {
        if (g_vmpgs[i].vp_id == 0) {
            vic = i;
            break;
        }
        if (g_vmpgs[i].vp_lru < g_vmpgs[vic].vp_lru) {
            vic = i;
        }
    }
    s = &g_vmpgs[vic];
    if (s->vp_id != 0 && s->vp_drt) {
        if (vm_flpg(s) != 0) return C_NULL;
    }

    vm_pgsh(pg4, &shd, soff4);
    if (shd > v->vm_msh) v->vm_msh = shd;
    c_mset(s->vp_dat, 0, VM_PGSZ);
    fp = vm_gfd(v->vm_id, shd, 0);
    if (fp) {
        if (c_sk32(fp, soff4, C_SSET) != 0) return C_NULL;
        c_read(fp, s->vp_dat, VM_PGSZ);
    }
    s->vp_id = v->vm_id;
    wn_copy(s->vp_pg4, pg4, 4);
    s->vp_drt = 0;
    s->vp_lru = vm_tick();
    return s;
}

/* vm_nid: allocate next unique positive arena ID (1..32767). */
int vm_nid()
{
    g_vmnid = g_vmnid + 1;
    if (g_vmnid <= 0 || g_vmnid > 30000) g_vmnid = 1;
    return g_vmnid;
}

/*
 * vm_dnid: allocate a cross-process collision-free on-disk arena ID using
 * `<wdir>/v.seq` (probing `v<id>_0` so existing shards in `<wdir>` are never
 * overwritten across cooperating `dc-idx` / `dc-wrun` processes).
 */
int vm_dnid()
{
    C_FILE *c_open();
    char *dir;
    char spth[160];
    char pth0[160];
    char b2[2];
    C_FILE *fp;
    int p;
    int i;
    int id;

    dir = g_vmwdr[0] ? g_vmwdr : ".";
    p = 0;
    for (i = 0; dir[i] && p < 136; i++) spth[p++] = dir[i];
    if (p > 0 && spth[p - 1] != '/') spth[p++] = '/';
    spth[p++] = 'v'; spth[p++] = '.'; spth[p++] = 's';
    spth[p++] = 'e'; spth[p++] = 'q'; spth[p] = '\0';

    id = g_vmnid;
    fp = c_open(spth, "rb");
    if (fp) {
        if (c_read(fp, b2, 2) == 2) {
            i = (b2[0] & 0377) | ((b2[1] & 0377) << 8);
            if (i > id && i < 30000) id = i;
        }
        c_close(fp);
    }
    for (;;) {
        id = id + 1;
        if (id <= 0 || id > 30000) id = 1;
        vm_spth(id, 0, pth0);
        fp = c_open(pth0, "rb");
        if (!fp) break;
        c_close(fp);
    }
    if (id > g_vmnid) g_vmnid = id;
    b2[0] = id & 0377;
    b2[1] = (id >> 8) & 0377;
    fp = c_open(spth, "wb");
    if (fp) {
        c_write(fp, b2, 2);
        c_close(fp);
    }
    return id;
}

/* vm_init: initialize an empty virtual byte arena `v`. */
int vm_init(v)
vmem_t *v;
{
    wn_zero(v->vm_sz4, 4);
    wn_zero(v->vm_cp4, 4);
    v->vm_ram = C_NULL;
    v->vm_pgd = 0;
    v->vm_id = vm_nid();
    v->vm_msh = -1;
    return 0;
}

/*
 * vm_att: attach `v` to an already-existing on-disk paged arena `id` of size
 * `sz4` and max shard `msh` (used across multi-pass `exec` resume on V4/V5).
 */
int vm_att(v, id, sz4, msh)
vmem_t *v;
int id;
char *sz4;
int msh;
{
    wn_copy(v->vm_sz4, sz4, 4);
    wn_zero(v->vm_cp4, 4);
    v->vm_ram = C_NULL;
    v->vm_pgd = 1;
    v->vm_id = id;
    v->vm_msh = msh;
    if (id >= g_vmnid) g_vmnid = id + 1;
    return 0;
}

/*
 * vm_det: flush all dirty cached pages of `v` to disk, evict its cache entries,
 * and close its open shard handles without unlinking the shard files.
 */
int vm_det(v)
vmem_t *v;
{
    int vm_spll();
    int i;
    int rc;
    rc = 0;
    if (!v->vm_pgd) {
        if (vm_spll(v) != 0) return -1;
    }
    for (i = 0; i < VM_NCCH; i++) {
        if (g_vmpgs[i].vp_id == v->vm_id) {
            if (g_vmpgs[i].vp_drt && vm_flpg(&g_vmpgs[i]) != 0) rc = -1;
            g_vmpgs[i].vp_id = 0;
            g_vmpgs[i].vp_drt = 0;
        }
    }
    vm_clfd(v->vm_id);
    return rc;
}

/* vm_free: release RAM or unlink all on-disk shard files owned by `v`. */
int vm_free(v)
vmem_t *v;
{
    int i;
    char path[160];
    if (!v->vm_pgd) {
        if (v->vm_ram) {
            c_free(v->vm_ram);
            wn_sub(g_vmus4, g_vmus4, v->vm_cp4, 4);
            v->vm_ram = C_NULL;
        }
    } else {
        for (i = 0; i < VM_NCCH; i++) {
            if (g_vmpgs[i].vp_id == v->vm_id) {
                g_vmpgs[i].vp_id = 0;
                g_vmpgs[i].vp_drt = 0;
            }
        }
        vm_clfd(v->vm_id);
        for (i = 0; i <= v->vm_msh; i++) {
            vm_spth(v->vm_id, i, path);
            c_unl(path);
        }
    }
    wn_zero(v->vm_sz4, 4);
    wn_zero(v->vm_cp4, 4);
    v->vm_pgd = 0;
    v->vm_msh = -1;
    return 0;
}

/*
 * vm_spll: transition an in-RAM arena `v` onto the sharded disk-paged tier,
 * copying any existing non-zero RAM pages into cache/shards and freeing `vm_ram`.
 */
int vm_spll(v)
vmem_t *v;
{
    struct vm_pge *vm_getp();
    char *c_mcpy();
    char pos4[4];
    char pg4[4];
    char step4[4];
    char rem4[4];
    int chunk;
    int j;
    int nonz;
    char *old_ram;
    struct vm_pge *s;

    if (v->vm_pgd) return 0;
    old_ram = v->vm_ram;
    v->vm_ram = C_NULL;
    v->vm_pgd = 1;
    v->vm_id = vm_dnid();
    v->vm_msh = -1;

    if (old_ram && !wn_eqz(v->vm_sz4, 4)) {
        wn_zero(pos4, 4);
        wn_u32i(step4, VM_PGSZ, 4);
        while (wn_cmpu(pos4, v->vm_sz4, 4) < 0) {
            wn_sub(rem4, v->vm_sz4, pos4, 4);
            if (wn_cmpu(rem4, step4, 4) < 0) chunk = wn_g16(rem4);
            else chunk = VM_PGSZ;
            nonz = 0;
            for (j = 0; j < chunk; j++) {
                if (old_ram[wn_g16(pos4) + j] != 0) {
                    nonz = 1;
                    break;
                }
            }
            if (nonz) {
                wn_shru(pg4, pos4, 9, 4);
                s = vm_getp(v, pg4);
                if (!s) {
                    c_free(old_ram);
                    return -1;
                }
                c_mcpy(s->vp_dat, old_ram + wn_g16(pos4), chunk);
                s->vp_drt = 1;
            }
            wn_add(pos4, pos4, step4, 4);
        }
    }
    if (old_ram) {
        c_free(old_ram);
        wn_sub(g_vmus4, g_vmus4, v->vm_cp4, 4);
    }
    wn_zero(v->vm_cp4, 4);
    return 0;
}

/*
 * vm_canr: return 1 if `nsz4` bytes can be held in contiguous RAM on this host,
 * else 0 (triggering progressive spill to disk paging).
 */
int vm_canr(v, nsz4)
vmem_t *v;
char *nsz4;
{
    int ws;
    char lim16[4];
    char Base4[4];
    char need4[4];
    ws = sizeof ws;
    if (ws < 4) {
        /* 16-bit PDP-11: keep buffers <= 2048 bytes in RAM unless capped lower. */
        wn_u32i(lim16, 2048, 4);
        if (wn_cmpu(nsz4, lim16, 4) > 0) return 0;
    } else {
        /* 32/64-bit: native signed int max in c_alloc is < 2 GiB (bit 31 == 0). */
        if ((nsz4[3] & 0200) != 0) return 0;
    }
    if (g_vmhasm) {
        wn_sub(Base4, g_vmus4, v->vm_cp4, 4);
        wn_add(need4, Base4, nsz4, 4);
        if (wn_cmpu(need4, Base4, 4) < 0) return 0;
        if (wn_cmpu(need4, g_vmmx4, 4) > 0) return 0;
    }
    return 1;
}

/*
 * vm_grow: ensure `v`'s logical byte size is at least `nsz4` (zero-initializing
 * newly grown bytes). Transparently spills to sharded disk paging if RAM is
 * insufficient or capped. Returns 0 on success, -1 on error.
 */
int vm_grow(v, nsz4)
vmem_t *v;
char *nsz4;
{
    char *c_reallc();
    char *c_mset();
    int old_cap;
    int new_sz;
    char *nbuf;

    if (wn_cmpu(nsz4, v->vm_sz4, 4) <= 0) return 0;

    if (!v->vm_pgd) {
        if (vm_canr(v, nsz4)) {
            old_cap = wn_g16(v->vm_cp4);
            new_sz = wn_g16(nsz4);
            if (wn_cmpu(nsz4, v->vm_cp4, 4) <= 0 && v->vm_ram) {
                wn_copy(v->vm_sz4, nsz4, 4);
                return 0;
            }
            nbuf = c_reallc(v->vm_ram, old_cap, new_sz);
            if (nbuf) {
                if (new_sz > old_cap) {
                    c_mset(nbuf + old_cap, 0, new_sz - old_cap);
                }
                wn_sub(g_vmus4, g_vmus4, v->vm_cp4, 4);
                wn_copy(v->vm_cp4, nsz4, 4);
                wn_add(g_vmus4, g_vmus4, v->vm_cp4, 4);
                v->vm_ram = nbuf;
                wn_copy(v->vm_sz4, nsz4, 4);
                return 0;
            }
        }
        if (vm_spll(v) != 0) return -1;
    }

    /* Paged tier: fresh pages read back as zeroes lazily on demand! */
    wn_copy(v->vm_sz4, nsz4, 4);
    return 0;
}

/*
 * vm_chk: verify `off4 + len4 <= v->vm_sz4` using exact 8-byte unsigned math
 * so `0xFFFFFFFF + 1` never wraps around 32 bits. Returns 0 if valid, -1 OOB.
 */
int vm_chk(v, off4, len4)
vmem_t *v;
char *off4;
char *len4;
{
    char o8[8];
    char l8[8];
    char e8[8];
    char s8[8];
    wn_zero(o8, 8);
    wn_zero(l8, 8);
    wn_zero(s8, 8);
    wn_copy(o8, off4, 4);
    wn_copy(l8, len4, 4);
    wn_copy(s8, v->vm_sz4, 4);
    wn_add(e8, o8, l8, 8);
    return (wn_cmpu(e8, s8, 8) <= 0) ? 0 : -1;
}

/* vm_rd: read `len` bytes starting at 32-bit `off4` into `dst`. */
int vm_rd(v, off4, dst, len)
vmem_t *v;
char *off4;
char *dst;
int len;
{
    struct vm_pge *vm_getp();
    char *c_mcpy();
    char len4[4];
    char cur4[4];
    char pg4[4];
    char step4[4];
    int done;
    int poff;
    int take;
    struct vm_pge *s;

    if (len < 0) return -1;
    wn_u32i(len4, len, 4);
    if (vm_chk(v, off4, len4) != 0) return -1;
    if (len == 0) return 0;

    if (!v->vm_pgd) {
        c_mcpy(dst, v->vm_ram + wn_g16(off4), len);
        return 0;
    }

    wn_copy(cur4, off4, 4);
    done = 0;
    while (done < len) {
        wn_shru(pg4, cur4, 9, 4);
        poff = (cur4[0] & 0377) | ((cur4[1] & 1) << 8);
        take = VM_PGSZ - poff;
        if (take > len - done) take = len - done;
        s = vm_getp(v, pg4);
        if (!s) return -1;
        c_mcpy(dst + done, s->vp_dat + poff, take);
        done = done + take;
        wn_u32i(step4, take, 4);
        wn_add(cur4, cur4, step4, 4);
    }
    return 0;
}

/* vm_wr: write `len` bytes from `src` into `v` starting at 32-bit `off4`. */
int vm_wr(v, off4, src, len)
vmem_t *v;
char *off4;
char *src;
int len;
{
    struct vm_pge *vm_getp();
    char *c_mcpy();
    char len4[4];
    char cur4[4];
    char pg4[4];
    char step4[4];
    int done;
    int poff;
    int take;
    struct vm_pge *s;

    if (len < 0) return -1;
    wn_u32i(len4, len, 4);
    if (vm_chk(v, off4, len4) != 0) return -1;
    if (len == 0) return 0;

    if (!v->vm_pgd) {
        c_mcpy(v->vm_ram + wn_g16(off4), src, len);
        return 0;
    }

    wn_copy(cur4, off4, 4);
    done = 0;
    while (done < len) {
        wn_shru(pg4, cur4, 9, 4);
        poff = (cur4[0] & 0377) | ((cur4[1] & 1) << 8);
        take = VM_PGSZ - poff;
        if (take > len - done) take = len - done;
        s = vm_getp(v, pg4);
        if (!s) return -1;
        c_mcpy(s->vp_dat + poff, src + done, take);
        s->vp_drt = 1;
        done = done + take;
        wn_u32i(step4, take, 4);
        wn_add(cur4, cur4, step4, 4);
    }
    return 0;
}

/* vm_r32: read 4-byte little-endian integer at `off4` into `out4`. */
int vm_r32(v, off4, out4)
vmem_t *v;
char *off4;
char *out4;
{
    return vm_rd(v, off4, out4, 4);
}

/* vm_w32: write 4-byte little-endian integer `in4` at `off4`. */
int vm_w32(v, off4, in4)
vmem_t *v;
char *off4;
char *in4;
{
    return vm_wr(v, off4, in4, 4);
}

/* vm_fill: fill `len4` (u32) bytes at `off4` with `(bval & 0377)`. */
int vm_fill(v, off4, bval, len4)
vmem_t *v;
char *off4;
int bval;
char *len4;
{
    char *c_mset();
    char blk[128];
    char rem4[4];
    char cur4[4];
    char ch4[4];
    char lim4[4];
    int n;

    if (vm_chk(v, off4, len4) != 0) return -1;
    if (wn_eqz(len4, 4)) return 0;

    if (!v->vm_pgd) {
        c_mset(v->vm_ram + wn_g16(off4), bval, wn_g16(len4));
        return 0;
    }

    c_mset(blk, bval, 128);
    wn_copy(rem4, len4, 4);
    wn_copy(cur4, off4, 4);
    wn_u32i(lim4, 128, 4);
    while (!wn_eqz(rem4, 4)) {
        n = (wn_cmpu(rem4, lim4, 4) < 0) ? wn_g16(rem4) : 128;
        if (vm_wr(v, cur4, blk, n) != 0) return -1;
        wn_u32i(ch4, n, 4);
        wn_add(cur4, cur4, ch4, 4);
        wn_sub(rem4, rem4, ch4, 4);
    }
    return 0;
}

/*
 * vm_copy: overlap-safe copy of `len4` (u32) bytes from `(sv, soff4)` to
 * `(dv, doff4)`. Handles overlapping intra-arena ranges (`dv == sv` and
 * `doff4 > soff4`) by copying backward in 128-byte chunks.
 */
int vm_copy(dv, doff4, sv, soff4, len4)
vmem_t *dv;
char *doff4;
vmem_t *sv;
char *soff4;
char *len4;
{
    char *c_mmov();
    char blk[128];
    char rem4[4];
    char dc4[4];
    char sc4[4];
    char ch4[4];
    char lim4[4];
    int n;
    int back;

    if (vm_chk(dv, doff4, len4) != 0) return -1;
    if (vm_chk(sv, soff4, len4) != 0) return -1;
    if (wn_eqz(len4, 4)) return 0;

    if (!dv->vm_pgd && !sv->vm_pgd) {
        c_mmov(dv->vm_ram + wn_g16(doff4),
               sv->vm_ram + wn_g16(soff4),
               wn_g16(len4));
        return 0;
    }

    back = (dv == sv && wn_cmpu(doff4, soff4, 4) > 0);
    wn_copy(rem4, len4, 4);
    wn_u32i(lim4, 128, 4);
    if (back) {
        wn_add(dc4, doff4, len4, 4);
        wn_add(sc4, soff4, len4, 4);
        while (!wn_eqz(rem4, 4)) {
            n = (wn_cmpu(rem4, lim4, 4) < 0) ? wn_g16(rem4) : 128;
            wn_u32i(ch4, n, 4);
            wn_sub(dc4, dc4, ch4, 4);
            wn_sub(sc4, sc4, ch4, 4);
            wn_sub(rem4, rem4, ch4, 4);
            if (vm_rd(sv, sc4, blk, n) != 0) return -1;
            if (vm_wr(dv, dc4, blk, n) != 0) return -1;
        }
    } else {
        wn_copy(dc4, doff4, 4);
        wn_copy(sc4, soff4, 4);
        while (!wn_eqz(rem4, 4)) {
            n = (wn_cmpu(rem4, lim4, 4) < 0) ? wn_g16(rem4) : 128;
            wn_u32i(ch4, n, 4);
            if (vm_rd(sv, sc4, blk, n) != 0) return -1;
            if (vm_wr(dv, dc4, blk, n) != 0) return -1;
            wn_add(dc4, dc4, ch4, 4);
            wn_add(sc4, sc4, ch4, 4);
            wn_sub(rem4, rem4, ch4, 4);
        }
    }
    return 0;
}
